//! The release lookup's seam, which lists releases and may carry their
//! notes, and the advisory lookup's, each a trait its profiles implement.
//! A lookup is asked for many identities at once, and learns nothing of
//! the repository but them and their tag schemes or versions. A profile
//! that reads notes in the same answer, as GitHub's release bodies come
//! with their releases, gives each release's notes under its notes
//! lookup's name. A dependency channel's answers are data the check
//! judges: what a timber channel held, whether a branch's line holds a
//! commit, and each channel's head.

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};

use crate::config::DependencyChannel;
use crate::declaration::{Declaration, Dependency};
use crate::identity::Identity;
use crate::version::TagScheme;

/// What a lookup is asked of one identity: the identity, its tag scheme
/// where a declaration states one, where upstream keeps its releases where
/// a declaration states it, the index a lock names for it, and the name
/// mise gives it. Each is taken from the dependency's first declaration
/// that states it, the tool from its first mise declaration, since mise's
/// lookup alone asks by it. The registry and the tool are where a request
/// goes and the argument of a command on the asker's host, never sent
/// themselves, so a lookup learns nothing of the repository but
/// identities and versions.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Query {
    pub identity: Identity,
    pub tag_scheme: TagScheme,
    pub upstream: Option<Identity>,
    pub registry: Option<String>,
    pub tool: Option<String>,
}

impl Query {
    /// The identity alone, with Semantic Versioning's `v` tag scheme.
    pub fn of_identity(identity: Identity) -> Query {
        Query {
            identity,
            tag_scheme: TagScheme::default(),
            upstream: None,
            registry: None,
            tool: None,
        }
    }

    /// What a lookup is asked of `dependency`.
    pub fn of(dependency: &Dependency) -> Query {
        let first = |field: fn(&Declaration) -> Option<&String>| {
            dependency
                .declarations
                .iter()
                .find_map(|d| field(d).cloned())
        };
        Query {
            identity: dependency.identity.clone(),
            tag_scheme: dependency.tag_scheme(),
            upstream: dependency
                .declarations
                .iter()
                .find_map(|d| d.upstream.clone()),
            registry: first(|d| d.registry.as_ref()),
            tool: dependency
                .declarations
                .iter()
                .filter(|d| d.description == crate::mise::PROFILE)
                .find_map(|d| d.tool.clone()),
        }
    }
}

/// What a timber channel held: each version that a move brought it to, in
/// the order of the first move to each, and its head; an empty channel held
/// none and has no head. Beside them, for the bump, each move in its order
/// and the notes of each version of its component.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize)]
pub struct ChannelHeld {
    pub head: Option<String>,
    pub versions: Vec<String>,
    /// The version that each move brought the channel to, oldest move
    /// first, a version once for each move to it, the head's move last. The
    /// bump's alone: no answer of the check gives them.
    #[serde(skip)]
    pub moves: Vec<String>,
    /// When the channel last moved to each version that it held, in
    /// RFC 3339. The bump's alone, as the moves are.
    #[serde(skip)]
    pub moved_at: BTreeMap<String, String>,
    /// The bump's alone, as the moves are.
    #[serde(skip)]
    pub notes: ComponentNotes,
    /// Each version of the component of which timber could not read whether
    /// it holds a breaking change, by which the check says why a newer
    /// version is not offered.
    #[serde(skip)]
    pub breaking_unread: Vec<UnreadVersion>,
}

/// The notes of each version of one component, whether or not a channel
/// held it, and why each channel of it that could not be read was not,
/// since a version that only such a channel names, and so its notes, is
/// then unknown.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct ComponentNotes {
    pub versions: Vec<(String, NotesAnswer)>,
    pub refused: Vec<String>,
}

/// What a branch answers of one commit: its head, and whether the commit
/// is the head or one the head descends from.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct OnLine {
    pub head: String,
    pub commit: String,
    pub on_line: bool,
}

/// What a dependency channel answered about one pin: the versions a timber
/// channel held, whether a branch's line holds the pin's commit, or why
/// the channel was not reached.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum ChannelAnswer {
    Held(ChannelHeld),
    OnLine(OnLine),
    Unreached(String),
}

/// What a branch answered when it was asked: its head, and each commit
/// asked about, on its line or not, or why GitHub did not compare it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct BranchAnswer {
    pub head: String,
    pub commits: BTreeMap<String, Result<bool, String>>,
}

/// What one dependency channel answered: a timber channel's versions, or
/// a branch's head and commits.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ChannelAnswered {
    Timber(ChannelHeld),
    Branch(BranchAnswer),
}

/// The answers of a run's dependency channels, each channel asked once,
/// by the identity it holds and the channel: what it answered, or why it
/// was not reached.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct ChannelAnswers {
    pub channels: BTreeMap<(Identity, DependencyChannel), Result<ChannelAnswered, String>>,
}

impl ChannelAnswers {
    fn of(
        &self,
        identity: &Identity,
        channel: &DependencyChannel,
    ) -> Result<&ChannelAnswered, String> {
        match self.channels.get(&(identity.clone(), channel.clone())) {
            None => Err(format!("{channel} was not asked about {identity}")),
            Some(Err(why)) => Err(why.clone()),
            Some(Ok(answered)) => Ok(answered),
        }
    }

    /// What `channel` answered about a pin of `identity`: a timber
    /// channel's versions, whatever the pin, or whether a branch's line
    /// holds `commit`.
    pub fn answer(
        &self,
        identity: &Identity,
        channel: &DependencyChannel,
        commit: Option<&str>,
    ) -> ChannelAnswer {
        match self.of(identity, channel) {
            Err(why) => ChannelAnswer::Unreached(why),
            Ok(ChannelAnswered::Timber(held)) => ChannelAnswer::Held(ChannelHeld {
                moves: vec![],
                moved_at: BTreeMap::new(),
                notes: ComponentNotes::default(),
                ..held.clone()
            }),
            Ok(ChannelAnswered::Branch(branch)) => {
                let Some(commit) = commit else {
                    return ChannelAnswer::Unreached(format!(
                        "{channel} of {identity} was asked about no commit"
                    ));
                };
                match branch.commits.get(commit) {
                    None => ChannelAnswer::Unreached(format!(
                        "{channel} of {identity} was not asked about {commit}"
                    )),
                    Some(Err(why)) => ChannelAnswer::Unreached(why.clone()),
                    Some(Ok(on_line)) => ChannelAnswer::OnLine(OnLine {
                        head: branch.head.clone(),
                        commit: commit.to_string(),
                        on_line: *on_line,
                    }),
                }
            }
        }
    }

    /// The head of `channel` for `identity`: a timber channel's version,
    /// none where it is empty, or a branch's commit; or why it was not
    /// reached.
    pub fn head(
        &self,
        identity: &Identity,
        channel: &DependencyChannel,
    ) -> Result<Option<String>, String> {
        match self.of(identity, channel)? {
            ChannelAnswered::Timber(held) => Ok(held.head.clone()),
            ChannelAnswered::Branch(branch) => Ok(Some(branch.head.clone())),
        }
    }

    /// The version that each move brought `channel` to for `identity`,
    /// oldest move first: none of a branch, or of a channel that was not
    /// reached.
    pub fn moves(&self, identity: &Identity, channel: &DependencyChannel) -> Vec<String> {
        match self.of(identity, channel) {
            Ok(ChannelAnswered::Timber(held)) => held.moves.clone(),
            Ok(ChannelAnswered::Branch(_)) | Err(_) => vec![],
        }
    }

    /// When `channel` last moved to each version for `identity`, in
    /// RFC 3339: none of a branch, or of a channel that was not reached.
    pub fn moved_at(
        &self,
        identity: &Identity,
        channel: &DependencyChannel,
    ) -> BTreeMap<String, String> {
        match self.of(identity, channel) {
            Ok(ChannelAnswered::Timber(held)) => held.moved_at.clone(),
            Ok(ChannelAnswered::Branch(_)) | Err(_) => BTreeMap::new(),
        }
    }

    /// The notes of each version of the component of `channel` for
    /// `identity`: none of a branch, or of a channel that was not reached.
    pub fn notes(&self, identity: &Identity, channel: &DependencyChannel) -> ComponentNotes {
        match self.of(identity, channel) {
            Ok(ChannelAnswered::Timber(held)) => held.notes.clone(),
            Ok(ChannelAnswered::Branch(_)) | Err(_) => ComponentNotes::default(),
        }
    }
}

/// What upstream wrote of a release, whole and unchanged; that it wrote
/// nothing; or that the notes lookup could not be read, which never keeps
/// the release out of a report.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum NotesAnswer {
    Text(String),
    WroteNothing,
    Unread(String),
}

/// One release as a lookup lists it.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Listed {
    /// The tag the release is at: its link's name.
    pub tag: String,
    /// The version in its normal spelling, without a tag's prefix: the
    /// release's one identity, whichever tag spells it.
    pub version: String,
    /// When it was published, in RFC 3339, where the lookup says.
    pub date: Option<String>,
    pub link: String,
    /// The lookup's own prerelease mark, where it gives one.
    pub prerelease: Option<bool>,
    pub withdrawn: bool,
    /// The notes, read in the same answer by the notes lookup named.
    pub notes: Option<(String, NotesAnswer)>,
    /// The facts upstream states of the release, where the lookup gives
    /// any, given apart from headwater's own and never standing for them.
    pub upstream_facts: BTreeMap<String, serde_json::Value>,
    /// Each version of the component that its publisher says holds a
    /// breaking change, whether or not the lookup lists it and wherever it
    /// stands against a pin, which a lookup is never told. None of a lookup
    /// whose publishers say no such thing.
    pub breaking: Vec<BreakingVersion>,
    /// Each version of the component of which the lookup could not read
    /// whether it holds a breaking change. A version of which the publisher
    /// says nothing is in neither list.
    pub breaking_unread: Vec<UnreadVersion>,
}

/// A version that its publisher says holds a breaking change, with its
/// notes: none where the answer is one kept from an earlier run, until
/// they are given from the host.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct BreakingVersion {
    pub version: String,
    pub notes: Option<NotesAnswer>,
}

/// A version of which a lookup could not read whether it holds a breaking
/// change, and why.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct UnreadVersion {
    pub version: String,
    pub reason: String,
}

/// A lookup's answer for one identity.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Listing {
    Listed(Vec<Listed>),
    Unreached(String),
}

/// A release lookup. The order and the level are the core's, by the
/// dependency's own version rules, for every profile
/// (`crate::version::Rules`), so two versions order the same way whoever
/// lists them.
pub trait ReleaseLookup {
    /// The profile's name, as a binding and a report give it.
    fn name(&self) -> &str;
    /// Every release it lists for each identity asked, in the order asked.
    fn list_releases(&self, queries: &[Query]) -> Vec<(Identity, Listing)>;
}

/// What an advisory lookup is asked of one identity: one version it is
/// pinned at, and nothing else of the repository.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Serialize)]
pub struct AdvisoryQuery {
    pub identity: Identity,
    pub version: String,
}

/// One severity entry as the advisory gives it: its type, as `CVSS_V3`,
/// and its score, as the vector or number written there, never judged or
/// reworded by headwater.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct Severity {
    #[serde(rename = "type")]
    pub kind: String,
    pub score: String,
}

/// One advisory, a published warning that names versions of a dependency
/// as unsafe, as its lookup gives it: its identity, its aliases, its
/// summary, its severity as written, the time it was withdrawn where it
/// was, and a link. Nothing of it is computed by headwater.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct Advisory {
    pub id: String,
    pub aliases: Vec<String>,
    pub summary: Option<String>,
    /// The advisory's severity entries, each as written.
    pub severity: Vec<Severity>,
    /// The database's own word for its severity, where it gives one.
    pub database_severity: Option<String>,
    /// When it was withdrawn, in RFC 3339, where it was.
    pub withdrawn: Option<String>,
    pub link: String,
}

/// An advisory lookup's answer for one identity at one version: every
/// advisory naming it, or that the lookup could not be reached, with why.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Advisories {
    Read(Vec<Advisory>),
    Unreached(String),
}

/// An advisory lookup: given identities and versions, every advisory
/// naming each version, or that it could not be reached.
pub trait AdvisoryLookup {
    /// The profile's name, as a binding and a report give it.
    fn name(&self) -> &str;
    /// Whether it answers for `identity`, so it is never asked of one it
    /// would answer with nothing where nobody can tell. Where the binding
    /// names no advisory lookup, every one that knows an identity is bound.
    fn knows(&self, identity: &Identity) -> bool;
    /// Every advisory naming each version asked, in the order asked.
    fn read_advisories(&self, queries: &[AdvisoryQuery]) -> Vec<(AdvisoryQuery, Advisories)>;
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::declaration::Pin;

    fn declared(description: &str, tool: &str) -> Declaration {
        Declaration {
            description: description.into(),
            location: format!("{description}.toml"),
            says: String::new(),
            pin: Pin::Known("0.3.0".into()),
            label: None,
            tag_scheme: None,
            range: None,
            claims: vec![],
            upstream: None,
            registry: None,
            tool: Some(tool.into()),
            revision: None,
        }
    }

    /// A query's tool is its first mise declaration's, so a Cargo git
    /// dependency's package, declared first, is never mise's argument.
    #[test]
    fn sixty_five_a_querys_tool_is_mises() {
        let weir = Dependency {
            identity: Identity::github("boomdrivedev", "weir"),
            declarations: vec![
                declared(crate::cargo::PROFILE, "weir-capture"),
                declared(crate::mise::PROFILE, "github:boomdrivedev/weir"),
            ],
        };
        assert_eq!(
            Query::of(&weir).tool.as_deref(),
            Some("github:boomdrivedev/weir")
        );
        let cargo_alone = Dependency {
            declarations: weir.declarations[..1].to_vec(),
            ..weir
        };
        assert_eq!(Query::of(&cargo_alone).tool, None);
    }
}
