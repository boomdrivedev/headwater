//! The npm dependency description: each entry of `dependencies`,
//! `devDependencies` and `optionalDependencies` in every tracked
//! `package.json`, never one of `peerDependencies`, labelled by its name. A
//! registry range is `pkg:npm/<name>`, an alias `npm:<other>@<range>` is
//! `<other>`'s, and one naming GitHub, npm's `<owner>/<repo>` shorthand
//! among them, is `pkg:github/<owner>/<repo>`; one naming `workspace:`,
//! `file:` or `link:` is the repository's own, and any other is unread. The
//! pin is the version the nearest lockfile resolves for it, a module for
//! each lockfile's format.

mod bun;
mod package_lock;
mod pnpm;
mod yarn;

use std::collections::BTreeMap;

use serde_json::Value;

use crate::declaration::{Declaration, Dependency, Deps, Input, Pin, Unread, Unreadable};
use crate::files::{self, Files};
use crate::identity::{on_github, Identity};
use crate::version::{Rules, TagScheme};

/// The profile's name in a binding and a report.
pub const PROFILE: &str = "npm";

const MANIFEST: &str = "package.json";

/// The fields read, in order; `peerDependencies` is not one.
const FIELDS: [&str; 3] = ["dependencies", "devDependencies", "optionalDependencies"];

/// The lockfiles, in the order one is chosen where several stand in one
/// directory.
const LOCKS: [&str; 5] = [
    "package-lock.json",
    "npm-shrinkwrap.json",
    "bun.lock",
    "pnpm-lock.yaml",
    "yarn.lock",
];

/// What a lockfile resolves.
enum Lock {
    /// `package-lock.json` or `npm-shrinkwrap.json`.
    Package(package_lock::Lock),
    Bun(bun::Lock),
    Pnpm(pnpm::Lock),
    Yarn(yarn::Lock),
}

impl Lock {
    fn parse(path: &str, text: &str) -> Result<Lock, String> {
        match files::file_name(path) {
            "bun.lock" => bun::Lock::parse(text).map(Lock::Bun),
            "pnpm-lock.yaml" => pnpm::Lock::parse(text).map(Lock::Pnpm),
            "yarn.lock" => yarn::Lock::parse(text).map(Lock::Yarn),
            _ => package_lock::Lock::parse(text).map(Lock::Package),
        }
    }

    /// The version resolved for `name`, declared as `says` by the package
    /// in `member`, its directory from the lock's.
    fn resolve(&self, member: &str, name: &str, says: &str) -> Option<String> {
        match self {
            Lock::Package(lock) => lock.resolve(member, name),
            Lock::Bun(lock) => lock.resolve(member, name),
            Lock::Pnpm(lock) => lock.resolve(member, name),
            Lock::Yarn(lock) => lock.resolve(name, says),
        }
    }
}

/// What the profile reads of every tracked `package.json`; none where the
/// checkout tracks none, so that a repository that binds no description
/// binds this one only where it recognises a file.
pub fn read(files: &Files) -> Option<Deps> {
    let manifests: Vec<&str> = files.named(MANIFEST).collect();
    if manifests.is_empty() {
        return None;
    }
    let mut locks: BTreeMap<String, Result<Lock, String>> = BTreeMap::new();
    let mut deps = Deps::default();
    for path in manifests {
        let Some(text) = files.text(path) else {
            continue;
        };
        let manifest: Value = match serde_json::from_str(&text) {
            Ok(value) => value,
            Err(error) => {
                deps.unread
                    .push(unread(path, format!("{path} does not parse: {error}")));
                continue;
            }
        };
        let dir = files::parent(path);
        let lock_path = files.nearest(dir, &LOCKS);
        if let Some(lock_path) = &lock_path {
            locks.entry(lock_path.clone()).or_insert_with(|| {
                files
                    .text(lock_path)
                    .ok_or_else(|| format!("{lock_path} cannot be read"))
                    .and_then(|text| Lock::parse(lock_path, &text))
            });
        }
        let lock = lock_path
            .as_ref()
            .map(|lock_path| (lock_path.as_str(), &locks[lock_path]));
        for field in FIELDS {
            let Some(entries) = manifest.get(field).and_then(Value::as_object) else {
                continue;
            };
            for (name, said) in entries {
                let location = format!("{path}#/{field}/{name}");
                let says = said.as_str().unwrap_or_default();
                match declaration(name, says, &location, dir, lock) {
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

/// What a `package.json` entry names: none where it is the repository's
/// own, `workspace:`, `file:`, `link:` or a path written bare, and unread
/// where it names neither the registry nor GitHub.
fn declaration(
    name: &str,
    says: &str,
    location: &str,
    dir: &str,
    lock: Option<(&str, &Result<Lock, String>)>,
) -> Result<Option<(Identity, Declaration)>, Unreadable> {
    // A path written bare is one npm reads as `file:`.
    if ["workspace:", "file:", "link:", "./", "../", "/", "~/"]
        .iter()
        .any(|own| says.starts_with(own))
    {
        return Ok(None);
    }
    let base = Declaration {
        description: PROFILE.to_string(),
        location: location.to_string(),
        says: says.to_string(),
        pin: Pin::Unknown(String::new()),
        label: Some(name.to_string()),
        tag_scheme: None,
        range: None,
        claims: vec![],
        upstream: None,
        registry: None,
        tool: None,
        revision: None,
    };
    if let Some((owner, repo, reference)) = github(says) {
        // The ref gives the tag scheme where it spells a tag, and never the
        // pin, which is the lockfile's as for every declaration.
        let tag_scheme = reference
            .and_then(TagScheme::of_ref)
            .map(|(scheme, _)| scheme);
        let declaration = Declaration {
            pin: locked(name, says, dir, lock)?,
            tag_scheme,
            ..base
        };
        return Ok(Some((Identity::github(owner, repo), declaration)));
    }
    let (package, range) = match says.strip_prefix("npm:") {
        Some(alias) => alias_of(name, alias),
        None => (name.to_string(), says),
    };
    if range.contains("://") || range.contains(':') {
        return Err(Unreadable::fetching(
            Input::by_scheme(says),
            format!(
                "{name} names {says}, neither a version of npm's registry nor a repository on GitHub"
            ),
        ));
    }
    let identity = identity(&package).ok_or_else(|| format!("{package} is no npm package name"))?;
    let pin = locked(name, says, dir, lock)?;
    let range = node_semver::Range::parse(range)
        .is_ok()
        .then(|| range.to_string())
        .filter(|r| !r.is_empty());
    Ok(Some((identity, Declaration { pin, range, ..base })))
}

/// The version the lockfile resolves for `name`, declared as `says` by the
/// package in `dir`; unknown, saying why, where none stands or it resolves
/// none, and an error where it does not parse, so that every dependency it
/// would pin is unread and none is of unknown pin.
fn locked(
    name: &str,
    says: &str,
    dir: &str,
    lock: Option<(&str, &Result<Lock, String>)>,
) -> Result<Pin, String> {
    Ok(match lock {
        None => Pin::Unknown(format!("no lockfile resolves {name}")),
        Some((lock_path, Err(reason))) => {
            return Err(format!("the lockfile {lock_path} does not parse: {reason}"))
        }
        Some((lock_path, Ok(lock))) => {
            let member = member_of(files::parent(lock_path), dir);
            // A lock's text where a version goes is a pin only where it is
            // one: a git ref, as some locks write for a dependency on
            // GitHub, is none, and the pin is unknown.
            match lock.resolve(&member, name, says) {
                Some(version) if Rules::Semver.reads(&version) => {
                    Pin::Known(Rules::Semver.normal(&version))
                }
                Some(text) => Pin::Unknown(format!(
                    "{lock_path} names no version for {name}: it gives {text}"
                )),
                None => Pin::Unknown(format!("{lock_path} resolves no version for {name}")),
            }
        }
    })
}

/// The package and the range an alias `npm:<package>@<range>` names, a
/// scope's `@` kept; or, for the npm protocol with a range alone,
/// `npm:<range>` as Yarn Berry writes it, the declared name's own.
fn alias_of<'a>(name: &str, alias: &'a str) -> (String, &'a str) {
    if node_semver::Range::parse(alias).is_ok() {
        return (name.to_string(), alias);
    }
    let scoped = usize::from(alias.starts_with('@'));
    match alias[scoped..].split_once('@') {
        Some((package, range)) => (format!("{}{package}", &alias[..scoped]), range),
        None => (alias.to_string(), ""),
    }
}

/// `pkg:npm/<name>`, a scope percent-encoded as its namespace, as Package
/// URL spells it.
fn identity(package: &str) -> Option<Identity> {
    match package.strip_prefix('@') {
        Some(scoped) => {
            let (scope, name) = scoped.split_once('/')?;
            Identity::parse(&format!("pkg:npm/%40{scope}/{name}"))
        }
        None => Identity::parse(&format!("pkg:npm/{package}")),
    }
}

/// The owner, repository and ref of a dependency naming GitHub:
/// `github:<owner>/<repo>`, npm's `<owner>/<repo>` shorthand, or a git URL
/// whose host is github.com, each with an optional `#<ref>`.
fn github(says: &str) -> Option<(&str, &str, Option<&str>)> {
    let (path, reference) = match says.split_once('#') {
        Some((path, reference)) => (path, Some(reference)),
        None => (says, None),
    };
    let path = if let Some(rest) = path.strip_prefix("github:") {
        rest
    } else if let Some(rest) = on_github(path) {
        if !(path.starts_with("git") || path.ends_with(".git")) {
            return None;
        }
        rest
    } else if !path.contains(':') && !path.starts_with(['@', '.', '/', '~']) {
        path
    } else {
        return None;
    };
    let path = path.strip_suffix(".git").unwrap_or(path);
    let (owner, repo) = path.split_once('/')?;
    let named = |part: &str| {
        !part.is_empty()
            && part
                .chars()
                .all(|c| c.is_ascii_alphanumeric() || matches!(c, '-' | '_' | '.'))
    };
    if !named(owner) || !named(repo) {
        return None;
    }
    Some((owner, repo, reference))
}

/// The package's directory from the lock's: `apps/web` for
/// `apps/web/package.json` under a root lock.
fn member_of(lock_dir: &str, dir: &str) -> String {
    if lock_dir.is_empty() {
        return dir.to_string();
    }
    dir.strip_prefix(lock_dir)
        .map(|rest| rest.trim_start_matches('/').to_string())
        .unwrap_or_default()
}

/// The move npm spells: `npm update <name>` for a version inside the
/// declaration's range, and otherwise `npm install <name>@<version>`, an
/// alias's naming its package, `<name>@npm:<package>@<version>`, and a
/// dependency on GitHub's the tag its tag scheme spells,
/// `<name>@github:<owner>/<repo>#<tag>`.
pub fn describe_move(
    declaration: &Declaration,
    version: &str,
    inside: Option<bool>,
) -> Option<String> {
    let name = declaration.label.as_deref()?;
    if inside == Some(true) {
        return Some(format!("npm update {name}"));
    }
    if let Some((owner, repo, _)) = github(&declaration.says) {
        let tag = declaration
            .tag_scheme
            .clone()
            .unwrap_or_default()
            .tag_of(version);
        return Some(format!("npm install {name}@github:{owner}/{repo}#{tag}"));
    }
    match declaration.says.strip_prefix("npm:") {
        Some(alias) => match alias_of(name, alias) {
            (package, _) if package != name => {
                Some(format!("npm install {name}@npm:{package}@{version}"))
            }
            _ => Some(format!("npm install {name}@{version}")),
        },
        None => Some(format!("npm install {name}@{version}")),
    }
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

    const LOCK: &str = r#"{"lockfileVersion": 3, "packages": {
      "": {"dependencies": {"react": "^18.2.0"}},
      "node_modules/react": {"version": "18.3.1"},
      "node_modules/@babel/core": {"version": "7.26.0"},
      "node_modules/zod": {"version": "3.22.0"},
      "apps/web/node_modules/zod": {"version": "3.23.8"},
      "node_modules/preact": {"name": "preact", "version": "10.24.3"},
      "node_modules/cli": {"version": "1.2.0", "resolved": "git+ssh://git@github.com/acme/cli.git#4b7bdae0c1f5e3a2b9d8c7f6e5d4c3b2a1f0e9d8"}
    }}"#;

    #[test]
    fn c2_a_peer_dependency_is_none() {
        let deps = read_files(&[(
            "package.json",
            r#"{"dependencies": {"react": "^18.2.0"}, "devDependencies": {"vitest": "^2.1.0"},
                "optionalDependencies": {"fsevents": "^2.3.3"}, "peerDependencies": {"react-dom": "^18"}}"#,
        )]);
        let mut read: Vec<String> = deps
            .dependencies
            .iter()
            .map(|d| d.identity.to_string())
            .collect();
        read.sort();
        assert_eq!(
            read,
            vec!["pkg:npm/fsevents", "pkg:npm/react", "pkg:npm/vitest"]
        );
        let vitest = &find(&deps, "pkg:npm/vitest").declarations[0];
        assert_eq!(vitest.location, "package.json#/devDependencies/vitest");
        assert_eq!(vitest.label.as_deref(), Some("vitest"));
        assert!(deps.unread.is_empty(), "{deps:?}");
    }

    #[test]
    fn c1_a_scoped_package() {
        let deps = read_files(&[
            (
                "package.json",
                r#"{"dependencies": {"@babel/core": "^7.24.0"}}"#,
            ),
            ("package-lock.json", LOCK),
        ]);
        let babel = find(&deps, "pkg:npm/%40babel/core");
        assert_eq!(babel.declarations[0].range.as_deref(), Some("^7.24.0"));
        assert_eq!(babel.pin(), Pin::Known("7.26.0".into()));
    }

    #[test]
    fn one_a_workspace_package_and_a_tarball_url() {
        let deps = read_files(&[(
            "package.json",
            r#"{"dependencies": {"@acme/ui": "workspace:*", "left-pad": "https://example.com/left-pad.tgz"}}"#,
        )]);
        assert!(deps.dependencies.is_empty());
        assert_eq!(deps.unread.len(), 1);
        assert_eq!(
            deps.unread[0].location,
            "package.json#/dependencies/left-pad"
        );
        assert!(deps.unread[0]
            .reason
            .contains("https://example.com/left-pad.tgz"));
    }

    /// A path written bare is one npm reads as `file:`, the repository's
    /// own and no declaration.
    #[test]
    fn c2_a_bare_path_is_the_repositorys_own() {
        let deps = read_files(&[(
            "apps/web/package.json",
            r#"{"dependencies": {"shared": "../shared", "ui": "./ui", "abs": "/opt/pkg", "home": "~/pkg"}}"#,
        )]);
        assert!(deps.dependencies.is_empty(), "{deps:?}");
        assert!(deps.unread.is_empty(), "{deps:?}");
    }

    /// GitHub is a URL's host, so a git URL on any other host is unread,
    /// naming it.
    #[test]
    fn c2_a_url_on_another_host_is_unread() {
        let deps = read_files(&[(
            "package.json",
            r#"{"dependencies": {"a": "git+https://notgithub.com/acme/a.git", "b": "git+https://github.example.com/acme/b.git"}}"#,
        )]);
        assert!(deps.dependencies.is_empty(), "{deps:?}");
        assert_eq!(deps.unread.len(), 2);
        assert!(deps.unread[0].reason.contains("notgithub.com/acme/a.git"));
        assert!(deps.unread[1]
            .reason
            .contains("github.example.com/acme/b.git"));
    }

    #[test]
    fn repository_scope_an_npm_url_gives_its_scheme_and_address() {
        let deps = read_files(&[(
            "package.json",
            r#"{"dependencies": {"a": "git+https://notgithub.com/acme/a.git", "b": "https://example.org/b-1.0.0.tgz"}}"#,
        )]);
        let inputs: Vec<_> = deps.unread.iter().map(|u| u.input.clone()).collect();
        assert_eq!(
            inputs,
            vec![
                Some(Input::new(
                    "git+https",
                    "git+https://notgithub.com/acme/a.git"
                )),
                Some(Input::new("https", "https://example.org/b-1.0.0.tgz")),
            ]
        );
    }

    #[test]
    fn c2_an_alias_and_a_github_dependency() {
        let deps = read_files(&[
            (
                "package.json",
                r#"{"dependencies": {"react": "npm:preact@^10.24.0", "cli": "github:acme/cli#v1.2.0",
                    "tool": "git+https://github.com/acme/tool.git"}}"#,
            ),
            ("package-lock.json", LOCK),
        ]);
        let preact = find(&deps, "pkg:npm/preact");
        assert_eq!(preact.declarations[0].label.as_deref(), Some("react"));
        assert_eq!(preact.declarations[0].range.as_deref(), Some("^10.24.0"));
        let cli = find(&deps, "pkg:github/acme/cli");
        assert_eq!(cli.pin(), Pin::Known("1.2.0".into()));
        assert_eq!(
            cli.declarations[0]
                .tag_scheme
                .as_ref()
                .map(|s| s.prefix.as_str()),
            Some("v")
        );
        let tool = find(&deps, "pkg:github/acme/tool");
        assert!(
            matches!(tool.pin(), Pin::Unknown(why) if why.contains("package-lock.json resolves no version for tool"))
        );
    }

    /// npm reads `<owner>/<repo>` as `github:<owner>/<repo>`, so the
    /// shorthand names GitHub, its ref giving the tag scheme.
    #[test]
    fn c2_npms_github_shorthand() {
        let deps = read_files(&[(
            "package.json",
            r#"{"dependencies": {"cli": "acme/cli#v1.2.0", "tool": "acme/tool.js"}}"#,
        )]);
        assert!(deps.unread.is_empty(), "{deps:?}");
        let cli = find(&deps, "pkg:github/acme/cli");
        assert_eq!(cli.declarations[0].label.as_deref(), Some("cli"));
        assert_eq!(
            cli.declarations[0]
                .tag_scheme
                .as_ref()
                .map(|s| s.prefix.as_str()),
            Some("v")
        );
        let tool = find(&deps, "pkg:github/acme/tool.js");
        assert_eq!(tool.declarations[0].tag_scheme, None);
    }

    /// A dependency on GitHub is pinned at the version the lockfile
    /// resolves, never at its ref, and takes its tag scheme from a ref that
    /// spells a tag alone.
    #[test]
    fn three_a_github_dependency_is_pinned_by_its_lock() {
        let manifest = r#"{"dependencies": {"cli": "github:acme/cli#4b7bdae",
            "fmt": "github:acme/fmt#abcdef12", "lint": "github:acme/lint#semver:^1.2.0",
            "tool": "git+https://github.com/acme/tool.git#tool-v2.0.0"}}"#;
        let lock = r#"{"lockfileVersion": 3, "packages": {
          "node_modules/cli": {"version": "1.2.0"},
          "node_modules/fmt": {"version": "0.3.1"},
          "node_modules/lint": {"version": "1.4.0"},
          "node_modules/tool": {"version": "2.0.0"}
        }}"#;
        let deps = read_files(&[("package.json", manifest), ("package-lock.json", lock)]);
        for (identity, version) in [
            ("pkg:github/acme/cli", "1.2.0"),
            ("pkg:github/acme/fmt", "0.3.1"),
            ("pkg:github/acme/lint", "1.4.0"),
        ] {
            let dependency = find(&deps, identity);
            assert_eq!(dependency.pin(), Pin::Known(version.into()), "{identity}");
            assert_eq!(dependency.declarations[0].tag_scheme, None, "{identity}");
        }
        let tool = find(&deps, "pkg:github/acme/tool");
        assert_eq!(tool.pin(), Pin::Known("2.0.0".into()));
        assert_eq!(
            tool.declarations[0]
                .tag_scheme
                .as_ref()
                .map(|s| s.prefix.as_str()),
            Some("tool-v")
        );

        let unlocked = read_files(&[("package.json", manifest)]);
        assert!(
            matches!(&find(&unlocked, "pkg:github/acme/cli").declarations[0].pin, Pin::Unknown(why) if why == "no lockfile resolves cli")
        );
    }

    /// A lock's text where a version goes is a pin only where it is a
    /// version: a first-format alias's after its package's name, and a git
    /// ref none.
    #[test]
    fn three_a_lock_that_names_no_version() {
        let manifest = r#"{"dependencies": {"cli": "github:acme/cli#4b7bdae",
            "react": "npm:preact@^10.24.0", "ui": "npm:@acme/ui@^2.0.0"}}"#;
        let first = r#"{"lockfileVersion": 1, "dependencies": {
          "cli": {"version": "github:acme/cli#4b7bdae0c1f5", "from": "github:acme/cli#4b7bdae"},
          "react": {"version": "npm:preact@10.24.3"},
          "ui": {"version": "npm:@acme/ui@2.1.0"}
        }}"#;
        let bun = r#"{"lockfileVersion": 1, "packages": {
          "cli": ["cli@github:acme/cli#4b7bdae", {}, "acme-cli-4b7bdae"],
          "react": ["preact@10.24.3", "", {}, "sha512-x"],
          "ui": ["@acme/ui@2.1.0", "", {}, "sha512-y"],
        }}"#;
        let deps = read_files(&[
            ("a/package.json", manifest),
            ("a/package-lock.json", first),
            ("b/package.json", manifest),
            ("b/bun.lock", bun),
        ]);
        assert!(deps.unread.is_empty(), "{deps:?}");
        let cli = find(&deps, "pkg:github/acme/cli");
        assert_eq!(cli.declarations.len(), 2);
        for (declaration, lock, text) in [
            (
                &cli.declarations[0],
                "a/package-lock.json",
                "github:acme/cli#4b7bdae0c1f5",
            ),
            (
                &cli.declarations[1],
                "b/bun.lock",
                "github:acme/cli#4b7bdae",
            ),
        ] {
            assert_eq!(
                declaration.pin,
                Pin::Unknown(format!("{lock} names no version for cli: it gives {text}"))
            );
        }
        let preact = find(&deps, "pkg:npm/preact");
        assert!(preact
            .declarations
            .iter()
            .all(|d| d.pin == Pin::Known("10.24.3".into())));
        let ui = find(&deps, "pkg:npm/%40acme/ui");
        assert!(ui
            .declarations
            .iter()
            .all(|d| d.pin == Pin::Known("2.1.0".into())));
    }

    /// The npm protocol with a range alone names the declared name's own
    /// package at that range.
    #[test]
    fn c2_the_npm_protocol_with_a_range_alone() {
        let deps = read_files(&[
            (
                "package.json",
                r#"{"dependencies": {"react": "npm:^18.2.0"}}"#,
            ),
            ("package-lock.json", LOCK),
        ]);
        assert!(deps.unread.is_empty(), "{deps:?}");
        let react = find(&deps, "pkg:npm/react");
        assert_eq!(react.declarations[0].range.as_deref(), Some("^18.2.0"));
        assert_eq!(react.pin(), Pin::Known("18.3.1".into()));
        assert_eq!(
            crate::moves::describe_move(
                &react.identity,
                &react.declarations[0],
                "19.0.0",
                &[],
                Some(false)
            )
            .as_deref(),
            Some("npm install react@19.0.0")
        );
        let preact = read_files(&[(
            "package.json",
            r#"{"dependencies": {"react": "npm:preact@^10.24.0"}}"#,
        )]);
        let preact = find(&preact, "pkg:npm/preact");
        assert_eq!(
            crate::moves::describe_move(
                &preact.identity,
                &preact.declarations[0],
                "10.25.0",
                &[],
                Some(true)
            )
            .as_deref(),
            Some("npm update react")
        );
    }

    #[test]
    fn c2_a_package_lock_pins_react() {
        let deps = read_files(&[
            ("package.json", r#"{"dependencies": {"react": "^18.2.0"}}"#),
            ("package-lock.json", LOCK),
        ]);
        assert_eq!(
            find(&deps, "pkg:npm/react").pin(),
            Pin::Known("18.3.1".into())
        );
    }

    #[test]
    fn c2_a_workspace_member_under_the_roots_lock() {
        let deps = read_files(&[
            ("package.json", r#"{"workspaces": ["apps/*"]}"#),
            (
                "apps/web/package.json",
                r#"{"dependencies": {"zod": "^3.23.0"}}"#,
            ),
            ("package-lock.json", LOCK),
        ]);
        let zod = find(&deps, "pkg:npm/zod");
        assert_eq!(
            zod.declarations[0].location,
            "apps/web/package.json#/dependencies/zod"
        );
        assert_eq!(zod.pin(), Pin::Known("3.23.8".into()));
    }

    #[test]
    fn three_no_lockfile_is_an_unknown_pin() {
        let deps = read_files(&[("package.json", r#"{"dependencies": {"react": "^18.2.0"}}"#)]);
        assert!(
            matches!(find(&deps, "pkg:npm/react").pin(), Pin::Unknown(why) if why.contains("no lockfile resolves react"))
        );
    }

    #[test]
    fn one_a_broken_package_lock_is_unread() {
        let deps = read_files(&[
            (
                "package.json",
                r#"{"dependencies": {"react": "^18.2.0", "zod": "^3.23.0"}}"#,
            ),
            ("package-lock.json", "{ not json"),
        ]);
        assert!(deps.dependencies.is_empty());
        assert_eq!(deps.unread.len(), 2);
        assert!(deps
            .unread
            .iter()
            .all(|u| u.reason.contains("package-lock.json")));
    }

    /// An alias moves outside its range by its package's name, and a
    /// dependency on GitHub, which has no range, by the tag its tag scheme
    /// spells.
    #[test]
    fn sixty_six_an_alias_and_a_dependency_on_github() {
        let deps = read_files(&[(
            "package.json",
            r#"{"dependencies": {"react": "npm:preact@^10.24.0", "cli": "github:acme/cli#v1.2.0"}}"#,
        )]);
        let move_of = |identity: &str, version: &str| {
            let dependency = find(&deps, identity);
            let declaration = &dependency.declarations[0];
            let inside = declaration
                .range
                .as_deref()
                .and_then(|range| Rules::Semver.inside(PROFILE, range, version));
            crate::moves::describe_move(&dependency.identity, declaration, version, &[], inside)
        };
        assert_eq!(
            move_of("pkg:npm/preact", "11.0.0").as_deref(),
            Some("npm install react@npm:preact@11.0.0")
        );
        assert_eq!(
            move_of("pkg:npm/preact", "10.25.0").as_deref(),
            Some("npm update react")
        );
        assert_eq!(
            move_of("pkg:github/acme/cli", "1.3.0").as_deref(),
            Some("npm install cli@github:acme/cli#v1.3.0")
        );
    }

    #[test]
    fn sixty_six_inside_and_outside_the_range() {
        let deps = read_files(&[("package.json", r#"{"dependencies": {"react": "^18.2.0"}}"#)]);
        let react = &find(&deps, "pkg:npm/react").declarations[0];
        assert_eq!(
            crate::moves::describe_move(
                &find(&deps, "pkg:npm/react").identity,
                react,
                "18.3.1",
                &[],
                Some(true)
            )
            .as_deref(),
            Some("npm update react")
        );
        assert_eq!(
            crate::moves::describe_move(
                &find(&deps, "pkg:npm/react").identity,
                react,
                "19.0.0",
                &[],
                Some(false)
            )
            .as_deref(),
            Some("npm install react@19.0.0")
        );
    }
}
