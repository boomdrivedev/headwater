//! What a dependency description reads of a repository state: every
//! dependency, each with every declaration of it, and every declaration
//! that could not be read, with the reason.

use std::collections::BTreeMap;

use serde::Serialize;

use crate::identity::Identity;
use crate::version::{Order, Rules, TagScheme};

/// The version a declaration makes the repository run, exactly one, or
/// unknown with why.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Pin {
    Known(String),
    Unknown(String),
}

impl Pin {
    pub fn version(&self) -> Option<&str> {
        match self {
            Pin::Known(version) => Some(version),
            Pin::Unknown(_) => None,
        }
    }
}

/// One place in a repository state that names a dependency, and what it
/// says of the version.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct Declaration {
    /// The dependency description that read it.
    pub description: String,
    /// Where it stands: a path and a pointer into the file.
    pub location: String,
    /// What it says of the version, as written.
    pub says: String,
    pub pin: Pin,
    /// The name it gives its dependency for people and recorders, given
    /// beside the identity and never in its place.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub label: Option<String>,
    /// How the dependency's tags spell its versions, where it states one.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub tag_scheme: Option<TagScheme>,
    /// The versions it accepts, as its ecosystem writes them, where it
    /// accepts more than one.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub range: Option<String>,
    /// Its claims: the other places in the repository state that a move of
    /// its dependency changes, where it names them.
    pub claims: Vec<String>,
    /// Where upstream keeps the dependency's releases and notes, where it
    /// states it, as the repository's `pkg:github` identity.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub upstream: Option<Identity>,
    /// The index a lock names for the package, where it names one: where
    /// a request for its versions goes, and never sent anywhere itself,
    /// since a lookup learns nothing of the repository but identities and
    /// versions.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub registry: Option<String>,
    /// The name a package manager gives the dependency where it differs
    /// from the identity, as a mise tool as `mise.toml` writes it: the
    /// argument of a command run on the asker's host, never sent beyond it.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub tool: Option<String>,
    /// The commit its lock records, where it records one, whatever its
    /// pin: what a branch is asked about when the dependency's channel is
    /// one.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub revision: Option<String>,
}

/// A declaration that could not be read, with the reason, and the input
/// it fetches where its description read one; never dropped from a
/// report.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct Unread {
    pub description: String,
    pub location: String,
    pub reason: String,
    #[serde(flatten)]
    pub input: Option<Input>,
}

impl Unread {
    /// The declaration at `location` of the description `description`
    /// that could not be read, as `unreadable` says.
    pub fn of(description: &str, location: &str, unreadable: Unreadable) -> Unread {
        Unread {
            description: description.to_string(),
            location: location.to_string(),
            reason: unreadable.reason,
            input: unreadable.input,
        }
    }
}

/// What an unread declaration fetches: its type, as a Nix lock's input
/// records it, `git`, or the scheme or backend of its address; its
/// address as written; and the address a lock records it locked at, where
/// that is another.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct Input {
    #[serde(rename = "type")]
    pub kind: String,
    pub address: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub locked: Option<String>,
}

impl Input {
    pub fn new(kind: &str, address: &str) -> Input {
        Input {
            kind: kind.to_string(),
            address: address.to_string(),
            locked: None,
        }
    }

    /// Its type as the text before the first `:` of `address`, its scheme
    /// or its backend.
    pub fn by_scheme(address: &str) -> Input {
        Input::new(address.split(':').next().unwrap_or_default(), address)
    }

    /// The repositories its addresses name, each `<owner>/<repo>`; none
    /// where any of them cannot be parsed.
    pub fn repositories(&self) -> Option<Vec<(String, String)>> {
        let mut named = repositories(&self.address)?;
        if let Some(locked) = &self.locked {
            named.extend(repositories(locked)?);
        }
        Some(named)
    }
}

/// The repositories `address` names: each two segments of its path that
/// stand one after the other, as `<owner>/<repo>`, a `.git` at the end of
/// the second cut. Its path is the text after its first `:`, with an
/// authority after `//` cut, as are its query and its fragment; so
/// `github:<owner>/<repo>` names `<owner>/<repo>`, and an scp-like
/// `git@host:<owner>/<repo>.git` does too. None where it holds no `:`, or
/// a `/` before its first `:`, so that it cannot be parsed.
pub fn repositories(address: &str) -> Option<Vec<(String, String)>> {
    let (head, path) = address.split_once(':')?;
    if head.is_empty() || head.contains('/') {
        return None;
    }
    let path = match path.strip_prefix("//") {
        Some(rest) => rest.find('/').map_or("", |at| &rest[at..]),
        None => path,
    };
    let path = path.split(['?', '#']).next().unwrap_or_default();
    let segments: Vec<&str> = path.split('/').filter(|s| !s.is_empty()).collect();
    Some(
        segments
            .windows(2)
            .map(|pair| {
                let repo = pair[1].strip_suffix(".git").unwrap_or(pair[1]);
                (pair[0].to_string(), repo.to_string())
            })
            .collect(),
    )
}

/// Why a declaration could not be read, and the input it fetches where
/// its description read one.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Unreadable {
    pub reason: String,
    pub input: Option<Input>,
}

impl Unreadable {
    /// A declaration of `input` that could not be read, for `reason`.
    pub fn fetching(input: Input, reason: String) -> Unreadable {
        Unreadable {
            reason,
            input: Some(input),
        }
    }
}

impl From<String> for Unreadable {
    fn from(reason: String) -> Unreadable {
        Unreadable {
            reason,
            input: None,
        }
    }
}

/// Every declaration of one identity, wherever it sits: two declarations
/// of one identity are one dependency, each kept with its own pin.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct Dependency {
    pub identity: Identity,
    pub declarations: Vec<Declaration>,
}

impl Dependency {
    /// The dependency's pin: the oldest of its declarations' pins by its
    /// version rules, unknown when any of them is unknown or two of them
    /// cannot be ordered.
    pub fn pin(&self) -> Pin {
        let rules = self.rules();
        let mut oldest: Option<&str> = None;
        for declaration in &self.declarations {
            let version = match &declaration.pin {
                Pin::Known(version) => version.as_str(),
                Pin::Unknown(why) => {
                    return Pin::Unknown(format!(
                        "{} gives no single version: {why}",
                        declaration.location
                    ))
                }
            };
            oldest = match oldest {
                None => Some(version),
                Some(held) => match rules.order(version, held) {
                    Order::Older => Some(version),
                    Order::Newer | Order::Same => Some(held),
                    Order::Undecided => {
                        return Pin::Unknown(format!(
                            "the declared pins {held} and {version} cannot be ordered"
                        ))
                    }
                },
            };
        }
        oldest.map_or_else(
            || Pin::Unknown("no declaration".to_string()),
            |version| Pin::Known(version.to_string()),
        )
    }

    /// The commit its declarations' locks record: known where each
    /// declaration records one and all are alike; unknown, naming why,
    /// where a declaration records none or two record different commits.
    /// A dependency on a branch is pinned at it.
    pub fn commit(&self) -> Pin {
        let mut held: Option<&str> = None;
        for declaration in &self.declarations {
            let Some(revision) = declaration.revision.as_deref() else {
                return Pin::Unknown(format!("{} records no commit", declaration.location));
            };
            match held {
                None => held = Some(revision),
                Some(commit) if commit == revision => {}
                Some(commit) => {
                    return Pin::Unknown(format!(
                        "the locks record two commits, {commit} and {revision}"
                    ))
                }
            }
        }
        held.map_or_else(
            || Pin::Unknown("no declaration".to_string()),
            |commit| Pin::Known(commit.to_string()),
        )
    }

    /// The labels its declarations give, each once, in their order.
    pub fn labels(&self) -> Vec<String> {
        let mut labels: Vec<String> = Vec::new();
        for label in self.declarations.iter().filter_map(|d| d.label.clone()) {
            if !labels.contains(&label) {
                labels.push(label);
            }
        }
        labels
    }

    /// Its version rules, by its identity and its tag scheme.
    pub fn rules(&self) -> Rules {
        Rules::of(&self.identity, &self.tag_scheme())
    }

    /// The tag scheme its declarations state: the first that states a
    /// calendar version, else the first that states one, or Semantic
    /// Versioning's `v`. Only a declaration that says so states a calendar
    /// version, while a ref's scheme is read off its spelling, so a flake
    /// input's `v2026.10.10` never outweighs a watch-list entry's
    /// `calendar = true`.
    pub fn tag_scheme(&self) -> TagScheme {
        let stated = || {
            self.declarations
                .iter()
                .filter_map(|d| d.tag_scheme.as_ref())
        };
        stated()
            .find(|scheme| scheme.calendar)
            .or_else(|| stated().next())
            .cloned()
            .unwrap_or_default()
    }
}

/// What the bound dependency descriptions read of one repository state.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize)]
pub struct Deps {
    pub dependencies: Vec<Dependency>,
    pub unread: Vec<Unread>,
}

impl Deps {
    /// Declarations of one identity become one dependency, wherever they
    /// sit and whichever description read them, in identity order.
    pub fn merge(parts: impl IntoIterator<Item = Deps>) -> Deps {
        let mut by_identity: BTreeMap<Identity, Vec<Declaration>> = BTreeMap::new();
        let mut unread = Vec::new();
        for part in parts {
            for dependency in part.dependencies {
                by_identity
                    .entry(dependency.identity)
                    .or_default()
                    .extend(dependency.declarations);
            }
            unread.extend(part.unread);
        }
        Deps {
            dependencies: by_identity
                .into_iter()
                .map(|(identity, declarations)| Dependency {
                    identity,
                    declarations,
                })
                .collect(),
            unread,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn declared(location: &str, pin: Pin) -> Declaration {
        Declaration {
            description: "test".into(),
            location: location.into(),
            says: String::new(),
            pin,
            label: None,
            tag_scheme: None,
            range: None,
            claims: vec![],
            upstream: None,
            registry: None,
            tool: None,
            revision: None,
        }
    }

    fn dependency(pins: Vec<Pin>) -> Dependency {
        Dependency {
            identity: Identity::github("o", "r"),
            declarations: pins
                .into_iter()
                .enumerate()
                .map(|(n, pin)| declared(&format!("file{n}"), pin))
                .collect(),
        }
    }

    #[test]
    fn four_the_pin_is_the_oldest_declared() {
        let pin = dependency(vec![Pin::Known("3.2.0".into()), Pin::Known("3.1.0".into())]).pin();
        assert_eq!(pin, Pin::Known("3.1.0".into()));
    }

    #[test]
    fn three_one_unknown_declaration_makes_the_pin_unknown() {
        let pin = dependency(vec![
            Pin::Known("3.2.0".into()),
            Pin::Unknown("a branch".into()),
        ])
        .pin();
        assert!(matches!(pin, Pin::Unknown(why) if why.contains("a branch")));
    }

    #[test]
    fn two_pins_that_cannot_be_ordered_make_it_unknown() {
        let pin = dependency(vec![
            Pin::Known("2026.10".into()),
            Pin::Known("2026.9".into()),
        ])
        .pin();
        assert!(matches!(pin, Pin::Unknown(why) if why.contains("cannot be ordered")));
    }

    /// A calendar scheme any declaration states is the dependency's,
    /// before a flake input's scheme read off its ref, so its level is
    /// undecided.
    #[test]
    fn c3_a_calendar_scheme_beside_a_flakes() {
        let scheme = |calendar| {
            Some(TagScheme {
                prefix: "v".into(),
                calendar,
            })
        };
        let dependency = Dependency {
            identity: Identity::github("jdx", "mise"),
            declarations: vec![
                Declaration {
                    tag_scheme: scheme(false),
                    ..declared("flake.lock#/nodes/mise", Pin::Known("2026.10.10".into()))
                },
                Declaration {
                    tag_scheme: scheme(true),
                    ..declared(
                        ".config/headwater-watch.toml#/entry/mise",
                        Pin::Known("2026.10.10".into()),
                    )
                },
            ],
        };
        assert!(dependency.tag_scheme().calendar);
        assert_eq!(dependency.rules(), Rules::Calendar);
        assert_eq!(
            dependency.rules().level("2026.10.10", "2026.11.1", false),
            crate::version::Level::Undecided
        );
    }

    /// A dependency on `boomdrivedev/schemas` whose declarations' locks
    /// record each revision given, at `flake.lock` and `devenv.lock`.
    fn locked(revisions: [Option<&str>; 2]) -> Dependency {
        Dependency {
            identity: Identity::github("boomdrivedev", "schemas"),
            declarations: ["flake.lock#/nodes/schemas", "devenv.lock#/nodes/schemas"]
                .into_iter()
                .zip(revisions)
                .map(|(location, revision)| Declaration {
                    revision: revision.map(str::to_string),
                    ..declared(location, Pin::Unknown("a revision".into()))
                })
                .collect(),
        }
    }

    const AT: &str = "3713d3138a934704e357f70c646e2c693f96c8ba";
    const HEAD: &str = "1a77e0c4d2b3f6a7e8c9d0b1a2f3e4d5c6b7a8f9";

    #[test]
    fn branch_pin_commit_one_commit_in_two_locks() {
        assert_eq!(locked([Some(AT), Some(AT)]).commit(), Pin::Known(AT.into()));
    }

    #[test]
    fn branch_pin_commit_two_commits_are_unknown() {
        let commit = locked([Some(AT), Some(HEAD)]).commit();
        assert!(
            matches!(&commit, Pin::Unknown(why) if why.contains(AT) && why.contains(HEAD)),
            "{commit:?}"
        );
    }

    #[test]
    fn branch_pin_commit_a_declaration_with_none_is_unknown() {
        let commit = locked([Some(AT), None]).commit();
        assert!(
            matches!(&commit, Pin::Unknown(why) if why.contains("devenv.lock#/nodes/schemas")),
            "{commit:?}"
        );
    }

    #[test]
    fn two_declarations_of_one_identity_are_one_dependency() {
        let part = |location: &str| Deps {
            dependencies: vec![Dependency {
                identity: Identity::github("O", "R"),
                declarations: vec![declared(location, Pin::Known("1.0.0".into()))],
            }],
            unread: vec![],
        };
        let merged = Deps::merge([part("a"), part("b")]);
        assert_eq!(merged.dependencies.len(), 1);
        assert_eq!(merged.dependencies[0].declarations.len(), 2);
    }

    fn pairs(address: &str) -> Option<Vec<String>> {
        repositories(address).map(|named| {
            named
                .into_iter()
                .map(|(owner, repo)| format!("{owner}/{repo}"))
                .collect()
        })
    }

    #[test]
    fn repository_scope_github_names_its_repository() {
        assert_eq!(
            pairs("github:boomdrivedev/flume/v0.31.0"),
            Some(vec!["boomdrivedev/flume".into(), "flume/v0.31.0".into()])
        );
    }

    #[test]
    fn repository_scope_a_url_names_each_two_segments_of_its_path() {
        let named = pairs(
            "https://registry.timber.dev/boomdrive/boomdrive/boomdrivedev/boomdrive-cloud/v1.4.0/boomdrive-aarch64-darwin.tar.gz",
        )
        .unwrap();
        assert!(
            named.contains(&"boomdrivedev/boomdrive-cloud".to_string()),
            "{named:?}"
        );
        assert!(
            !named.iter().any(|n| n.contains("registry.timber.dev")),
            "{named:?}"
        );
        assert_eq!(named.len(), 5);
    }

    #[test]
    fn repository_scope_an_authority_query_and_suffix_are_cut() {
        assert_eq!(
            pairs("git+ssh://git@gitlab.com/acme/tools.git?ref=main#sub"),
            Some(vec!["acme/tools".into()])
        );
        assert_eq!(pairs("https://example.org"), Some(vec![]));
    }

    #[test]
    fn repository_scope_an_scp_like_address_names_its_path() {
        assert_eq!(
            pairs("git@github.com:boomdrivedev/flume.git"),
            Some(vec!["boomdrivedev/flume".into()])
        );
        assert_eq!(
            pairs("ubi:BurntSushi/ripgrep"),
            Some(vec!["BurntSushi/ripgrep".into()])
        );
    }

    #[test]
    fn repository_scope_text_with_no_scheme_does_not_parse() {
        for address in ["odd-archive", "./vendor/a:b", "", ":boomdrivedev/flume"] {
            assert_eq!(pairs(address), None, "{address}");
        }
    }

    #[test]
    fn repository_scope_a_locked_address_is_read_too() {
        let input = Input {
            kind: "indirect".into(),
            address: "flake:nixpkgs".into(),
            locked: Some("github:NixOS/nixpkgs/0a1b2c3".into()),
        };
        let named = input.repositories().unwrap();
        assert!(
            named.contains(&("NixOS".into(), "nixpkgs".into())),
            "{named:?}"
        );
        let unparsed = Input {
            locked: Some("odd-archive".into()),
            ..input
        };
        assert_eq!(unparsed.repositories(), None);
    }
}
