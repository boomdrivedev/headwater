//! The mise dependency description (C.2): each tool of `[tools]` in every
//! tracked `mise.toml`, and each line of every tracked `.tool-versions`,
//! one declaration for each version a tool names, labelled by the tool as
//! written and carrying it as the tool mise knows (design D3). A core tool
//! is its upstream's `pkg:github` identity, by headwater's own table; a
//! `github:` or `ubi:` tool its repository's; a `cargo:`, `npm:`, `pipx:`
//! or `go:` tool its registry's Package URL. A short name of mise's
//! registry is unread: its backend is the registry's, and a description's
//! answer never depends on the host (42).

use crate::declaration::{Declaration, Dependency, Deps, Pin, Unread};
use crate::files::{self, Files};
use crate::identity::Identity;
use crate::python;
use crate::version::{Rules, TagScheme};

/// The profile's name in a binding and a report.
pub const PROFILE: &str = "mise";

const MISE_TOML: &str = "mise.toml";
const TOOL_VERSIONS: &str = ".tool-versions";

/// mise's core tools: each one's upstream repository on GitHub, and the
/// prefix its tags give a version (design D3). `java` names no one
/// upstream, and is not here.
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
/// `.tool-versions`; none where the checkout tracks neither (51).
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
                Err(reason) => deps.unread.push(unread(&one.location, reason)),
            }
        }
    }
    Some(Deps::merge([deps]))
}

fn unread(location: &str, reason: String) -> Unread {
    Unread {
        description: PROFILE.to_string(),
        location: location.to_string(),
        reason,
    }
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

/// The identity of a tool as written, and its tag scheme where headwater's
/// table of core tools gives one.
fn identity(tool: &str) -> Result<(Identity, Option<TagScheme>), String> {
    if let Some((_, owner, repo, prefix)) = CORE.iter().find(|(name, ..)| *name == tool) {
        let scheme = TagScheme {
            prefix: prefix.to_string(),
            calendar: false,
        };
        return Ok((Identity::github(owner, repo), Some(scheme)));
    }
    let Some((backend, name)) = tool.split_once(':') else {
        return Err(format!(
            "{tool} is a short name of mise's registry, which gives its backend; a backend written in mise.toml, as github:, ubi:, cargo:, npm:, pipx: or go:, lets headwater read it"
        ));
    };
    // A tool's options, `ubi:owner/repo[exe=x]`, are not its name.
    let name = name.split('[').next().unwrap_or(name);
    let parsed = match backend {
        "github" | "ubi" => name
            .split_once('/')
            .filter(|(owner, repo)| !owner.is_empty() && !repo.is_empty() && !repo.contains('/'))
            .map(|(owner, repo)| Identity::github(owner, repo)),
        "cargo" => Identity::parse(&format!("pkg:cargo/{name}")),
        "npm" => match name.strip_prefix('@') {
            Some(scoped) => Identity::parse(&format!("pkg:npm/%40{scoped}")),
            None => Identity::parse(&format!("pkg:npm/{name}")),
        },
        "pipx" => Identity::parse(&format!("pkg:pypi/{}", python::normalise(name))),
        "go" => Identity::parse(&format!("pkg:golang/{name}")),
        _ => {
            return Err(format!(
            "{tool} is on mise's {backend} backend, which is not stated in a form headwater reads"
        ))
        }
    };
    parsed
        .map(|identity| (identity, None))
        .ok_or_else(|| format!("{tool} names no package of its {backend} backend"))
}

fn declaration(named: &Named) -> Result<(Identity, Declaration), String> {
    let (identity, tag_scheme) = identity(&named.tool)?;
    let version = named.version.trim();
    let bare = version.strip_prefix('v').unwrap_or(version);
    let numbers = bare
        .split(['-', '+'])
        .next()
        .unwrap_or_default()
        .split('.')
        .take_while(|n| !n.is_empty() && n.chars().all(|c| c.is_ascii_digit()))
        .count();
    let spells = bare.starts_with(|c: char| c.is_ascii_digit());
    let (pin, range) = if spells && numbers >= 3 {
        (Pin::Known(Rules::Semver.normal(bare)), None)
    } else if spells && numbers == bare.split('.').count() {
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
        },
    ))
}

/// The move mise spells (66, C.2): `mise use <tool>@<version>`, the tool
/// as the declaration writes it.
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
        let mise = &find(&deps, "pkg:github/jdx/mise").declarations[0];
        assert_eq!(mise.tool.as_deref(), Some("github:jdx/mise"));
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
            crate::moves::describe_move(&node.identity, &node.declarations[0], "22.12.0", None)
                .as_deref(),
            Some("mise use node@22.12.0")
        );
    }
}
