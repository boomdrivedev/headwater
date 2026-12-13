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

/// A declaration that could not be read, with the reason; never dropped
/// from a report.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct Unread {
    pub description: String,
    pub location: String,
    pub reason: String,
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
}
