//! The Go dependency description (C.2): each requirement of every tracked
//! `go.mod`, in a `require` block or on a `require` line, never one marked
//! `// indirect`, labelled by its module path. Its identity is
//! `pkg:golang/<module>`, its pin the version it names without its `v`
//! (C.1), and it gives no range.

use crate::declaration::{Declaration, Dependency, Deps, Pin, Unread};
use crate::files::Files;
use crate::identity::Identity;
use crate::version::Rules;

/// The profile's name in a binding and a report.
pub const PROFILE: &str = "go";

const MANIFEST: &str = "go.mod";

/// A requirement as `go.mod` writes it, and its line.
struct Required<'a> {
    line: usize,
    module: &'a str,
    version: &'a str,
    says: &'a str,
}

/// What the profile reads of every tracked `go.mod`; none where the
/// checkout tracks none (51).
pub fn read(files: &Files) -> Option<Deps> {
    let paths: Vec<&str> = files.named(MANIFEST).collect();
    if paths.is_empty() {
        return None;
    }
    let mut deps = Deps::default();
    for path in paths {
        let Some(text) = files.text(path) else {
            continue;
        };
        match requirements(&text) {
            Err(reason) => deps.unread.push(Unread {
                description: PROFILE.to_string(),
                location: path.to_string(),
                reason: format!("{path} does not parse: {reason}"),
            }),
            Ok(required) => {
                for one in required {
                    let Some(identity) = Identity::parse(&format!("pkg:golang/{}", one.module))
                    else {
                        deps.unread.push(Unread {
                            description: PROFILE.to_string(),
                            location: format!("{path}:{}", one.line),
                            reason: format!("{} is no module path", one.module),
                        });
                        continue;
                    };
                    deps.dependencies.push(Dependency {
                        identity,
                        declarations: vec![Declaration {
                            description: PROFILE.to_string(),
                            location: format!("{path}:{}", one.line),
                            says: one.says.to_string(),
                            pin: Pin::Known(Rules::Semver.normal(one.version)),
                            label: Some(one.module.to_string()),
                            tag_scheme: None,
                            range: None,
                            claims: vec![],
                            upstream: None,
                            registry: None,
                            tool: None,
                        }],
                    });
                }
            }
        }
    }
    Some(Deps::merge([deps]))
}

/// The direct requirements of a `go.mod`, or why it does not parse.
fn requirements(text: &str) -> Result<Vec<Required<'_>>, String> {
    let mut required = Vec::new();
    let mut in_block: Option<usize> = None;
    for (n, line) in text.lines().enumerate() {
        let number = n + 1;
        let (code, comment) = match line.split_once("//") {
            Some((code, comment)) => (code.trim(), comment.trim()),
            None => (line.trim(), ""),
        };
        if code.is_empty() {
            continue;
        }
        let entry = if in_block.is_some() {
            if code == ")" {
                in_block = None;
                continue;
            }
            code
        } else if let Some(rest) = code
            .strip_prefix("require")
            .filter(|rest| rest.starts_with([' ', '\t', '(']))
        {
            let rest = rest.trim();
            if rest == "(" {
                in_block = Some(number);
                continue;
            }
            rest
        } else {
            continue;
        };
        if comment == "indirect" || comment.starts_with("indirect;") {
            continue;
        }
        let words: Vec<&str> = entry.split_whitespace().collect();
        let [module, version] = words.as_slice() else {
            return Err(format!(
                "line {number} is no requirement of a module and a version: {entry}"
            ));
        };
        let module = module.trim_matches('"');
        if !version.starts_with('v') {
            return Err(format!("line {number} names {version}, no version of Go's"));
        }
        required.push(Required {
            line: number,
            module,
            version,
            says: entry,
        });
    }
    match in_block {
        Some(at) => Err(format!("the require block of line {at} is never closed")),
        None => Ok(required),
    }
}

/// The move Go spells (66, C.2): `go get <module>@v<version>`.
pub fn describe_move(identity: &Identity, version: &str) -> Option<String> {
    let module = match identity.namespace() {
        Some(namespace) => format!("{namespace}/{}", identity.name()),
        None => identity.name().to_string(),
    };
    Some(format!("go get {module}@v{version}"))
}

#[cfg(test)]
mod tests {
    use super::*;

    const GO_MOD: &str = "module example.com/app

go 1.23

require github.com/spf13/cobra v1.8.1

require (
\tgolang.org/x/text v0.14.0
\tgolang.org/x/sys v0.20.0 // indirect
\texample.com/tool v0.0.0-20240101120000-abcdef123456
)
";

    fn deps() -> Deps {
        read(&Files::inline([("go.mod", GO_MOD)])).unwrap()
    }

    fn find<'a>(deps: &'a Deps, identity: &str) -> &'a Dependency {
        deps.dependencies
            .iter()
            .find(|d| d.identity.to_string() == identity)
            .unwrap_or_else(|| panic!("{identity} is not read: {deps:?}"))
    }

    #[test]
    fn c2_an_indirect_requirement_is_none() {
        let deps = deps();
        let text = find(&deps, "pkg:golang/golang.org/x/text");
        assert_eq!(text.declarations[0].location, "go.mod:8");
        assert_eq!(text.pin(), Pin::Known("0.14.0".into()));
        assert!(deps.dependencies.iter().all(|d| d.identity.name() != "sys"));
    }

    #[test]
    fn c1_a_module_and_its_version() {
        let deps = deps();
        let cobra = find(&deps, "pkg:golang/github.com/spf13/cobra");
        assert_eq!(cobra.pin(), Pin::Known("1.8.1".into()));
        assert_eq!(
            cobra.declarations[0].label.as_deref(),
            Some("github.com/spf13/cobra")
        );
        assert_eq!(cobra.declarations[0].range, None);
    }

    #[test]
    fn three_a_pseudo_version() {
        let deps = deps();
        assert_eq!(
            find(&deps, "pkg:golang/example.com/tool").pin(),
            Pin::Known("0.0.0-20240101120000-abcdef123456".into())
        );
    }

    #[test]
    fn one_a_go_mod_that_does_not_parse_is_unread() {
        let deps = read(&Files::inline([(
            "tools/go.mod",
            "module m\n\nrequire (\n\tgithub.com/a/b v1.0.0\n",
        )]))
        .unwrap();
        assert!(deps.dependencies.is_empty());
        assert_eq!(deps.unread[0].location, "tools/go.mod");
    }

    #[test]
    fn sixty_six_moving_cobra() {
        let deps = deps();
        let cobra = find(&deps, "pkg:golang/github.com/spf13/cobra");
        assert_eq!(
            crate::moves::describe_move(&cobra.identity, &cobra.declarations[0], "1.9.0", None)
                .as_deref(),
            Some("go get github.com/spf13/cobra@v1.9.0")
        );
    }
}
