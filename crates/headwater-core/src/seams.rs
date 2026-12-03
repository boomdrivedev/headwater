//! The release lookup's seam (B.3, B.4) and the advisory lookup's (B.5),
//! each a trait its profiles implement (model section 6). A lookup is
//! asked for many identities at once, and learns nothing of the repository
//! but them and their tag schemes or versions (37). A profile that reads
//! notes in the same answer, as GitHub's release bodies come with their
//! releases, gives each release's notes under its notes lookup's name
//! (C.4).

use std::collections::BTreeMap;

use serde::Serialize;

use crate::identity::Identity;
use crate::version::TagScheme;

/// What a lookup is asked of one identity: the identity, its tag scheme
/// where a declaration states one (43), and where upstream keeps its
/// releases where a declaration states it (68).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Query {
    pub identity: Identity,
    pub tag_scheme: TagScheme,
}

/// What upstream wrote of a release, whole and unchanged; that it wrote
/// nothing; or that the notes lookup could not be read (46, 55).
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum NotesAnswer {
    Text(String),
    WroteNothing,
    Unread(String),
}

/// One release as a lookup lists it (43).
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct Listed {
    /// The tag the release is at: its link's name.
    pub tag: String,
    /// The version in its normal spelling (10; C.1).
    pub version: String,
    /// When it was published, in RFC 3339, where the lookup says.
    pub date: Option<String>,
    pub link: String,
    /// The lookup's own prerelease mark, where it gives one (43).
    pub prerelease: Option<bool>,
    pub withdrawn: bool,
    /// The notes, read in the same answer by the notes lookup named.
    pub notes: Option<(String, NotesAnswer)>,
    /// The facts upstream states of the release, where the lookup gives
    /// any (72).
    pub upstream_facts: BTreeMap<String, serde_json::Value>,
}

/// A lookup's answer for one identity (43).
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Listing {
    Listed(Vec<Listed>),
    Unreached(String),
}

/// A release lookup (43, 44, 68, 73). The order and the level are the
/// core's, by Semantic Versioning, for every profile of this version
/// (`crate::version`).
pub trait ReleaseLookup {
    /// The profile's name, as a binding and a report give it.
    fn name(&self) -> &str;
    /// Every release it lists for each identity asked, in the order asked.
    fn list_releases(&self, queries: &[Query]) -> Vec<(Identity, Listing)>;
}

/// What an advisory lookup is asked of one identity: one version it is
/// pinned at, and nothing else of the repository (37, 47).
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Serialize)]
pub struct AdvisoryQuery {
    pub identity: Identity,
    pub version: String,
}

/// One severity entry as the advisory gives it: its type, as `CVSS_V3`,
/// and its score, as the vector or number written there (11, 47).
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct Severity {
    #[serde(rename = "type")]
    pub kind: String,
    pub score: String,
}

/// One advisory as its lookup gives it: its identity, its aliases, its
/// summary, its severity as written, the time it was withdrawn where it
/// was, and a link (47; vocabulary: *advisory*). Nothing of it is
/// computed by headwater (11).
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
/// advisory naming it, or that the lookup could not be reached, with why
/// (47).
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Advisories {
    Read(Vec<Advisory>),
    Unreached(String),
}

/// An advisory lookup (B.5; 47): given identities and versions, every
/// advisory naming each version, or that it could not be reached.
pub trait AdvisoryLookup {
    /// The profile's name, as a binding and a report give it.
    fn name(&self) -> &str;
    /// Whether it answers for `identity`, so it is never asked of one it
    /// would answer with nothing where nobody can tell (51).
    fn knows(&self, identity: &Identity) -> bool;
    /// Every advisory naming each version asked, in the order asked.
    fn read_advisories(&self, queries: &[AdvisoryQuery]) -> Vec<(AdvisoryQuery, Advisories)>;
}
