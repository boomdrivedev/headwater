//! The Go dependency description: each requirement of every tracked
//! `go.mod`, in a `require` block or on a `require` line, never one marked
//! `// indirect`, labelled by its module path. Its identity is
//! `pkg:golang/<module>`, its pin the version it names without its `v`, as
//! Semantic Versioning spells a version, and it gives no range.

use crate::declaration::{Declaration, Dependency, Deps, Pin, Unread};
use crate::files::Files;
use crate::identity::Identity;
use crate::reading::Types;
use crate::version::Rules;

/// The profile's name in a binding and a report.
pub const PROFILE: &str = "go";

/// The Package URL types of the identities it can declare: a Go module.
pub const TYPES: Types = Types::Of(&["golang"]);

const MANIFEST: &str = "go.mod";

/// A requirement as `go.mod` writes it, and its line.
struct Required<'a> {
    line: usize,
    module: &'a str,
    version: &'a str,
    says: &'a str,
}

/// What the profile reads of every tracked `go.mod`; none where the
/// checkout tracks none, so that a repository that binds no description
/// binds this one only where it recognises a file.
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
                            revision: None,
                        }],
                    });
                }
            }
        }
    }
    Some(Deps::merge([deps]))
}

/// The directives of Go's `go.mod` grammar.
const DIRECTIVES: [&str; 10] = [
    "module",
    "go",
    "toolchain",
    "godebug",
    "require",
    "replace",
    "exclude",
    "retract",
    "tool",
    "ignore",
];

/// The direct requirements of a `go.mod`, or why it does not parse: a line
/// outside a block that is no directive of Go's, a directive with nothing
/// after it, a block never closed, or a requirement that is no module and
/// version.
fn requirements(text: &str) -> Result<Vec<Required<'_>>, String> {
    let mut required = Vec::new();
    // The directive of the block open, and the line it opens at.
    let mut block: Option<(&str, usize)> = None;
    for (n, line) in text.lines().enumerate() {
        let number = n + 1;
        let (code, comment) = match line.split_once("//") {
            Some((code, comment)) => (code.trim(), comment.trim()),
            None => (line.trim(), ""),
        };
        if code.is_empty() {
            continue;
        }
        let entry = match block {
            Some((directive, _)) => {
                if code == ")" {
                    block = None;
                    continue;
                }
                if directive != "require" {
                    continue;
                }
                code
            }
            None => {
                let directive = code
                    .split(|c: char| c.is_whitespace() || c == '(')
                    .next()
                    .unwrap_or_default();
                if !DIRECTIVES.contains(&directive) {
                    return Err(format!("line {number} is no directive of Go's: {code}"));
                }
                let rest = code[directive.len()..].trim();
                match rest {
                    "" => return Err(format!("line {number} names {directive} and nothing more")),
                    "(" => {
                        block = Some((directive, number));
                        continue;
                    }
                    "()" => continue,
                    _ if directive != "require" => continue,
                    _ => rest,
                }
            }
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
    match block {
        Some((directive, at)) => Err(format!(
            "the {directive} block of line {at} is never closed"
        )),
        None => Ok(required),
    }
}

/// The move Go spells: `go get <module>@v<version>`.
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
        assert!(deps.unread.is_empty(), "{deps:?}");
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

    /// Text that is no directive of Go's, or a block of any directive never
    /// closed, makes the `go.mod` one unread declaration, while every
    /// directive of Go's grammar reads.
    #[test]
    fn one_a_go_mod_of_no_directive_is_unread() {
        let cases = [
            (
                "module m\n\nrequires github.com/a/b v1.0.0\n",
                "line 3 is no directive of Go's",
            ),
            (
                "module m\n\nreplace (\n\tgithub.com/a/b => ../b\n",
                "the replace block of line 3 is never closed",
            ),
            (
                "module m\n\nexclude (\n\tgithub.com/a/b v1.0.0\n",
                "the exclude block of line 3 is never closed",
            ),
            (
                "module m\n\nrequire\n",
                "line 3 names require and nothing more",
            ),
        ];
        for (text, reason) in cases {
            let deps = read(&Files::inline([("go.mod", text)])).unwrap();
            assert!(deps.dependencies.is_empty(), "{text}");
            assert_eq!(deps.unread.len(), 1, "{text}");
            assert_eq!(deps.unread[0].location, "go.mod");
            assert!(deps.unread[0].reason.contains(reason), "{text}: {deps:?}");
        }
        let whole = "module m\n\ngo 1.23\n\ntoolchain go1.23.4\n\ngodebug default=go1.21\n\n\
            require github.com/a/b v1.0.0\n\nreplace (\n\tgithub.com/a/b => ../b\n)\n\n\
            exclude github.com/a/b v0.9.0\n\nretract [v0.1.0, v0.2.0]\n\ntool example.com/gen\n\n\
            ignore ./node_modules\n";
        let deps = read(&Files::inline([("go.mod", whole)])).unwrap();
        assert!(deps.unread.is_empty(), "{deps:?}");
        assert_eq!(
            find(&deps, "pkg:golang/github.com/a/b").pin(),
            Pin::Known("1.0.0".into())
        );
    }

    #[test]
    fn sixty_six_moving_cobra() {
        let deps = deps();
        let cobra = find(&deps, "pkg:golang/github.com/spf13/cobra");
        assert_eq!(
            crate::moves::describe_move(
                &cobra.identity,
                &cobra.declarations[0],
                "1.9.0",
                &[],
                None
            )
            .as_deref(),
            Some("go get github.com/spf13/cobra@v1.9.0")
        );
    }
}
