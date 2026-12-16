//! The Cargo dependency description: each entry of `[dependencies]`,
//! `[dev-dependencies]` and `[build-dependencies]`, and of the same tables
//! under each `[target.<platform>]`, in every tracked `Cargo.toml` that
//! declares a `[package]`, labelled by its key. A registry dependency is
//! `pkg:cargo/<package>`, a `git` one on GitHub
//! `pkg:github/<owner>/<repo>`, and a `path` one the repository's own. A
//! dependency written `{ workspace = true }` takes what
//! `[workspace.dependencies]` gives it. The pin is the version the
//! `Cargo.lock` beside the package's workspace resolves for that package's
//! dependency, and the registry the lock names its source. A `git`
//! dependency carries the commit the lock resolves for it, the text after
//! `#` of its entry's source.

use std::collections::BTreeMap;

use toml::{Table, Value};

use crate::declaration::{Declaration, Dependency, Deps, Input, Pin, Unread, Unreadable};
use crate::files::{self, Files};
use crate::identity::{on_github, Identity};
use crate::version::{Rules, TagScheme};

/// The profile's name in a binding and a report.
pub const PROFILE: &str = "cargo";

const MANIFEST: &str = "Cargo.toml";
const LOCK: &str = "Cargo.lock";
const TABLES: [&str; 3] = ["dependencies", "dev-dependencies", "build-dependencies"];

/// A `Cargo.lock`: each package's entries, by name.
struct Lock {
    packages: Vec<LockedPackage>,
}

struct LockedPackage {
    name: String,
    version: String,
    source: Option<String>,
    dependencies: Vec<String>,
}

impl Lock {
    fn parse(text: &str) -> Result<Lock, String> {
        let value: Table = toml::from_str(text).map_err(|e| e.message().to_string())?;
        let packages = value
            .get("package")
            .and_then(Value::as_array)
            .ok_or("it lists no [[package]]")?
            .iter()
            .filter_map(|p| {
                let text = |field: &str| p.get(field).and_then(Value::as_str).map(str::to_string);
                Some(LockedPackage {
                    name: text("name")?,
                    version: text("version")?,
                    source: text("source"),
                    dependencies: p
                        .get("dependencies")
                        .and_then(Value::as_array)
                        .into_iter()
                        .flatten()
                        .filter_map(Value::as_str)
                        .map(str::to_string)
                        .collect(),
                })
            })
            .collect();
        Ok(Lock { packages })
    }

    /// The package `dependent`'s entry names for `name`: its version and
    /// its source. The workspace's own member is the entry with no source.
    /// Where the entry names the crate at several versions, the one
    /// `requirement` admits, as Cargo reads it.
    fn resolve(
        &self,
        dependent: &str,
        name: &str,
        requirement: &str,
    ) -> Option<(&str, Option<&str>)> {
        let member = self
            .packages
            .iter()
            .filter(|p| p.name == dependent)
            .min_by_key(|p| p.source.is_some())?;
        // Each entry the member names for `name`: `name`, `name version`
        // or `name version (source)`, as the lock writes it.
        let found: Vec<&LockedPackage> = member
            .dependencies
            .iter()
            .filter_map(|d| {
                let mut words = d.split(' ');
                if words.next() != Some(name) {
                    return None;
                }
                let version = words.next();
                let source = words.next().map(|s| s.trim_matches(['(', ')']));
                let mut candidates = self.packages.iter().filter(|p| {
                    p.name == name
                        && version.is_none_or(|v| p.version == v)
                        && source.is_none_or(|s| p.source.as_deref() == Some(s))
                });
                let found = candidates.next()?;
                candidates.next().is_none().then_some(found)
            })
            .collect();
        let chosen: Vec<&LockedPackage> = match found.as_slice() {
            [_] => found,
            several => {
                let admits = semver::VersionReq::parse(requirement).ok()?;
                several
                    .iter()
                    .copied()
                    .filter(|p| {
                        semver::Version::parse(&p.version).is_ok_and(|v| admits.matches(&v))
                    })
                    .collect()
            }
        };
        match chosen.as_slice() {
            [one] => Some((one.version.as_str(), one.source.as_deref())),
            _ => None,
        }
    }

    /// The commit the lock resolves for the package `name` from the git
    /// repository `owner/repo` on GitHub: the text after `#` of its entry's
    /// `git+` source. Where the lock holds several such entries, the one
    /// the package `dependent` names; none where it holds none, or cannot
    /// tell which.
    fn git_revision(&self, dependent: &str, name: &str, owner: &str, repo: &str) -> Option<&str> {
        let from_repo = |p: &&LockedPackage| {
            p.name == name
                && p.source
                    .as_deref()
                    .and_then(|s| s.strip_prefix("git+"))
                    .and_then(github)
                    .is_some_and(|(o, r)| {
                        o.eq_ignore_ascii_case(owner) && r.eq_ignore_ascii_case(repo)
                    })
        };
        let found: Vec<&LockedPackage> = self.packages.iter().filter(from_repo).collect();
        let chosen = match found.as_slice() {
            [one] => *one,
            several => {
                let member = self
                    .packages
                    .iter()
                    .filter(|p| p.name == dependent)
                    .min_by_key(|p| p.source.is_some())?;
                let named: Vec<&LockedPackage> = several
                    .iter()
                    .copied()
                    .filter(|p| {
                        member.dependencies.iter().any(|d| {
                            d.starts_with(&format!("{name} {} (", p.version))
                                && p.source
                                    .as_deref()
                                    .is_some_and(|s| d.ends_with(&format!("({s})")))
                        })
                    })
                    .collect();
                match named.as_slice() {
                    [one] => *one,
                    _ => return None,
                }
            }
        };
        chosen
            .source
            .as_deref()?
            .split_once('#')
            .map(|(_, commit)| commit)
            .filter(|commit| !commit.is_empty())
    }
}

/// One `Cargo.toml` as it stands.
struct Manifest {
    path: String,
    table: Table,
}

/// What the profile reads of every tracked `Cargo.toml` that declares a
/// package; none where the checkout tracks none, so that a repository that
/// binds no description binds this one only where it recognises a file.
pub fn read(files: &Files) -> Option<Deps> {
    let paths: Vec<&str> = files.named(MANIFEST).collect();
    if paths.is_empty() {
        return None;
    }
    let mut deps = Deps::default();
    let mut manifests: BTreeMap<String, Manifest> = BTreeMap::new();
    for path in paths {
        let Some(text) = files.text(path) else {
            continue;
        };
        match toml::from_str::<Table>(&text) {
            Ok(table) => {
                manifests.insert(
                    path.to_string(),
                    Manifest {
                        path: path.to_string(),
                        table,
                    },
                );
            }
            Err(error) => deps.unread.push(unread(
                path,
                format!("{path} does not parse: {}", error.message()),
            )),
        }
    }
    let mut locks: BTreeMap<String, Result<Lock, String>> = BTreeMap::new();
    for manifest in manifests.values() {
        let Some(package) = manifest.table.get("package").and_then(Value::as_table) else {
            continue;
        };
        let Some(own_name) = package.get("name").and_then(Value::as_str) else {
            deps.unread.push(unread(
                &manifest.path,
                "its [package] names no name".to_string(),
            ));
            continue;
        };
        let root = workspace_of(&manifests, &manifest.path);
        let lock_dir = root.map_or(files::parent(&manifest.path), |r| files::parent(&r.path));
        let lock_path = files::join(lock_dir, LOCK);
        let lock = files.holds(&lock_path).then(|| {
            &*locks.entry(lock_path.clone()).or_insert_with(|| {
                files
                    .text(&lock_path)
                    .ok_or_else(|| format!("{lock_path} cannot be read"))
                    .and_then(|text| Lock::parse(&text))
            })
        });
        let lock = lock.map(|lock| (lock_path.as_str(), lock));
        let inherited = root
            .and_then(|r| r.table.get("workspace"))
            .and_then(|w| w.get("dependencies"))
            .and_then(Value::as_table);
        let mut tables: Vec<(String, &Table)> = TABLES
            .iter()
            .filter_map(|t| Some((t.to_string(), manifest.table.get(*t)?.as_table()?)))
            .collect();
        for (platform, target) in manifest
            .table
            .get("target")
            .and_then(Value::as_table)
            .into_iter()
            .flatten()
        {
            for table in TABLES {
                if let Some(entries) = target.get(table).and_then(Value::as_table) {
                    tables.push((format!("target/{platform}/{table}"), entries));
                }
            }
        }
        for (table, entries) in tables {
            for (key, value) in entries {
                let location = format!("{}#/{table}/{key}", manifest.path);
                let read = Written {
                    key,
                    value,
                    location: &location,
                    dependent: own_name,
                };
                match read.declaration(inherited, lock) {
                    Ok(Some((identity, declaration))) => deps.dependencies.push(Dependency {
                        identity,
                        declarations: vec![declaration],
                    }),
                    Ok(None) => {}
                    Err(unreadable) => deps.unread.push(Unread::of(PROFILE, &location, unreadable)),
                }
            }
        }
    }
    Some(Deps::merge([deps]))
}

fn unread(location: &str, reason: String) -> Unread {
    Unread::of(PROFILE, location, reason.into())
}

/// The workspace of the package at `path` as Cargo finds it: the root its
/// `package.workspace` names, else the nearest `Cargo.toml` at or above it
/// that declares a `[workspace]` and does not exclude it; none where the
/// package is its own, its lock beside it.
fn workspace_of<'a>(manifests: &'a BTreeMap<String, Manifest>, path: &str) -> Option<&'a Manifest> {
    let dir = files::parent(path);
    let named = manifests
        .get(path)
        .and_then(|m| m.table.get("package")?.get("workspace")?.as_str());
    if let Some(root) = named {
        return manifests.get(&files::join(&resolved(&files::join(dir, root)), MANIFEST));
    }
    let mut at = Some(dir);
    while let Some(here) = at {
        if let Some(manifest) = manifests.get(&files::join(here, MANIFEST)) {
            let workspace = manifest.table.get("workspace").and_then(Value::as_table);
            if workspace.is_some_and(|w| !excludes(w, here, dir)) {
                return Some(manifest);
            }
        }
        at = (!here.is_empty()).then(|| files::parent(here));
    }
    None
}

/// Whether the `[workspace]` of the `Cargo.toml` in `root` excludes the
/// package in `dir`, as Cargo reads it: a path of its `exclude` holds the
/// package, and none of its `members` holds it outright.
fn excludes(workspace: &Table, root: &str, dir: &str) -> bool {
    let within = if root.is_empty() {
        dir
    } else if dir == root {
        ""
    } else {
        match dir
            .strip_prefix(root)
            .and_then(|rest| rest.strip_prefix('/'))
        {
            Some(within) => within,
            None => return false,
        }
    };
    let holds = |field: &str| {
        workspace
            .get(field)
            .and_then(Value::as_array)
            .into_iter()
            .flatten()
            .filter_map(Value::as_str)
            .map(resolved)
            .any(|held| {
                held.is_empty()
                    || within == held
                    || within
                        .strip_prefix(held.as_str())
                        .is_some_and(|r| r.starts_with('/'))
            })
    };
    holds("exclude") && !holds("members")
}

/// A relative path with each `.` and `..` resolved, as `crates/a/../..`
/// is the checkout's root, the empty string.
fn resolved(path: &str) -> String {
    let mut parts: Vec<&str> = Vec::new();
    for part in path.split('/') {
        match part {
            "" | "." => {}
            ".." => {
                parts.pop();
            }
            part => parts.push(part),
        }
    }
    parts.join("/")
}

/// One entry of a dependency table, and the package that names it.
struct Written<'a> {
    key: &'a str,
    value: &'a Value,
    location: &'a str,
    dependent: &'a str,
}

impl Written<'_> {
    fn declaration(
        &self,
        inherited: Option<&Table>,
        lock: Option<(&str, &Result<Lock, String>)>,
    ) -> Result<Option<(Identity, Declaration)>, Unreadable> {
        let key = self.key;
        let mut entry: Table = match self.value {
            Value::String(requirement) => {
                Table::from_iter([("version".to_string(), Value::String(requirement.clone()))])
            }
            Value::Table(table) => table.clone(),
            other => {
                return Err(
                    format!("{key} is given as {other}, neither a requirement nor a table").into(),
                )
            }
        };
        if entry.get("workspace").and_then(Value::as_bool) == Some(true) {
            let from = inherited.and_then(|w| w.get(key)).ok_or_else(|| {
                format!("{key} is inherited, and no [workspace.dependencies] above names it")
            })?;
            match from {
                Value::String(requirement) => {
                    entry.insert("version".into(), Value::String(requirement.clone()));
                }
                Value::Table(table) => {
                    for (field, value) in table {
                        entry.entry(field.clone()).or_insert_with(|| value.clone());
                    }
                }
                other => return Err(format!("the workspace gives {key} as {other}").into()),
            }
        }
        let text = |field: &str| entry.get(field).and_then(Value::as_str);
        let package = text("package").unwrap_or(key);
        let says = match self.value {
            Value::String(requirement) => requirement.clone(),
            other => other.to_string(),
        };
        let base = Declaration {
            description: PROFILE.to_string(),
            location: self.location.to_string(),
            says,
            pin: Pin::Unknown(String::new()),
            label: Some(key.to_string()),
            tag_scheme: None,
            range: None,
            claims: vec![],
            upstream: None,
            registry: None,
            tool: None,
            revision: None,
        };
        if let Some(git) = text("git") {
            let Some((owner, repo)) = github(git) else {
                let host = git
                    .split("://")
                    .nth(1)
                    .and_then(|rest| rest.split(['/', ':']).next())
                    .unwrap_or(git);
                return Err(Unreadable::fetching(
                    Input::new("git", git),
                    format!(
                        "{key} names the git repository {git} on {host}, and only one on GitHub has an identity (C.2)"
                    ),
                ));
            };
            let (pin, tag_scheme) = match (text("tag"), text("rev"), text("branch")) {
                (Some(tag), _, _) => match TagScheme::of_ref(tag) {
                    Some((scheme, version)) => (Pin::Known(version), Some(scheme)),
                    None => (
                        Pin::Unknown(format!("the tag {tag} spells no version")),
                        None,
                    ),
                },
                (None, Some(rev), _) => (
                    Pin::Unknown(format!("{key} names the revision {rev}, not a tag")),
                    None,
                ),
                (None, None, Some(branch)) => (
                    Pin::Unknown(format!("{key} names the branch {branch}, not a tag")),
                    None,
                ),
                (None, None, None) => (Pin::Unknown(format!("{key} names no tag")), None),
            };
            let revision = match lock {
                Some((_, Ok(lock))) => lock
                    .git_revision(self.dependent, package, owner, repo)
                    .map(str::to_string),
                _ => None,
            };
            return Ok(Some((
                Identity::github(owner, repo),
                Declaration {
                    pin,
                    tag_scheme,
                    // The name Cargo gives the package, where its identity
                    // is the repository's: the move names it.
                    tool: Some(package.to_string()),
                    revision,
                    ..base
                },
            )));
        }
        let Some(requirement) = text("version") else {
            if entry.contains_key("path") {
                return Ok(None);
            }
            return Err(format!("{key} names no version, path or git repository").into());
        };
        let identity = Identity::parse(&format!("pkg:cargo/{package}"))
            .ok_or_else(|| format!("{package} is no crate's name"))?;
        let (pin, registry) = match lock {
            None => (Pin::Unknown(format!("no {LOCK} resolves {key}")), None),
            Some((lock_path, Err(reason))) => {
                return Err(format!("the lock {lock_path} does not parse: {reason}").into())
            }
            Some((lock_path, Ok(lock))) => match lock.resolve(self.dependent, package, requirement)
            {
                Some((version, source)) => (
                    Pin::Known(Rules::Semver.normal(version)),
                    source.map(str::to_string),
                ),
                None => (
                    Pin::Unknown(format!(
                        "{lock_path} resolves no single version of {package} for {}",
                        self.dependent
                    )),
                    None,
                ),
            },
        };
        Ok(Some((
            identity,
            Declaration {
                pin,
                range: Some(requirement.to_string()),
                registry,
                ..base
            },
        )))
    }
}

/// The owner and repository of a git URL whose host is github.com.
fn github(url: &str) -> Option<(&str, &str)> {
    let rest = on_github(url)?;
    let mut parts = rest.split(['/', '?', '#']);
    let owner = parts.next().filter(|o| !o.is_empty())?;
    let repo = parts.next().filter(|r| !r.is_empty())?;
    Some((owner, repo.strip_suffix(".git").unwrap_or(repo)))
}

/// The move Cargo spells: `cargo update -p <package>`, the package a
/// registry identity names, or, for a git dependency, the one its
/// declaration carries as its tool: the `package` its entry names after
/// workspace inheritance, or else its key.
pub fn describe_move(identity: &Identity, declaration: &Declaration) -> Option<String> {
    let package = match identity.kind() {
        "cargo" => identity.name(),
        _ => declaration.tool.as_deref()?,
    };
    Some(format!("cargo update -p {package}"))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn read_files(files: &[(&str, &str)]) -> Deps {
        read(&Files::inline(files.iter().copied())).unwrap()
    }

    fn find<'a>(deps: &'a Deps, identity: &str) -> &'a Dependency {
        deps.dependencies
            .iter()
            .find(|d| d.identity.to_string() == identity)
            .unwrap_or_else(|| panic!("{identity} is not read: {deps:?}"))
    }

    const ROOT: &str = r#"
[workspace]
members = ["crates/core"]

[workspace.dependencies]
semver = "1"
"#;

    const CORE: &str = r#"
[package]
name = "core"
version = "0.1.0"

[dependencies]
serde = "1"
semver = { workspace = true }
json = { package = "serde_json", version = "1" }
syn = "2"
weir-capture = { git = "https://github.com/boomdrivedev/weir", rev = "4b7bdae" }
headwater-core = { path = "../headwater-core" }

[target.'cfg(unix)'.dev-dependencies]
libc = "0.2"
"#;

    const LOCK_TEXT: &str = r#"
version = 4

[[package]]
name = "core"
version = "0.1.0"
dependencies = ["libc", "semver", "serde", "serde_json", "syn 2.0.87", "weir-capture"]

[[package]]
name = "libc"
version = "0.2.164"
source = "registry+https://github.com/rust-lang/crates.io-index"

[[package]]
name = "semver"
version = "1.0.23"
source = "registry+https://github.com/rust-lang/crates.io-index"

[[package]]
name = "serde"
version = "1.0.215"
source = "registry+https://github.com/rust-lang/crates.io-index"

[[package]]
name = "serde_json"
version = "1.0.133"
source = "registry+https://github.com/rust-lang/crates.io-index"

[[package]]
name = "syn"
version = "1.0.109"
source = "registry+https://github.com/rust-lang/crates.io-index"

[[package]]
name = "syn"
version = "2.0.87"
source = "registry+https://github.com/rust-lang/crates.io-index"
"#;

    fn workspace() -> Deps {
        read_files(&[
            ("Cargo.toml", ROOT),
            ("crates/core/Cargo.toml", CORE),
            ("Cargo.lock", LOCK_TEXT),
        ])
    }

    #[test]
    fn c2_a_targets_dev_dependency() {
        let deps = workspace();
        assert!(find(&deps, "pkg:cargo/serde").declarations[0]
            .location
            .ends_with("#/dependencies/serde"));
        assert_eq!(
            find(&deps, "pkg:cargo/libc").declarations[0].location,
            "crates/core/Cargo.toml#/target/cfg(unix)/dev-dependencies/libc"
        );
    }

    #[test]
    fn c1_a_renamed_dependency() {
        let deps = workspace();
        let json = find(&deps, "pkg:cargo/serde_json");
        assert_eq!(json.declarations[0].label.as_deref(), Some("json"));
        assert_eq!(json.pin(), Pin::Known("1.0.133".into()));
    }

    #[test]
    fn three_a_git_dependency_at_a_revision() {
        let deps = workspace();
        let weir = find(&deps, "pkg:github/boomdrivedev/weir");
        assert!(matches!(weir.pin(), Pin::Unknown(why) if why.contains("4b7bdae")));
    }

    #[test]
    fn dependency_channel_a_git_dependency_carries_the_commit_its_lock_resolves() {
        let deps = read_files(&[
            (
                "Cargo.toml",
                "[package]\nname = \"solo\"\nversion = \"0.1.0\"\n\n[dependencies]\nweir-capture = { git = \"https://github.com/boomdrivedev/weir\", rev = \"4b7bdae\" }\n",
            ),
            (
                "Cargo.lock",
                r#"
version = 4

[[package]]
name = "solo"
version = "0.1.0"
dependencies = ["weir-capture"]

[[package]]
name = "weir-capture"
version = "0.3.0"
source = "git+https://github.com/boomdrivedev/weir?rev=4b7bdae#4b7bdae0c1d2e3f4a5b6c7d8e9f0a1b2c3d4e5f6"
"#,
            ),
        ]);
        let weir = &find(&deps, "pkg:github/boomdrivedev/weir").declarations[0];
        assert!(matches!(&weir.pin, Pin::Unknown(why) if why.contains("4b7bdae")));
        assert_eq!(
            weir.revision.as_deref(),
            Some("4b7bdae0c1d2e3f4a5b6c7d8e9f0a1b2c3d4e5f6")
        );
    }

    #[test]
    fn dependency_channel_a_git_dependency_with_no_lock_entry_carries_none() {
        let deps = workspace();
        let weir = &find(&deps, "pkg:github/boomdrivedev/weir").declarations[0];
        assert_eq!(weir.revision, None);
    }

    #[test]
    fn two_a_path_dependency_is_none() {
        let deps = workspace();
        assert!(deps
            .dependencies
            .iter()
            .all(|d| d.identity.name() != "headwater-core"));
        assert!(deps.unread.is_empty(), "{:?}", deps.unread);
    }

    #[test]
    fn two_inherited_semver() {
        let deps = workspace();
        let semver = &find(&deps, "pkg:cargo/semver").declarations[0];
        assert_eq!(
            semver.location,
            "crates/core/Cargo.toml#/dependencies/semver"
        );
        assert_eq!(semver.range.as_deref(), Some("1"));
        assert_eq!(semver.pin, Pin::Known("1.0.23".into()));
    }

    #[test]
    fn c2_two_versions_of_one_crate_in_the_lock() {
        let deps = workspace();
        let syn = &find(&deps, "pkg:cargo/syn").declarations[0];
        assert_eq!(syn.pin, Pin::Known("2.0.87".into()));
        assert_eq!(
            syn.registry.as_deref(),
            Some("registry+https://github.com/rust-lang/crates.io-index")
        );
    }

    /// A package that depends on two versions of one crate has each
    /// declaration pinned at the version its requirement admits.
    #[test]
    fn three_two_versions_of_one_crate_in_one_member() {
        let deps = read_files(&[
            (
                "Cargo.toml",
                "[package]\nname = \"solo\"\nversion = \"0.1.0\"\n\n[dependencies]\nrand = \"0.8\"\nrand07 = { package = \"rand\", version = \"0.7\" }\n",
            ),
            (
                "Cargo.lock",
                r#"
version = 4

[[package]]
name = "solo"
version = "0.1.0"
dependencies = ["rand 0.7.3", "rand 0.8.5"]

[[package]]
name = "rand"
version = "0.7.3"
source = "registry+https://github.com/rust-lang/crates.io-index"

[[package]]
name = "rand"
version = "0.8.5"
source = "registry+https://github.com/rust-lang/crates.io-index"
"#,
            ),
        ]);
        let rand = find(&deps, "pkg:cargo/rand");
        let pin = |label: &str| {
            rand.declarations
                .iter()
                .find(|d| d.label.as_deref() == Some(label))
                .unwrap()
                .pin
                .clone()
        };
        assert_eq!(pin("rand"), Pin::Known("0.8.5".into()));
        assert_eq!(pin("rand07"), Pin::Known("0.7.3".into()));
    }

    #[test]
    fn three_no_lock() {
        let deps = read_files(&[(
            "Cargo.toml",
            "[package]\nname = \"solo\"\nversion = \"0.1.0\"\n\n[dependencies]\nserde = \"1\"\n",
        )]);
        let serde = &find(&deps, "pkg:cargo/serde").declarations[0];
        assert!(
            matches!(&serde.pin, Pin::Unknown(why) if why.contains("no Cargo.lock resolves serde"))
        );
        assert_eq!(serde.range.as_deref(), Some("1"));
    }

    #[test]
    fn one_a_broken_cargo_lock_is_unread() {
        let deps = read_files(&[
            ("Cargo.toml", ROOT),
            ("crates/core/Cargo.toml", CORE),
            ("Cargo.lock", "[[package\n"),
        ]);
        let serde = deps
            .unread
            .iter()
            .find(|u| u.location.ends_with("/serde"))
            .unwrap();
        assert!(serde.reason.contains("Cargo.lock"));
        assert!(deps
            .dependencies
            .iter()
            .all(|d| d.identity.kind() == "github"));
    }

    #[test]
    fn one_a_git_dependency_on_another_host_is_unread() {
        let deps = read_files(&[(
            "Cargo.toml",
            "[package]\nname = \"solo\"\n\n[dependencies]\nx = { git = \"https://gitlab.com/acme/x\" }\n",
        )]);
        assert!(deps.unread[0].reason.contains("gitlab.com"));
    }

    #[test]
    fn repository_scope_a_git_dependency_on_another_host_gives_its_url() {
        let deps = read_files(&[(
            "Cargo.toml",
            "[package]\nname = \"solo\"\n\n[dependencies]\na = { git = \"https://gitlab.com/acme/a.git\" }\nserde = \"1\"\n",
        )]);
        assert_eq!(deps.unread.len(), 1, "{deps:?}");
        assert_eq!(deps.unread[0].location, "Cargo.toml#/dependencies/a");
        assert_eq!(
            deps.unread[0].input,
            Some(Input::new("git", "https://gitlab.com/acme/a.git"))
        );
    }

    #[test]
    fn repository_scope_a_crate_whose_lock_does_not_parse_gives_no_input() {
        let deps = read_files(&[
            (
                "Cargo.toml",
                "[package]\nname = \"solo\"\n\n[dependencies]\nserde = \"1\"\n",
            ),
            ("Cargo.lock", "version = 4\n\n[[package]]\nname\n"),
        ]);
        assert_eq!(deps.unread[0].location, "Cargo.toml#/dependencies/serde");
        assert_eq!(deps.unread[0].input, None);
    }

    /// GitHub is a URL's host, so a git URL whose host only holds
    /// `github.com` in its name is unread, naming that host.
    #[test]
    fn c2_a_url_on_another_host_is_unread() {
        let deps = read_files(&[(
            "Cargo.toml",
            "[package]\nname = \"solo\"\n\n[dependencies]\nx = { git = \"https://github.example.com/acme/x\" }\ny = { git = \"https://notgithub.com/acme/y\" }\n",
        )]);
        assert!(deps.dependencies.is_empty(), "{deps:?}");
        assert_eq!(deps.unread.len(), 2);
        assert!(deps.unread[0].reason.contains("on github.example.com"));
        assert!(deps.unread[1].reason.contains("on notgithub.com"));
    }

    #[test]
    fn sixty_six_a_renamed_git_dependency_moves_its_package() {
        let deps = read_files(&[(
            "Cargo.toml",
            "[package]\nname = \"solo\"\n\n[dependencies]\nwc = { package = \"weir-capture\", git = \"https://github.com/boomdrivedev/weir\", tag = \"v0.3.0\" }\n",
        )]);
        let weir = find(&deps, "pkg:github/boomdrivedev/weir");
        assert_eq!(
            crate::moves::describe_move(&weir.identity, &weir.declarations[0], "0.4.0", &[], None)
                .as_deref(),
            Some("cargo update -p weir-capture")
        );
    }

    /// A package its workspace excludes is its own workspace, pinned by the
    /// lock beside it, and one whose `package.workspace` names a root is
    /// pinned by that root's lock.
    #[test]
    fn three_a_package_its_workspace_excludes() {
        let root = "[workspace]\nmembers = [\"crates/a\", \"nested/inner\"]\nexclude = [\"fuzz\", \"./nested\"]\n";
        let root_lock = r#"
version = 4

[[package]]
name = "a"
version = "0.1.0"
dependencies = ["serde"]

[[package]]
name = "inner"
version = "0.1.0"
dependencies = ["anyhow"]

[[package]]
name = "anyhow"
version = "1.0.93"
source = "registry+https://github.com/rust-lang/crates.io-index"

[[package]]
name = "serde"
version = "1.0.215"
source = "registry+https://github.com/rust-lang/crates.io-index"
"#;
        let fuzz_lock = r#"
version = 4

[[package]]
name = "a-fuzz"
version = "0.0.0"
dependencies = ["libfuzzer-sys"]

[[package]]
name = "libfuzzer-sys"
version = "0.4.7"
source = "registry+https://github.com/rust-lang/crates.io-index"
"#;
        let deps = read_files(&[
            ("Cargo.toml", root),
            ("Cargo.lock", root_lock),
            (
                "crates/a/Cargo.toml",
                "[package]\nname = \"a\"\n\n[dependencies]\nserde = \"1\"\n",
            ),
            (
                "fuzz/Cargo.toml",
                "[package]\nname = \"a-fuzz\"\n\n[dependencies]\nlibfuzzer-sys = \"0.4\"\n",
            ),
            ("fuzz/Cargo.lock", fuzz_lock),
            ("nested/Cargo.toml", "[workspace]\nmembers = []\n"),
            (
                "nested/inner/Cargo.toml",
                "[package]\nname = \"inner\"\nworkspace = \"../..\"\n\n[dependencies]\nanyhow = \"1\"\n",
            ),
        ]);
        assert!(deps.unread.is_empty(), "{deps:?}");
        assert_eq!(
            find(&deps, "pkg:cargo/libfuzzer-sys").pin(),
            Pin::Known("0.4.7".into())
        );
        assert_eq!(
            find(&deps, "pkg:cargo/serde").pin(),
            Pin::Known("1.0.215".into())
        );
        assert_eq!(
            find(&deps, "pkg:cargo/anyhow").pin(),
            Pin::Known("1.0.93".into())
        );
    }

    /// An inherited, renamed git dependency moves the package its
    /// workspace's entry names, carried as its tool, and a git dependency
    /// named by its key moves that key.
    #[test]
    fn sixty_six_an_inherited_renamed_git_dependency() {
        let deps = read_files(&[
            (
                "Cargo.toml",
                "[workspace]\nmembers = [\"crates/a\"]\n\n[workspace.dependencies]\nwc = { package = \"weir-capture\", git = \"https://github.com/boomdrivedev/weir\", tag = \"v0.3.0\" }\n",
            ),
            (
                "crates/a/Cargo.toml",
                "[package]\nname = \"a\"\n\n[dependencies]\nwc = { workspace = true }\nsluice = { git = \"https://github.com/boomdrivedev/sluice\", tag = \"v0.97.2\" }\n",
            ),
        ]);
        let weir = find(&deps, "pkg:github/boomdrivedev/weir");
        let declared = &weir.declarations[0];
        assert_eq!(declared.says, "{ workspace = true }");
        assert_eq!(declared.label.as_deref(), Some("wc"));
        assert_eq!(declared.tool.as_deref(), Some("weir-capture"));
        assert_eq!(
            crate::moves::describe_move(&weir.identity, declared, "0.4.0", &[], None).as_deref(),
            Some("cargo update -p weir-capture")
        );
        let sluice = find(&deps, "pkg:github/boomdrivedev/sluice");
        assert_eq!(
            crate::moves::describe_move(
                &sluice.identity,
                &sluice.declarations[0],
                "0.97.5",
                &[],
                None
            )
            .as_deref(),
            Some("cargo update -p sluice")
        );
    }

    #[test]
    fn sixty_six_moving_serde() {
        let deps = workspace();
        let serde = &find(&deps, "pkg:cargo/serde").declarations[0];
        assert_eq!(
            crate::moves::describe_move(
                &find(&deps, "pkg:cargo/serde").identity,
                serde,
                "1.0.215",
                &[],
                Some(true)
            )
            .as_deref(),
            Some("cargo update -p serde")
        );
    }
}
