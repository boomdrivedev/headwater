//! The Python dependency description: each requirement of
//! `[project] dependencies`, of every extra in
//! `[project.optional-dependencies]` and of every group in
//! `[dependency-groups]` in every tracked `pyproject.toml`, and each
//! requirement line of every tracked `requirements*.txt`, labelled by its
//! name as written. A requirement is `pkg:pypi/<name>`, its name normalised
//! as PyPI normalises it, or `pkg:github/<owner>/<repo>` where it names a
//! GitHub URL. The pin is the version the nearest `uv.lock` or
//! `poetry.lock` resolves, else the one version a `==` names; the range is
//! the requirement's specifiers.

use std::collections::BTreeMap;
use std::str::FromStr;

use pep508_rs::{Requirement, VersionOrUrl};

use crate::declaration::{Declaration, Dependency, Deps, Input, Pin, Unread, Unreadable};
use crate::files::{self, Files};
use crate::identity::{on_github, Identity};
use crate::version::{Rules, TagScheme};

/// The profile's name in a binding and a report.
pub const PROFILE: &str = "python";

const PYPROJECT: &str = "pyproject.toml";

/// The locks, in the order one is chosen where both stand in one
/// directory.
const LOCKS: [&str; 2] = ["uv.lock", "poetry.lock"];

/// The one version a lock resolves for a name and the index it came from,
/// or every version where it resolves several.
type Resolved = Result<(String, Option<String>), Vec<String>>;

/// What a lock resolves: each package's versions, and the index each came
/// from where the lock names one.
struct Lock {
    resolved: BTreeMap<String, Vec<(String, Option<String>)>>,
}

impl Lock {
    fn parse(path: &str, text: &str) -> Result<Lock, String> {
        let value: toml::Table = toml::from_str(text).map_err(|e| e.message().to_string())?;
        let packages = value
            .get("package")
            .and_then(toml::Value::as_array)
            .ok_or("it lists no [[package]]")?;
        let poetry = files::file_name(path) == "poetry.lock";
        let mut resolved: BTreeMap<String, Vec<(String, Option<String>)>> = BTreeMap::new();
        for package in packages {
            let text = |field: &str| package.get(field).and_then(toml::Value::as_str);
            let (Some(name), Some(version)) = (text("name"), text("version")) else {
                continue;
            };
            let source = package.get("source");
            let at = |field: &str| {
                source
                    .and_then(|s| s.get(field))
                    .and_then(toml::Value::as_str)
            };
            let registry = if poetry {
                at("url").filter(|_| at("type") == Some("legacy"))
            } else {
                at("registry")
            };
            resolved
                .entry(normalise(name))
                .or_default()
                .push((version.to_string(), registry.map(str::to_string)));
        }
        Ok(Lock { resolved })
    }

    /// The one version the lock resolves for `name`, and its index; an
    /// error where it resolves several.
    fn resolve(&self, name: &str) -> Option<Resolved> {
        let found = self.resolved.get(&normalise(name))?;
        let mut versions: Vec<String> = found.iter().map(|(v, _)| v.clone()).collect();
        versions.dedup();
        Some(match versions.as_slice() {
            [_] => Ok(found[0].clone()),
            _ => Err(versions),
        })
    }
}

/// PyPI's normal form of a name: lowercased, each run of `-`, `_` and `.`
/// one `-`, the name a Package URL of PyPI carries.
pub fn normalise(name: &str) -> String {
    let mut out = String::with_capacity(name.len());
    let mut run = false;
    for c in name.chars() {
        if matches!(c, '-' | '_' | '.') {
            if !run {
                out.push('-');
            }
            run = true;
        } else {
            out.push(c.to_ascii_lowercase());
            run = false;
        }
    }
    out
}

/// One requirement as a file writes it, and where.
struct Written {
    location: String,
    text: String,
}

/// What the profile reads of every tracked `pyproject.toml` and
/// `requirements*.txt`; none where the checkout tracks none, so that a
/// repository that binds no description binds this one only where it
/// recognises a file.
pub fn read(files: &Files) -> Option<Deps> {
    let sources: Vec<&str> = files
        .paths()
        .filter(|path| {
            let name = files::file_name(path);
            name == PYPROJECT || (name.starts_with("requirements") && name.ends_with(".txt"))
        })
        .collect();
    if sources.is_empty() {
        return None;
    }
    let mut locks: BTreeMap<String, Result<Lock, String>> = BTreeMap::new();
    let mut deps = Deps::default();
    for path in sources {
        let Some(text) = files.text(path) else {
            continue;
        };
        let written = if files::file_name(path) == PYPROJECT {
            pyproject(path, &text)
        } else {
            Ok(requirements(path, &text, &mut deps.unread))
        };
        let written = match written {
            Ok(written) => written,
            Err(reason) => {
                deps.unread.push(unread(path, reason));
                continue;
            }
        };
        let lock_path = files.nearest(files::parent(path), &LOCKS);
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
        for one in written {
            match declaration(&one, lock) {
                Ok((identity, declaration)) => deps.dependencies.push(Dependency {
                    identity,
                    declarations: vec![declaration],
                }),
                Err(unreadable) => deps
                    .unread
                    .push(Unread::of(PROFILE, &one.location, unreadable)),
            }
        }
    }
    Some(Deps::merge([deps]))
}

fn unread(location: &str, reason: String) -> Unread {
    Unread::of(PROFILE, location, reason.into())
}

/// The name as a requirement writes it, before any extra, specifier,
/// URL or marker.
fn written_name(requirement: &str) -> &str {
    let requirement = requirement.trim_start();
    let end = requirement
        .find(|c: char| !(c.is_ascii_alphanumeric() || matches!(c, '-' | '_' | '.')))
        .unwrap_or(requirement.len());
    &requirement[..end]
}

/// The requirements of a `pyproject.toml`, each located by its table and
/// its name.
fn pyproject(path: &str, text: &str) -> Result<Vec<Written>, String> {
    let value: toml::Table =
        toml::from_str(text).map_err(|e| format!("{path} does not parse: {}", e.message()))?;
    let mut written = Vec::new();
    let mut list = |table: String, requirements: Option<&toml::Value>| {
        for requirement in requirements
            .and_then(toml::Value::as_array)
            .into_iter()
            .flatten()
            .filter_map(toml::Value::as_str)
        {
            written.push(Written {
                location: format!("{path}#/{table}/{}", written_name(requirement)),
                text: requirement.to_string(),
            });
        }
    };
    let project = value.get("project");
    list(
        "project/dependencies".to_string(),
        project.and_then(|p| p.get("dependencies")),
    );
    for (extra, requirements) in project
        .and_then(|p| p.get("optional-dependencies"))
        .and_then(toml::Value::as_table)
        .into_iter()
        .flatten()
    {
        list(
            format!("project/optional-dependencies/{extra}"),
            Some(requirements),
        );
    }
    // A group's `{include-group = "…"}` names another group, not a
    // requirement.
    for (group, requirements) in value
        .get("dependency-groups")
        .and_then(toml::Value::as_table)
        .into_iter()
        .flatten()
    {
        list(format!("dependency-groups/{group}"), Some(requirements));
    }
    Ok(written)
}

/// The requirement lines of a requirements file, each at its line: an
/// option, a comment and an editable path are none.
fn requirements(path: &str, text: &str, unread_lines: &mut Vec<Unread>) -> Vec<Written> {
    let mut written = Vec::new();
    for (n, line) in text.lines().enumerate() {
        let line = match line.find(" #") {
            Some(at) => &line[..at],
            None => line,
        };
        let line = match line.find(" --") {
            Some(at) => &line[..at],
            None => line,
        };
        let line = line.trim().trim_end_matches('\\').trim();
        if line.is_empty() || line.starts_with('#') || line.starts_with('-') {
            continue;
        }
        let location = format!("{path}:{}", n + 1);
        if let Err(error) = Requirement::<pep508_rs::VerbatimUrl>::from_str(line) {
            unread_lines.push(unread(
                &location,
                format!("{line} is no requirement: {}", error.message),
            ));
            continue;
        }
        written.push(Written {
            location,
            text: line.to_string(),
        });
    }
    written
}

fn declaration(
    written: &Written,
    lock: Option<(&str, &Result<Lock, String>)>,
) -> Result<(Identity, Declaration), Unreadable> {
    let requirement = Requirement::<pep508_rs::VerbatimUrl>::from_str(&written.text)
        .map_err(|e| format!("{} is no requirement: {}", written.text, e.message))?;
    let label = written_name(&written.text).to_string();
    let base = Declaration {
        description: PROFILE.to_string(),
        location: written.location.clone(),
        says: written.text.clone(),
        pin: Pin::Unknown(String::new()),
        label: Some(label.clone()),
        tag_scheme: None,
        range: None,
        claims: vec![],
        upstream: None,
        registry: None,
        tool: None,
        revision: None,
    };
    let name = requirement.name.to_string();
    let (identity, tag_scheme, specifiers) = match &requirement.version_or_url {
        Some(VersionOrUrl::Url(url)) => {
            let url = url.to_string();
            let Some((owner, repo, reference)) = github(&url) else {
                return Err(Unreadable::fetching(
                    Input::by_scheme(&url),
                    format!(
                        "{label} names {url}, neither a version of an index nor a repository on GitHub"
                    ),
                ));
            };
            // The ref gives the tag scheme where it spells a tag, and never
            // the pin, which is the lock's as for every requirement.
            let tag_scheme = reference
                .and_then(TagScheme::of_ref)
                .map(|(scheme, _)| scheme);
            (Identity::github(owner, repo), tag_scheme, None)
        }
        version_or_url => {
            let specifiers = match version_or_url {
                Some(VersionOrUrl::VersionSpecifier(specifiers)) => Some(specifiers),
                _ => None,
            };
            let identity = Identity::parse(&format!("pkg:pypi/{}", normalise(&name)))
                .ok_or_else(|| format!("{name} is no PyPI name"))?;
            (identity, None, specifiers)
        }
    };
    let range = specifiers.filter(|s| !s.is_empty()).map(|s| s.to_string());
    // The one version a `==` names, where every other specifier admits it.
    let exact = specifiers.and_then(|specifiers| {
        let equal: Vec<_> = specifiers
            .iter()
            .filter(|one| one.operator() == &pep440_rs::Operator::Equal)
            .collect();
        match equal.as_slice() {
            [one] if specifiers.contains(one.version()) => Some(one.version().to_string()),
            _ => None,
        }
    });
    let (pin, registry) = match lock {
        Some((lock_path, Err(reason))) => {
            return Err(format!("the lock {lock_path} does not parse: {reason}").into())
        }
        Some((lock_path, Ok(lock))) => match lock.resolve(&name) {
            Some(Ok((version, registry))) => (Pin::Known(Rules::Pep440.normal(&version)), registry),
            Some(Err(versions)) => (
                Pin::Unknown(format!(
                    "{lock_path} resolves {name} to several versions: {}",
                    versions.join(", ")
                )),
                None,
            ),
            None => (exact_or_unknown(exact, &label, Some(lock_path)), None),
        },
        None => (exact_or_unknown(exact, &label, None), None),
    };
    Ok((
        identity,
        Declaration {
            pin,
            range,
            registry,
            tag_scheme,
            ..base
        },
    ))
}

/// The one version a `==` names, else an unknown pin saying why.
fn exact_or_unknown(exact: Option<String>, label: &str, lock: Option<&str>) -> Pin {
    match exact {
        Some(version) => Pin::Known(Rules::Pep440.normal(&version)),
        None => Pin::Unknown(match lock {
            Some(lock) => format!("{lock} resolves no version for {label}, and no == names one"),
            None => format!("no lock resolves {label}, and no == names one version"),
        }),
    }
}

/// The owner, repository and ref of a URL whose host is github.com:
/// `<…>github.com/<owner>/<repo>[.git][@<ref>]`.
fn github(url: &str) -> Option<(&str, &str, Option<&str>)> {
    let rest = on_github(url)?;
    let rest = rest.split(['#', '?']).next()?;
    let (path, reference) = match rest.rsplit_once('@') {
        Some((path, reference)) => (path, Some(reference)),
        None => (rest, None),
    };
    let mut parts = path.split('/');
    let owner = parts.next().filter(|o| !o.is_empty())?;
    let repo = parts.next().filter(|r| !r.is_empty())?;
    Some((owner, repo.strip_suffix(".git").unwrap_or(repo), reference))
}

/// The move uv spells: `uv lock --upgrade-package <name>`.
pub fn describe_move(declaration: &Declaration) -> Option<String> {
    let name = declaration.label.as_deref()?;
    Some(format!("uv lock --upgrade-package {name}"))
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

    const PYPROJECT_TEXT: &str = r#"
[project]
name = "app"
dependencies = ["fastapi>=0.110", "Typing_Extensions>=4.8"]

[project.optional-dependencies]
server = ["uvicorn"]

[dependency-groups]
dev = ["pytest", {include-group = "lint"}]
lint = []
"#;

    const UV_LOCK: &str = r#"
version = 1

[[package]]
name = "app"
version = "0.1.0"
source = { editable = "." }

[[package]]
name = "fastapi"
version = "0.115.4"
source = { registry = "https://pypi.org/simple" }
"#;

    #[test]
    fn c2_a_group_and_an_extra() {
        let deps = read_files(&[("pyproject.toml", PYPROJECT_TEXT)]);
        let location = |id: &str| find(&deps, id).declarations[0].location.clone();
        assert_eq!(
            location("pkg:pypi/fastapi"),
            "pyproject.toml#/project/dependencies/fastapi"
        );
        assert_eq!(
            location("pkg:pypi/uvicorn"),
            "pyproject.toml#/project/optional-dependencies/server/uvicorn"
        );
        assert_eq!(
            location("pkg:pypi/pytest"),
            "pyproject.toml#/dependency-groups/dev/pytest"
        );
    }

    #[test]
    fn one_options_and_a_broken_line() {
        let deps = read_files(&[(
            "requirements-dev.txt",
            "--index-url https://example.com/simple\n# tools\nruff==0.6.9\nruff ===\n-e ./local\n",
        )]);
        let ruff = find(&deps, "pkg:pypi/ruff");
        assert_eq!(ruff.declarations[0].location, "requirements-dev.txt:3");
        assert_eq!(deps.dependencies.len(), 1);
        assert_eq!(deps.unread.len(), 1);
        assert_eq!(deps.unread[0].location, "requirements-dev.txt:4");
        assert!(
            deps.unread[0].reason.contains("ruff === is no requirement"),
            "{deps:?}"
        );
    }

    #[test]
    fn c1_a_name_spelled_otherwise() {
        let deps = read_files(&[("pyproject.toml", PYPROJECT_TEXT)]);
        let typing = find(&deps, "pkg:pypi/typing-extensions");
        assert_eq!(
            typing.declarations[0].label.as_deref(),
            Some("Typing_Extensions")
        );
    }

    #[test]
    fn c2_a_github_url_and_another_url() {
        let deps = read_files(&[(
            "requirements.txt",
            "tool @ git+https://github.com/acme/tool.git@v1.2.0\nother @ https://example.com/other-1.0.tar.gz\n",
        )]);
        let tool = find(&deps, "pkg:github/acme/tool");
        assert!(
            matches!(tool.pin(), Pin::Unknown(why) if why.contains("no lock resolves tool")),
            "{tool:?}"
        );
        assert_eq!(
            tool.declarations[0]
                .tag_scheme
                .as_ref()
                .map(|s| s.prefix.as_str()),
            Some("v")
        );
        assert!(deps.unread[0]
            .reason
            .contains("https://example.com/other-1.0.tar.gz"));
    }

    /// A requirement on GitHub is pinned at the version the lock resolves,
    /// never at its ref, a commit's giving no tag scheme.
    #[test]
    fn three_a_github_dependency_is_pinned_by_its_lock() {
        let lock = r#"
version = 1

[[package]]
name = "tool"
version = "1.2.0"
source = { git = "https://github.com/acme/tool.git?rev=4b7bdae#4b7bdae0c1f5e3a2b9d8c7f6e5d4c3b2a1f0e9d8" }

[[package]]
name = "lint"
version = "0.4.0"
source = { git = "https://github.com/acme/lint.git?tag=v0.4.0#abcdef1234567890abcdef1234567890abcdef12" }
"#;
        let deps = read_files(&[
            (
                "requirements.txt",
                "tool @ git+https://github.com/acme/tool.git@4b7bdae\nlint @ git+https://github.com/acme/lint.git@v0.4.0\n",
            ),
            ("uv.lock", lock),
        ]);
        let tool = find(&deps, "pkg:github/acme/tool");
        assert_eq!(tool.pin(), Pin::Known("1.2.0".into()));
        assert_eq!(tool.declarations[0].tag_scheme, None);
        assert_eq!(tool.declarations[0].registry, None);
        let lint = find(&deps, "pkg:github/acme/lint");
        assert_eq!(lint.pin(), Pin::Known("0.4.0".into()));
        assert_eq!(
            lint.declarations[0]
                .tag_scheme
                .as_ref()
                .map(|s| s.prefix.as_str()),
            Some("v")
        );
    }

    /// GitHub is a URL's host, so a URL on any other host is unread, naming
    /// it.
    #[test]
    fn c2_a_url_on_another_host_is_unread() {
        let deps = read_files(&[(
            "requirements.txt",
            "a @ git+https://notgithub.com/acme/a.git@v1.0.0\nb @ https://github.example.com/acme/b.tar.gz\n",
        )]);
        assert!(deps.dependencies.is_empty(), "{deps:?}");
        assert_eq!(deps.unread.len(), 2);
        assert!(deps.unread[0].reason.contains("notgithub.com/acme/a.git"));
        assert!(deps.unread[1]
            .reason
            .contains("github.example.com/acme/b.tar.gz"));
    }

    #[test]
    fn repository_scope_a_python_url_gives_its_scheme_and_address() {
        let deps = read_files(&[(
            "requirements.txt",
            "b @ https://github.example.com/acme/b.tar.gz\n",
        )]);
        assert_eq!(
            deps.unread[0].input,
            Some(Input::new(
                "https",
                "https://github.example.com/acme/b.tar.gz"
            ))
        );
    }

    #[test]
    fn c2_a_uv_lock() {
        let deps = read_files(&[("pyproject.toml", PYPROJECT_TEXT), ("uv.lock", UV_LOCK)]);
        let fastapi = &find(&deps, "pkg:pypi/fastapi").declarations[0];
        assert_eq!(fastapi.pin, Pin::Known("0.115.4".into()));
        assert_eq!(fastapi.range.as_deref(), Some(">=0.110"));
        assert_eq!(fastapi.registry.as_deref(), Some("https://pypi.org/simple"));
    }

    #[test]
    fn c2_a_poetry_lock_names_its_source() {
        let poetry = r#"
[[package]]
name = "fastapi"
version = "0.115.4"

[package.source]
type = "legacy"
url = "https://pypi.example.com/simple"
reference = "private"
"#;
        let deps = read_files(&[("pyproject.toml", PYPROJECT_TEXT), ("poetry.lock", poetry)]);
        let fastapi = &find(&deps, "pkg:pypi/fastapi").declarations[0];
        assert_eq!(fastapi.pin, Pin::Known("0.115.4".into()));
        assert_eq!(
            fastapi.registry.as_deref(),
            Some("https://pypi.example.com/simple")
        );
    }

    #[test]
    fn three_an_exact_requirement_and_a_loose_one_with_no_lock() {
        let deps = read_files(&[("requirements.txt", "ruff==0.6.9\nhttpx>=0.27\n")]);
        let ruff = find(&deps, "pkg:pypi/ruff");
        assert_eq!(ruff.pin(), Pin::Known("0.6.9".into()));
        assert_eq!(ruff.declarations[0].range.as_deref(), Some("==0.6.9"));
        assert!(matches!(
            find(&deps, "pkg:pypi/httpx").pin(),
            Pin::Unknown(why) if why.contains("no lock resolves httpx") && why.contains("==")
        ));
    }

    /// One `==` beside a bound that admits it names the pin.
    #[test]
    fn three_an_exact_version_beside_a_bound() {
        let deps = read_files(&[("requirements.txt", "ruff==0.6.9,<1\nblack==24.1.0,>=25\n")]);
        let ruff = find(&deps, "pkg:pypi/ruff");
        assert_eq!(ruff.pin(), Pin::Known("0.6.9".into()));
        assert_eq!(ruff.declarations[0].range.as_deref(), Some("==0.6.9, <1"));
        assert!(matches!(
            find(&deps, "pkg:pypi/black").pin(),
            Pin::Unknown(why) if why.contains("no == names one")
        ));
    }

    #[test]
    fn one_a_broken_uv_lock_is_unread() {
        let deps = read_files(&[
            ("pyproject.toml", PYPROJECT_TEXT),
            ("uv.lock", "[[package\n"),
        ]);
        assert!(deps.dependencies.is_empty());
        let fastapi = deps
            .unread
            .iter()
            .find(|u| u.location.ends_with("/fastapi"))
            .unwrap();
        assert!(fastapi.reason.contains("uv.lock"));
    }

    #[test]
    fn sixty_six_moving_fastapi() {
        let deps = read_files(&[("pyproject.toml", PYPROJECT_TEXT)]);
        let fastapi = &find(&deps, "pkg:pypi/fastapi").declarations[0];
        assert_eq!(
            crate::moves::describe_move(
                &find(&deps, "pkg:pypi/fastapi").identity,
                fastapi,
                "0.116.0",
                &[],
                Some(false)
            )
            .as_deref(),
            Some("uv lock --upgrade-package fastapi")
        );
    }
}
