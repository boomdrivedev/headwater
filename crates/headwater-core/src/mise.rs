//! The mise dependency description: each tool of `[tools]` in every tracked
//! `mise.toml`, and each line of every tracked `.tool-versions`, one
//! declaration for each version a tool names, labelled by the tool as
//! written and carrying it as the tool mise knows. A core tool is its
//! upstream's `pkg:github` identity, by headwater's own table; a `github:`
//! or `ubi:` tool its repository's; a `cargo:`, `npm:`, `pipx:` or `go:`
//! tool its registry's Package URL. A short name of mise's registry is
//! unread: its backend is the registry's, and a description's answer never
//! depends on the host.

use crate::declaration::{Declaration, Dependency, Deps, Input, Pin, Unread, Unreadable};
use crate::files::{self, Files};
use crate::identity::Identity;
use crate::python;
use crate::version::{Rules, TagScheme};

/// The profile's name in a binding and a report.
pub const PROFILE: &str = "mise";

const MISE_TOML: &str = "mise.toml";
const TOOL_VERSIONS: &str = ".tool-versions";

/// mise's core tools: each one's upstream repository on GitHub, and the
/// prefix its tags give a version. `java` names no one upstream, and is in
/// [`CORE_WITH_NO_UPSTREAM`] instead.
const CORE: [(&str, &str, &str, &str); 11] = [
    ("node", "nodejs", "node", "v"),
    ("python", "python", "cpython", "v"),
    ("go", "golang", "go", "go"),
    ("ruby", "ruby", "ruby", "v"),
    ("rust", "rust-lang", "rust", ""),
    ("bun", "oven-sh", "bun", "bun-v"),
    ("deno", "denoland", "deno", "v"),
    ("zig", "ziglang", "zig", ""),
    ("erlang", "erlang", "otp", "OTP-"),
    ("elixir", "elixir-lang", "elixir", "v"),
    ("swift", "swiftlang", "swift", "swift-"),
];

/// One version a tool is given, and where.
struct Named {
    tool: String,
    version: String,
    location: String,
}

/// What the profile reads of every tracked `mise.toml` and
/// `.tool-versions`; none where the checkout tracks neither, so that a
/// repository that binds no description binds this one only where it
/// recognises a file.
pub fn read(files: &Files) -> Option<Deps> {
    let paths: Vec<&str> = files
        .paths()
        .filter(|path| matches!(files::file_name(path), MISE_TOML | TOOL_VERSIONS))
        .collect();
    if paths.is_empty() {
        return None;
    }
    let mut deps = Deps::default();
    for path in paths {
        let Some(text) = files.text(path) else {
            continue;
        };
        let named = if files::file_name(path) == MISE_TOML {
            match mise_toml(path, &text) {
                Ok(named) => named,
                Err(reason) => {
                    deps.unread.push(unread(path, reason));
                    continue;
                }
            }
        } else {
            tool_versions(path, &text)
        };
        for one in named {
            match declaration(&one) {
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

/// The tools of `[tools]`: a version, a list of them, or a table with a
/// `version`.
fn mise_toml(path: &str, text: &str) -> Result<Vec<Named>, String> {
    let value: toml::Table =
        toml::from_str(text).map_err(|e| format!("{path} does not parse: {}", e.message()))?;
    let mut named = Vec::new();
    for (tool, given) in value
        .get("tools")
        .and_then(toml::Value::as_table)
        .into_iter()
        .flatten()
    {
        let location = format!("{path}#/tools/{tool}");
        let versions: Vec<&toml::Value> = match given {
            toml::Value::Array(list) => list.iter().collect(),
            one => vec![one],
        };
        for version in versions {
            let version = match version {
                toml::Value::String(version) => version.clone(),
                toml::Value::Table(table) => table
                    .get("version")
                    .and_then(toml::Value::as_str)
                    .unwrap_or_default()
                    .to_string(),
                other => other.to_string(),
            };
            named.push(Named {
                tool: tool.clone(),
                version,
                location: location.clone(),
            });
        }
    }
    Ok(named)
}

/// Each line of a `.tool-versions`: a tool, then its versions.
fn tool_versions(path: &str, text: &str) -> Vec<Named> {
    let mut named = Vec::new();
    for (n, line) in text.lines().enumerate() {
        let line = line.split('#').next().unwrap_or_default();
        let mut words = line.split_whitespace();
        let Some(tool) = words.next() else {
            continue;
        };
        for version in words {
            named.push(Named {
                tool: tool.to_string(),
                version: version.to_string(),
                location: format!("{path}:{}", n + 1),
            });
        }
    }
    named
}

/// mise's core tools that name no one upstream repository.
const CORE_WITH_NO_UPSTREAM: [&str; 1] = ["java"];

/// The identity of a tool as written, and its tag scheme where headwater's
/// table of core tools gives one. A core tool is written bare or on its
/// `core:` backend.
fn identity(tool: &str) -> Result<(Identity, Option<TagScheme>), Unreadable> {
    let core = tool.strip_prefix("core:").unwrap_or(tool);
    if let Some((_, owner, repo, prefix)) = CORE.iter().find(|(name, ..)| *name == core) {
        let scheme = TagScheme {
            prefix: prefix.to_string(),
            calendar: false,
        };
        return Ok((Identity::github(owner, repo), Some(scheme)));
    }
    if CORE_WITH_NO_UPSTREAM.contains(&core) {
        return Err(Unreadable::fetching(
            Input::new("core", &format!("core:{core}")),
            format!(
                "{tool} is a core tool of mise that names no one upstream repository, and so has no identity (design D3)"
            ),
        ));
    }
    if core != tool {
        return Err(Unreadable::fetching(
            Input::by_scheme(tool),
            format!("{tool} names no core tool of mise"),
        ));
    }
    let Some((backend, name)) = tool.split_once(':') else {
        return Err(format!(
            "{tool} is a short name of mise's registry, which gives its backend; a backend written in mise.toml, as github:, ubi:, cargo:, npm:, pipx: or go:, lets headwater read it"
        )
        .into());
    };
    // A tool's options, `ubi:owner/repo[exe=x]`, are not its name.
    let name = name.split('[').next().unwrap_or(name);
    let fetching = |reason: String| {
        Err(Unreadable::fetching(
            Input::new(backend, &format!("{backend}:{name}")),
            reason,
        ))
    };
    let parsed = match backend {
        "github" | "ubi" => name
            .split_once('/')
            .filter(|(owner, repo)| !owner.is_empty() && !repo.is_empty() && !repo.contains('/'))
            .map(|(owner, repo)| Identity::github(owner, repo)),
        "cargo" if !crate_name(name) => {
            return fetching(format!(
                "{tool} names {name}, no crate of a registry, as mise's cargo backend builds one from a git repository"
            ))
        }
        "cargo" => Identity::parse(&format!("pkg:cargo/{name}")),
        "npm" => match name.strip_prefix('@') {
            Some(scoped) => Identity::parse(&format!("pkg:npm/%40{scoped}")),
            None => Identity::parse(&format!("pkg:npm/{name}")),
        },
        "pipx" if !pypi_name(name) => {
            return fetching(format!(
                "{tool} names {name}, no package of PyPI, as mise's pipx backend installs one from a repository"
            ))
        }
        "pipx" => Identity::parse(&format!("pkg:pypi/{}", python::normalise(name))),
        "go" => Identity::parse(&format!("pkg:golang/{name}")),
        _ => {
            return fetching(format!(
                "{tool} is on mise's {backend} backend, which is not stated in a form headwater reads"
            ))
        }
    };
    parsed
        .map(|identity| (identity, None))
        .ok_or_else(|| format!("{tool} names no package of its {backend} backend").into())
}

/// Whether `name` is a crate's name: letters, digits, `-` and `_`.
fn crate_name(name: &str) -> bool {
    !name.is_empty()
        && name
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || matches!(c, '-' | '_'))
}

/// Whether `name` is a package's name on PyPI, as PEP 508 spells one:
/// letters and digits, with `.`, `_` and `-` between them.
fn pypi_name(name: &str) -> bool {
    let ends = |c: Option<char>| c.is_some_and(|c| c.is_ascii_alphanumeric());
    ends(name.chars().next())
        && ends(name.chars().last())
        && name
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || matches!(c, '.' | '_' | '-'))
}

fn declaration(named: &Named) -> Result<(Identity, Declaration), Unreadable> {
    let (identity, tag_scheme) = identity(&named.tool)?;
    let rules = Rules::of(&identity, &tag_scheme.clone().unwrap_or_default());
    let version = named.version.trim();
    let bare = version.strip_prefix('v').unwrap_or(version);
    let release = bare.split(['-', '+']).next().unwrap_or_default();
    // Each dotted part's leading digits are a release number, and a part
    // with more after them, a prerelease joined as PEP 440 writes `0rc1`,
    // the last.
    let mut numbers = 0;
    for part in release.split('.') {
        let digits = part.chars().take_while(char::is_ascii_digit).count();
        if digits == 0 {
            break;
        }
        numbers += 1;
        if digits < part.len() {
            break;
        }
    }
    // A prefix is release numbers alone.
    let whole = release
        .split('.')
        .take_while(|n| !n.is_empty() && n.chars().all(|c| c.is_ascii_digit()))
        .count();
    let spells = bare.starts_with(|c: char| c.is_ascii_digit());
    let (pin, range) = if spells && numbers >= 3 {
        (Pin::Known(rules.normal(bare)), None)
    } else if spells && whole == bare.split('.').count() {
        (
            Pin::Unknown(format!("{version} is a prefix, not one version")),
            Some(bare.to_string()),
        )
    } else {
        (
            Pin::Unknown(format!("{} names {version}, not one version", named.tool)),
            None,
        )
    };
    Ok((
        identity,
        Declaration {
            description: PROFILE.to_string(),
            location: named.location.clone(),
            says: version.to_string(),
            pin,
            label: Some(named.tool.clone()),
            tag_scheme,
            range,
            claims: vec![],
            upstream: None,
            registry: None,
            tool: Some(named.tool.clone()),
            revision: None,
        },
    ))
}

/// The move mise spells: `mise use <tool>@<version>`, the tool as the
/// declaration writes it.
pub fn describe_move(declaration: &Declaration, version: &str) -> Option<String> {
    let tool = declaration.tool.as_deref()?;
    Some(format!("mise use {tool}@{version}"))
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

    #[test]
    fn four_a_list_of_versions() {
        let deps = read_files(&[("mise.toml", "[tools]\npython = [\"3.12.7\", \"3.11.10\"]\n")]);
        let python = find(&deps, "pkg:github/python/cpython");
        assert_eq!(python.declarations.len(), 2);
        assert_eq!(python.pin(), Pin::Known("3.11.10".into()));
        assert_eq!(python.declarations[0].location, "mise.toml#/tools/python");
    }

    #[test]
    fn c2_a_table_with_a_version() {
        let deps = read_files(&[("mise.toml", "[tools]\nnode = { version = \"22.11.0\" }\n")]);
        let node = find(&deps, "pkg:github/nodejs/node");
        assert_eq!(node.declarations.len(), 1);
        assert_eq!(node.pin(), Pin::Known("22.11.0".into()));
    }

    #[test]
    fn c2_a_core_tool_and_a_github_backend() {
        let deps = read_files(&[(
            "mise.toml",
            "[tools]\nnode = \"22.11.0\"\n\"github:jdx/mise\" = \"2026.10.10\"\n",
        )]);
        let node = &find(&deps, "pkg:github/nodejs/node").declarations[0];
        assert_eq!(node.tool.as_deref(), Some("node"));
        assert_eq!(node.label.as_deref(), Some("node"));
        let mise = &find(&deps, "pkg:github/jdx/mise").declarations[0];
        assert_eq!(mise.tool.as_deref(), Some("github:jdx/mise"));
        assert_eq!(mise.label.as_deref(), Some("github:jdx/mise"));
        assert_eq!(mise.pin, Pin::Known("2026.10.10".into()));
    }

    #[test]
    fn c2_the_registry_backends() {
        let deps = read_files(&[(
            "mise.toml",
            "[tools]\n\"cargo:cargo-deny\" = \"0.16.2\"\n\"npm:@biomejs/biome\" = \"1.9.4\"\n\"pipx:Black\" = \"24.10.0\"\n\"go:golang.org/x/tools/gopls\" = \"0.16.2\"\n\"ubi:acme/tool[exe=t]\" = \"1.0.0\"\n",
        )]);
        for identity in [
            "pkg:cargo/cargo-deny",
            "pkg:npm/%40biomejs/biome",
            "pkg:pypi/black",
            "pkg:golang/golang.org/x/tools/gopls",
            "pkg:github/acme/tool",
        ] {
            find(&deps, identity);
        }
    }

    #[test]
    fn one_a_short_name_from_mises_registry() {
        let deps = read_files(&[(
            "mise.toml",
            "[tools]\njq = \"1.7.1\"\n\"aqua:cli/cli\" = \"2.62.0\"\n",
        )]);
        assert!(deps.dependencies.is_empty());
        let jq = deps
            .unread
            .iter()
            .find(|u| u.location.ends_with("/jq"))
            .unwrap();
        assert!(jq.reason.contains("mise's registry") && jq.reason.contains("github:"));
        let aqua = deps
            .unread
            .iter()
            .find(|u| u.location.contains("aqua"))
            .unwrap();
        assert!(aqua.reason.contains("aqua backend"));
    }

    /// A core tool written on its `core:` backend is the core tool.
    #[test]
    fn c2_a_core_tool_written_with_its_backend() {
        let deps = read_files(&[("mise.toml", "[tools]\n\"core:node\" = \"22.11.0\"\n")]);
        let node = &find(&deps, "pkg:github/nodejs/node").declarations[0];
        assert_eq!(node.tool.as_deref(), Some("core:node"));
        assert_eq!(node.pin, Pin::Known("22.11.0".into()));
        assert_eq!(
            node.tag_scheme.as_ref().map(|s| s.prefix.as_str()),
            Some("v")
        );
    }

    /// `java`, a core tool that names no one upstream, is unread saying so,
    /// not as a short name of mise's registry.
    #[test]
    fn c2_java_names_no_one_upstream() {
        let deps = read_files(&[(
            "mise.toml",
            "[tools]\njava = \"21.0.2\"\n\"core:java\" = \"21.0.2\"\n\"core:jq\" = \"1.7.1\"\n",
        )]);
        assert!(deps.dependencies.is_empty(), "{deps:?}");
        let reason = |tool: &str| {
            deps.unread
                .iter()
                .find(|u| u.location.ends_with(&format!("/{tool}")))
                .unwrap()
                .reason
                .clone()
        };
        for java in ["java", "core:java"] {
            assert!(reason(java).contains("core tool of mise that names no one upstream"));
            assert!(!reason(java).contains("mise's registry"));
        }
        assert!(reason("core:jq").contains("no core tool of mise"));
    }

    /// A `cargo:` tool built from a git repository names no crate.
    #[test]
    fn c2_a_cargo_url_names_no_crate() {
        let deps = read_files(&[(
            "mise.toml",
            "[tools]\n\"cargo:https://github.com/x/y\" = \"tag:v1.0.0\"\n",
        )]);
        assert!(deps.dependencies.is_empty(), "{deps:?}");
        assert!(deps.unread[0].reason.contains("no crate of a registry"));
    }

    /// A `pipx:` tool from a repository names no package of PyPI, and is
    /// unread saying so.
    #[test]
    fn c2_a_pipx_tool_from_a_repository() {
        let deps = read_files(&[(
            "mise.toml",
            "[tools]\n\"pipx:psf/black\" = \"24.10.0\"\n\"pipx:git+https://github.com/psf/black.git\" = \"24.10.0\"\n\"pipx:ruff\" = \"0.6.9\"\n",
        )]);
        let read: Vec<String> = deps
            .dependencies
            .iter()
            .map(|d| d.identity.to_string())
            .collect();
        assert_eq!(read, vec!["pkg:pypi/ruff"]);
        assert_eq!(deps.unread.len(), 2, "{deps:?}");
        for name in ["psf/black", "git+https://github.com/psf/black.git"] {
            let said = format!("pipx:{name} names {name}, no package of PyPI");
            assert!(
                deps.unread.iter().any(|u| u.reason.starts_with(&said)),
                "{said}: {deps:?}"
            );
        }
    }

    /// A pin is spelled by its identity's rules, PEP 440's for a `pipx:`
    /// tool.
    #[test]
    fn c1_a_pipx_pin_in_pep_440s_spelling() {
        let deps = read_files(&[(
            "mise.toml",
            "[tools]\n\"pipx:black\" = \"24.1.0-rc1\"\n\"cargo:cargo-deny\" = \"v0.16.2\"\n",
        )]);
        assert_eq!(
            find(&deps, "pkg:pypi/black").pin(),
            Pin::Known("24.1.0rc1".into())
        );
        assert_eq!(
            find(&deps, "pkg:cargo/cargo-deny").pin(),
            Pin::Known("0.16.2".into())
        );
    }

    /// A prerelease joined to the last release number, as PEP 440 writes
    /// one, ends the release numbers, so the version gives three and is one
    /// version.
    #[test]
    fn c1_a_prerelease_joined_to_its_last_release_number() {
        let deps = read_files(&[(
            "mise.toml",
            "[tools]\n\"pipx:black\" = \"24.1.0rc1\"\npython = \"3.13.0rc2\"\nnode = \"22.1\"\n",
        )]);
        assert!(deps.unread.is_empty(), "{deps:?}");
        let black = find(&deps, "pkg:pypi/black");
        assert_eq!(black.pin(), Pin::Known("24.1.0rc1".into()));
        assert_eq!(black.declarations[0].range, None);
        let python = find(&deps, "pkg:github/python/cpython");
        assert_eq!(python.pin(), Pin::Known("3.13.0rc2".into()));
        assert_eq!(python.declarations[0].range, None);
        let node = find(&deps, "pkg:github/nodejs/node");
        assert_eq!(node.declarations[0].range.as_deref(), Some("22.1"));
    }

    /// A `ref:`, `path:` or `prefix:` version is no one version, and its
    /// pin is unknown, naming it.
    #[test]
    fn three_a_ref_a_path_and_a_prefix_name_no_version() {
        let deps = read_files(&[(
            "mise.toml",
            "[tools]\n\"github:a/ref\" = \"ref:abc123\"\n\"github:a/path\" = \"path:/opt/tool\"\n\"github:a/prefix\" = \"prefix:1.2\"\n",
        )]);
        for (identity, says) in [
            ("pkg:github/a/ref", "ref:abc123"),
            ("pkg:github/a/path", "path:/opt/tool"),
            ("pkg:github/a/prefix", "prefix:1.2"),
        ] {
            let declaration = &find(&deps, identity).declarations[0];
            assert!(
                matches!(&declaration.pin, Pin::Unknown(why) if why.contains(says)),
                "{declaration:?}"
            );
            assert_eq!(declaration.range, None);
        }
    }

    #[test]
    fn fifty_six_a_prefix_and_latest() {
        let deps = read_files(&[(
            "mise.toml",
            "[tools]\nnode = \"22\"\n\"github:cli/cli\" = \"latest\"\n",
        )]);
        let node = &find(&deps, "pkg:github/nodejs/node").declarations[0];
        assert!(matches!(&node.pin, Pin::Unknown(_)));
        assert_eq!(node.range.as_deref(), Some("22"));
        let cli = &find(&deps, "pkg:github/cli/cli").declarations[0];
        assert!(matches!(&cli.pin, Pin::Unknown(why) if why.contains("latest")));
        assert_eq!(cli.range, None);
    }

    #[test]
    fn c2_tool_versions_lines() {
        let deps = read_files(&[(
            ".tool-versions",
            "# tools\nnodejs 22.11.0\nnode 22.11.0 20.18.0\n",
        )]);
        let node = find(&deps, "pkg:github/nodejs/node");
        assert_eq!(node.declarations.len(), 2);
        assert_eq!(node.declarations[1].location, ".tool-versions:3");
        assert_eq!(deps.unread[0].location, ".tool-versions:2");
    }

    #[test]
    fn repository_scope_a_mise_backend_gives_the_tool_as_written() {
        let deps = read_files(&[(
            "mise.toml",
            "[tools]\n\"aqua:BurntSushi/ripgrep\" = \"14.1.1\"\n\"cargo:https://github.com/acme/tool\" = \"1.0.0\"\njava = \"21.0.2\"\nshellcheck = \"0.10.0\"\n",
        )]);
        let inputs: Vec<_> = deps
            .unread
            .iter()
            .map(|u| (u.location.as_str(), u.input.clone()))
            .collect();
        assert_eq!(
            inputs,
            vec![
                (
                    "mise.toml#/tools/aqua:BurntSushi/ripgrep",
                    Some(Input::new("aqua", "aqua:BurntSushi/ripgrep"))
                ),
                (
                    "mise.toml#/tools/cargo:https://github.com/acme/tool",
                    Some(Input::new("cargo", "cargo:https://github.com/acme/tool"))
                ),
                (
                    "mise.toml#/tools/java",
                    Some(Input::new("core", "core:java"))
                ),
                ("mise.toml#/tools/shellcheck", None),
            ]
        );
    }

    #[test]
    fn one_a_broken_mise_toml_is_unread() {
        let deps = read_files(&[("mise.toml", "[tools\nnode = 22")]);
        assert!(deps.dependencies.is_empty());
        assert_eq!(deps.unread.len(), 1);
        assert_eq!(deps.unread[0].location, "mise.toml");
    }

    #[test]
    fn sixty_six_moving_node() {
        let deps = read_files(&[("mise.toml", "[tools]\nnode = \"22.11.0\"\n")]);
        let node = find(&deps, "pkg:github/nodejs/node");
        assert_eq!(
            crate::moves::describe_move(
                &node.identity,
                &node.declarations[0],
                "22.12.0",
                &[],
                None
            )
            .as_deref(),
            Some("mise use node@22.12.0")
        );
    }
}
