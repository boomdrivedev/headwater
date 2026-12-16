//! The GitHub Actions dependency description: each `uses:` of every tracked
//! workflow under `.github/workflows`, read line by line, since a
//! declaration's location is its line. `<owner>/<repo>` and
//! `<owner>/<repo>/<path>` are `pkg:github/<owner>/<repo>`, pinned at the
//! version the ref spells as a tag; a local action is none, and a
//! `docker://` image is read as a container image's `FROM` is.

use crate::container;
use crate::declaration::{Declaration, Dependency, Deps, Pin, Unread};
use crate::files::{self, Files};
use crate::identity::Identity;
use crate::reading::Types;
use crate::version::TagScheme;

/// The profile's name in a binding and a report.
pub const PROFILE: &str = "github-actions";

/// The Package URL types of the identities it can declare: an action's
/// repository on GitHub, and a `docker://` step's image.
pub const TYPES: Types = Types::Of(&["github", "docker"]);

const WORKFLOWS: &str = ".github/workflows";

/// What the profile reads of every tracked workflow; none where the
/// checkout tracks none, so that a repository that binds no description
/// binds this one only where it recognises a file.
pub fn read(files: &Files) -> Option<Deps> {
    let workflows: Vec<&str> = files
        .paths()
        .filter(|path| {
            files::parent(path) == WORKFLOWS && (path.ends_with(".yml") || path.ends_with(".yaml"))
        })
        .collect();
    if workflows.is_empty() {
        return None;
    }
    let mut deps = Deps::default();
    for path in workflows {
        let Some(text) = files.text(path) else {
            continue;
        };
        for (n, line) in text.lines().enumerate() {
            let Some(uses) = uses(line) else {
                continue;
            };
            let location = format!("{path}:{}", n + 1);
            match declaration(uses, &location) {
                Ok(Some((identity, declaration))) => deps.dependencies.push(Dependency {
                    identity,
                    declarations: vec![declaration],
                }),
                Ok(None) => {}
                Err(reason) => deps.unread.push(Unread {
                    description: PROFILE.to_string(),
                    location,
                    reason,
                }),
            }
        }
    }
    Some(Deps::merge([deps]))
}

/// The value of a `uses:` key on the line, unquoted, a comment cut off.
fn uses(line: &str) -> Option<&str> {
    let key = line.trim_start();
    let key = key.strip_prefix("- ").map_or(key, str::trim_start);
    let value = key.strip_prefix("uses:")?;
    let value = match value.find(" #") {
        Some(at) => &value[..at],
        None => value,
    };
    let value = value.trim().trim_matches(['"', '\'']);
    (!value.is_empty()).then_some(value)
}

fn declaration(uses: &str, location: &str) -> Result<Option<(Identity, Declaration)>, String> {
    if uses.starts_with("./") || uses.starts_with("../") {
        return Ok(None);
    }
    let base = |label: &str, pin: Pin| Declaration {
        description: PROFILE.to_string(),
        location: location.to_string(),
        says: uses.to_string(),
        pin,
        label: Some(label.to_string()),
        tag_scheme: None,
        range: None,
        claims: vec![],
        upstream: None,
        registry: None,
        tool: None,
        revision: None,
    };
    if let Some(image) = uses.strip_prefix("docker://") {
        let (identity, pin) = container::image(image)?;
        let label = container::label(image);
        return Ok(Some((identity, base(label, pin))));
    }
    let Some((action, reference)) = uses.split_once('@') else {
        return Err(format!("{uses} names no ref"));
    };
    let mut parts = action.split('/');
    let (Some(owner), Some(repo)) = (
        parts.next().filter(|o| !o.is_empty()),
        parts.next().filter(|r| !r.is_empty()),
    ) else {
        return Err(format!("{uses} names no owner and repository"));
    };
    let (pin, tag_scheme) = pin_of(reference);
    let declaration = Declaration {
        tag_scheme,
        ..base(action, pin)
    };
    Ok(Some((Identity::github(owner, repo), declaration)))
}

/// The version a ref spells as a tag, with the text before its first digit
/// as the tag scheme; unknown for a moving major tag, a commit or a branch.
fn pin_of(reference: &str) -> (Pin, Option<TagScheme>) {
    if reference.len() == 40 && reference.chars().all(|c| c.is_ascii_hexdigit()) {
        return (
            Pin::Unknown(format!("the ref names the commit {reference}, not a tag")),
            None,
        );
    }
    match TagScheme::of_ref(reference) {
        Some((scheme, version)) => {
            let numbers = version
                .split(['-', '+'])
                .next()
                .unwrap_or_default()
                .split('.')
                .count();
            if numbers < 3 {
                (
                    Pin::Unknown(format!(
                        "the ref names the moving tag {reference}, which moves with each release"
                    )),
                    Some(scheme),
                )
            } else {
                (Pin::Known(version), Some(scheme))
            }
        }
        None => (
            Pin::Unknown(format!("the ref {reference} spells no version")),
            None,
        ),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const CI: &str = "name: ci
on: push
jobs:
  build:
    runs-on: ubuntu-latest
    steps:
      # the checkout
      - name: checkout
        uses: actions/checkout@v4.2.2 # pinned
      - uses: \"actions/setup-node@v4\"
      - uses: actions/cache@6849a6489940f00c2f30c0fb92c6274307ccb58a
      - uses: ./.github/actions/setup
      - uses: github/codeql-action/init@v3.27.0
      - uses: docker://alpine:3.20.3
  reuse:
    uses: acme/workflows/.github/workflows/build.yml@v1.4.0
";

    fn deps() -> Deps {
        read(&Files::inline([
            (".github/workflows/ci.yml", CI),
            (
                ".github/actions/setup/action.yml",
                "runs:\n  using: node20\n",
            ),
        ]))
        .unwrap()
    }

    fn find<'a>(deps: &'a Deps, identity: &str) -> &'a Dependency {
        deps.dependencies
            .iter()
            .find(|d| d.identity.to_string() == identity)
            .unwrap_or_else(|| panic!("{identity} is not read: {deps:?}"))
    }

    #[test]
    fn c2_a_step_and_a_reusable_workflow() {
        let deps = deps();
        let checkout = &find(&deps, "pkg:github/actions/checkout").declarations[0];
        assert_eq!(checkout.location, ".github/workflows/ci.yml:9");
        assert_eq!(checkout.label.as_deref(), Some("actions/checkout"));
        let workflows = &find(&deps, "pkg:github/acme/workflows").declarations[0];
        assert_eq!(workflows.location, ".github/workflows/ci.yml:16");
        assert!(deps
            .dependencies
            .iter()
            .flat_map(|d| d.declarations.iter())
            .all(|d| d.location != ".github/workflows/ci.yml:12"));
        assert_eq!(deps.dependencies.len(), 6);
        assert!(deps.unread.is_empty());
    }

    #[test]
    fn c2_an_action_in_a_subdirectory() {
        let deps = deps();
        let codeql = find(&deps, "pkg:github/github/codeql-action");
        assert_eq!(codeql.pin(), Pin::Known("3.27.0".into()));
    }

    /// A `uses:` that names no owner and repository is unread
    /// with the reason, beside every other.
    #[test]
    fn one_a_value_with_no_owner_and_repository() {
        let deps = read(&Files::inline([(
            ".github/workflows/lint.yaml",
            "jobs:\n  lint:\n    steps:\n      - uses: checkout@v4.2.2\n      - uses: actions/checkout@v4.2.2\n",
        )]))
        .unwrap();
        assert_eq!(deps.dependencies.len(), 1);
        assert_eq!(deps.unread.len(), 1, "{deps:?}");
        assert_eq!(deps.unread[0].location, ".github/workflows/lint.yaml:4");
        assert!(deps.unread[0]
            .reason
            .contains("names no owner and repository"));
    }

    #[test]
    fn three_a_full_version_a_major_tag_and_a_commit() {
        let deps = deps();
        let checkout = find(&deps, "pkg:github/actions/checkout");
        assert_eq!(checkout.pin(), Pin::Known("4.2.2".into()));
        assert_eq!(
            checkout.declarations[0].tag_scheme,
            Some(crate::version::TagScheme {
                prefix: "v".into(),
                calendar: false
            })
        );
        assert!(matches!(
            find(&deps, "pkg:github/actions/setup-node").pin(),
            Pin::Unknown(why) if why.contains("moving tag v4")
        ));
        assert!(matches!(
            find(&deps, "pkg:github/actions/cache").pin(),
            Pin::Unknown(why) if why.contains("commit")
        ));
    }

    #[test]
    fn c2_a_docker_image_is_read_as_a_from() {
        let deps = deps();
        let alpine = find(&deps, "pkg:docker/library/alpine");
        assert_eq!(alpine.pin(), Pin::Known("3.20.3".into()));
    }

    #[test]
    fn sixty_six_an_action_has_no_move() {
        let deps = deps();
        let checkout = find(&deps, "pkg:github/actions/checkout");
        assert_eq!(
            crate::moves::describe_move(
                &checkout.identity,
                &checkout.declarations[0],
                "4.3.0",
                &[],
                None
            ),
            None
        );
    }
}
