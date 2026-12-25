// Written by `weir schema gen` from version 1 of the store's schema. Do not edit it by hand.
#![allow(clippy::all, clippy::pedantic, clippy::nursery, missing_docs)]
///A person's word on one release of one dependency of a repository, given only by an explicit request: dismissed, skipped until a newer release is listed, or withdrawn, which leaves the release as if no word had been given. The latest word of a release decides.
#[derive(
    ::livestore_schema::Event,
    ::serde::Deserialize,
    ::serde::Serialize,
    Clone,
    Debug
)]
#[event(name = "v1.Acknowledged")]
#[serde(deny_unknown_fields)]
pub struct Acknowledged {
    ///When it was given.
    pub at: Time,
    ///Who gave it, as the request named them or as git names the asker, recorded as given and never authenticated.
    pub by: ::std::string::String,
    pub identity: Identity,
    pub repository: Repository,
    ///The release, in the dependency's normal spelling.
    pub version: Version,
    ///The word given: `dismissed` leaves the release out of every report, `skipped` leaves it out until a newer release that is not withdrawn is listed, and `withdrawn` takes back the word before it.
    pub word: AcknowledgedWord,
}
///The word given: `dismissed` leaves the release out of every report, `skipped` leaves it out until a newer release that is not withdrawn is listed, and `withdrawn` takes back the word before it.
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub enum AcknowledgedWord {
    #[serde(rename = "dismissed")]
    Dismissed,
    #[serde(rename = "skipped")]
    Skipped,
    #[serde(rename = "withdrawn")]
    Withdrawn,
}
///A dependency's identity, its Package URL with no version.
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
#[serde(transparent)]
pub struct Identity(pub ::std::string::String);
impl ::std::ops::Deref for Identity {
    type Target = ::std::string::String;
    fn deref(&self) -> &::std::string::String {
        &self.0
    }
}
impl ::std::convert::From<Identity> for ::std::string::String {
    fn from(value: Identity) -> Self {
        value.0
    }
}
impl ::std::convert::From<::std::string::String> for Identity {
    fn from(value: ::std::string::String) -> Self {
        Self(value)
    }
}
///A lookup, by the name of its profile, as a binding and a report give it.
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
#[serde(transparent)]
pub struct Lookup(pub ::std::string::String);
impl ::std::ops::Deref for Lookup {
    type Target = ::std::string::String;
    fn deref(&self) -> &::std::string::String {
        &self.0
    }
}
impl ::std::convert::From<Lookup> for ::std::string::String {
    fn from(value: Lookup) -> Self {
        value.0
    }
}
impl ::std::convert::From<::std::string::String> for Lookup {
    fn from(value: ::std::string::String) -> Self {
        Self(value)
    }
}
///The repository of the drive, as headwater names it: the owner and the name in the address of its clone's `origin` remote, the last two parts of its path without `.git`, lowercased, `<owner>/<name>`.
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
#[serde(transparent)]
pub struct Repository(pub ::std::string::String);
impl ::std::ops::Deref for Repository {
    type Target = ::std::string::String;
    fn deref(&self) -> &::std::string::String {
        &self.0
    }
}
impl ::std::convert::From<Repository> for ::std::string::String {
    fn from(value: Repository) -> Self {
        value.0
    }
}
impl ::std::convert::From<::std::string::String> for Repository {
    fn from(value: ::std::string::String) -> Self {
        Self(value)
    }
}
///One run's findings of a repository, written once by a run that scanned at least one tier: the repository state read, each tier scanned, and each dependency of the repository state with its pin, its advisories and, where its tier was scanned, each release lookup's answer of the releases at or after its pin, or the lookup's failure. It holds no release's notes and no credential.
#[derive(
    ::livestore_schema::Event,
    ::serde::Deserialize,
    ::serde::Serialize,
    Clone,
    Debug
)]
#[event(name = "v1.Scanned")]
#[serde(deny_unknown_fields)]
pub struct Scanned {
    ///When the run began: the time each of its lookups was asked.
    pub began: Time,
    ///The commit the checkout read was at, or null where git names none.
    #[serde(deserialize_with = "::std::option::Option::deserialize")]
    pub commit: ::std::option::Option<::std::string::String>,
    ///Each dependency of the repository state, in identity order, whether or not its tier was scanned.
    pub dependencies: ::std::vec::Vec<ScannedDependenciesItem>,
    ///The tree of the headwater that made the findings: the tree id that its program names.
    pub headwater: ::std::string::String,
    pub repository: Repository,
    ///Each tier the run scanned, by name, and whether every lookup asked about each of its dependencies answered.
    pub tiers: ::std::vec::Vec<ScannedTiersItem>,
    ///Whether the checkout held changes its commit does not.
    pub uncommitted: bool,
}
///`ScannedDependenciesItem`
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
#[serde(deny_unknown_fields)]
pub struct ScannedDependenciesItem {
    ///Each advisory lookup's answer of its pins; none where no advisory lookup knows it or its pin is unknown.
    pub advisories: ::std::vec::Vec<ScannedDependenciesItemAdvisoriesItem>,
    pub identity: Identity,
    ///The names its declarations give it for people and recorders, each once.
    pub labels: ::std::vec::Vec<::std::string::String>,
    ///Each release lookup asked of it in this run, in the order asked: its answer or its failure. None where the run did not ask its release lookups.
    pub lookups: ::std::vec::Vec<ScannedDependenciesItemLookupsItem>,
    pub pin: ScannedDependenciesItemPin,
    ///Its scan in this run, or null where the run did not ask its release lookups.
    #[serde(deserialize_with = "::std::option::Option::deserialize")]
    pub scanned: ::std::option::Option<ScannedDependenciesItemScanned>,
    ///Its tier, or null where two tiers name it alike.
    #[serde(deserialize_with = "::std::option::Option::deserialize")]
    pub tier: ::std::option::Option<::std::string::String>,
    ///Why it is unread, where it is: two tiers name it alike. Null otherwise.
    #[serde(deserialize_with = "::std::option::Option::deserialize")]
    pub unread: ::std::option::Option<::std::string::String>,
}
///`ScannedDependenciesItemAdvisoriesItem`
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
#[serde(deny_unknown_fields)]
pub struct ScannedDependenciesItemAdvisoriesItem {
    pub lookup: Lookup,
    ///Each advisory naming one of its pins, as the lookup gave it.
    pub named: ::std::vec::Vec<ScannedDependenciesItemAdvisoriesItemNamedItem>,
    ///Why the lookup's answer is unread, or null where it answered of every pin.
    #[serde(deserialize_with = "::std::option::Option::deserialize")]
    pub unread: ::std::option::Option<::std::string::String>,
}
///`ScannedDependenciesItemAdvisoriesItemNamedItem`
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
#[serde(deny_unknown_fields)]
pub struct ScannedDependenciesItemAdvisoriesItemNamedItem {
    ///The advisory's identity in its database.
    pub advisory: ::std::string::String,
    ///Its identities in other databases.
    pub aliases: ::std::vec::Vec<::std::string::String>,
    ///A link to it.
    pub link: ::std::string::String,
    ///The dependency's pins it names, in version order.
    pub pins: ::std::vec::Vec<Version>,
    ///Its summary as written, or null where it gives none.
    #[serde(deserialize_with = "::std::option::Option::deserialize")]
    pub summary: ::std::option::Option<::std::string::String>,
    ///When it was withdrawn, as the database spells it, or null where it was not.
    #[serde(deserialize_with = "::std::option::Option::deserialize")]
    pub withdrawn: ::std::option::Option<::std::string::String>,
}
///`ScannedDependenciesItemLookupsItem`
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
#[serde(deny_unknown_fields)]
pub struct ScannedDependenciesItemLookupsItem {
    ///When the lookup was asked.
    pub asked_at: Time,
    ///Why the lookup was not reached, where it was not. Absent where it answered.
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub failed: ::std::option::Option<::std::string::String>,
    pub lookup: Lookup,
    ///The notes lookup that read the releases' notes in the same answer, or null where none did. The notes are kept on the host that read them, never here.
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub notes_lookup: ::std::option::Option<::std::string::String>,
    ///The pin the lookup was asked at, which its releases' levels are against, or null where the pin was unknown.
    #[serde(deserialize_with = "::std::option::Option::deserialize")]
    pub pin: ::std::option::Option<::std::string::String>,
    ///The releases it listed at or after the pin, the pin's own among them and those whose order against it is undecided; of an unknown pin, its newest release alone. Absent where it failed.
    #[serde(default, skip_serializing_if = "::std::vec::Vec::is_empty")]
    pub releases: ::std::vec::Vec<ScannedDependenciesItemLookupsItemReleasesItem>,
}
///`ScannedDependenciesItemLookupsItemReleasesItem`
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
#[serde(deny_unknown_fields)]
pub struct ScannedDependenciesItemLookupsItemReleasesItem {
    ///When it was published, as the lookup spells it, or null where it does not say.
    #[serde(deserialize_with = "::std::option::Option::deserialize")]
    pub date: ::std::option::Option<::std::string::String>,
    ///How big a step it is from the pin the lookup was asked at; absent for the pin's own release and of an unknown pin.
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub level: ::std::option::Option<
        ScannedDependenciesItemLookupsItemReleasesItemLevel,
    >,
    ///A link to the release.
    pub link: ::std::string::String,
    ///The lookup's own prerelease mark, or null where it gives none.
    #[serde(deserialize_with = "::std::option::Option::deserialize")]
    pub prerelease: ::std::option::Option<bool>,
    ///The tag the release is at: its link's name.
    pub tag: ::std::string::String,
    ///The facts upstream states of the release, by name, given apart from headwater's own: each fact's value as its JSON text.
    pub upstream_facts: ::std::collections::BTreeMap<
        ::std::string::String,
        ::std::string::String,
    >,
    pub version: Version,
    ///Whether upstream withdrew it.
    pub withdrawn: bool,
}
///How big a step it is from the pin the lookup was asked at; absent for the pin's own release and of an unknown pin.
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub enum ScannedDependenciesItemLookupsItemReleasesItemLevel {
    #[serde(rename = "major")]
    Major,
    #[serde(rename = "minor")]
    Minor,
    #[serde(rename = "patch")]
    Patch,
    #[serde(rename = "prerelease")]
    Prerelease,
    #[serde(rename = "undecided")]
    Undecided,
}
///Its pin: the version it is pinned at, or why its pin is unknown.
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
#[serde(deny_unknown_fields)]
pub struct ScannedDependenciesItemPin {
    ///Why its pin is unknown.
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub unknown: ::std::option::Option<::std::string::String>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub version: ::std::option::Option<Version>,
}
///Its scan in this run, or null where the run did not ask its release lookups.
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
#[serde(deny_unknown_fields)]
pub struct ScannedDependenciesItemScanned {
    ///Whether every release lookup and every advisory lookup asked about it answered.
    pub complete: bool,
}
///`ScannedTiersItem`
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
#[serde(deny_unknown_fields)]
pub struct ScannedTiersItem {
    ///Whether the tier's scan is complete.
    pub complete: bool,
    pub name: Tier,
}
///A tier, by the name the tiers declaration gives it.
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
#[serde(transparent)]
pub struct Tier(pub ::std::string::String);
impl ::std::ops::Deref for Tier {
    type Target = ::std::string::String;
    fn deref(&self) -> &::std::string::String {
        &self.0
    }
}
impl ::std::convert::From<Tier> for ::std::string::String {
    fn from(value: Tier) -> Self {
        value.0
    }
}
impl ::std::convert::From<::std::string::String> for Tier {
    fn from(value: ::std::string::String) -> Self {
        Self(value)
    }
}
///A time headwater writes, in UTC to the second, so every time it writes orders as text.
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
#[serde(transparent)]
pub struct Time(pub ::std::string::String);
impl ::std::ops::Deref for Time {
    type Target = ::std::string::String;
    fn deref(&self) -> &::std::string::String {
        &self.0
    }
}
impl ::std::convert::From<Time> for ::std::string::String {
    fn from(value: Time) -> Self {
        value.0
    }
}
impl ::std::convert::From<::std::string::String> for Time {
    fn from(value: ::std::string::String) -> Self {
        Self(value)
    }
}
///A version in the dependency's normal spelling, without a tag's prefix: a release's one identity, whichever tag spells it.
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
#[serde(transparent)]
pub struct Version(pub ::std::string::String);
impl ::std::ops::Deref for Version {
    type Target = ::std::string::String;
    fn deref(&self) -> &::std::string::String {
        &self.0
    }
}
impl ::std::convert::From<Version> for ::std::string::String {
    fn from(value: Version) -> Self {
        value.0
    }
}
impl ::std::convert::From<::std::string::String> for Version {
    fn from(value: ::std::string::String) -> Self {
        Self(value)
    }
}
impl ::livestore_schema::SchemaType for AcknowledgedWord {
    fn schema() -> ::livestore_schema::ValueSchema {
        ::livestore_schema::value_schema::literals(["dismissed", "skipped", "withdrawn"])
    }
}
impl ::livestore_schema::SchemaType for Identity {
    fn schema() -> ::livestore_schema::ValueSchema {
        <::std::string::String as ::livestore_schema::SchemaType>::schema()
    }
}
impl ::livestore_schema::SchemaType for Lookup {
    fn schema() -> ::livestore_schema::ValueSchema {
        <::std::string::String as ::livestore_schema::SchemaType>::schema()
    }
}
impl ::livestore_schema::SchemaType for Repository {
    fn schema() -> ::livestore_schema::ValueSchema {
        <::std::string::String as ::livestore_schema::SchemaType>::schema()
    }
}
impl ::livestore_schema::SchemaType for ScannedDependenciesItem {
    fn schema() -> ::livestore_schema::ValueSchema {
        ::livestore_schema::value_schema::struct_([
            (
                "advisories",
                <::std::vec::Vec<
                    ScannedDependenciesItemAdvisoriesItem,
                > as ::livestore_schema::SchemaType>::schema(),
            ),
            ("identity", <Identity as ::livestore_schema::SchemaType>::schema()),
            (
                "labels",
                <::std::vec::Vec<
                    ::std::string::String,
                > as ::livestore_schema::SchemaType>::schema(),
            ),
            (
                "lookups",
                <::std::vec::Vec<
                    ScannedDependenciesItemLookupsItem,
                > as ::livestore_schema::SchemaType>::schema(),
            ),
            (
                "pin",
                <ScannedDependenciesItemPin as ::livestore_schema::SchemaType>::schema(),
            ),
            (
                "scanned",
                <::std::option::Option<
                    ScannedDependenciesItemScanned,
                > as ::livestore_schema::SchemaType>::schema(),
            ),
            (
                "tier",
                <::std::option::Option<
                    ::std::string::String,
                > as ::livestore_schema::SchemaType>::schema(),
            ),
            (
                "unread",
                <::std::option::Option<
                    ::std::string::String,
                > as ::livestore_schema::SchemaType>::schema(),
            ),
        ])
    }
}
impl ::livestore_schema::SchemaType for ScannedDependenciesItemAdvisoriesItem {
    fn schema() -> ::livestore_schema::ValueSchema {
        ::livestore_schema::value_schema::struct_([
            ("lookup", <Lookup as ::livestore_schema::SchemaType>::schema()),
            (
                "named",
                <::std::vec::Vec<
                    ScannedDependenciesItemAdvisoriesItemNamedItem,
                > as ::livestore_schema::SchemaType>::schema(),
            ),
            (
                "unread",
                <::std::option::Option<
                    ::std::string::String,
                > as ::livestore_schema::SchemaType>::schema(),
            ),
        ])
    }
}
impl ::livestore_schema::SchemaType for ScannedDependenciesItemAdvisoriesItemNamedItem {
    fn schema() -> ::livestore_schema::ValueSchema {
        ::livestore_schema::value_schema::struct_([
            (
                "advisory",
                <::std::string::String as ::livestore_schema::SchemaType>::schema(),
            ),
            (
                "aliases",
                <::std::vec::Vec<
                    ::std::string::String,
                > as ::livestore_schema::SchemaType>::schema(),
            ),
            (
                "link",
                <::std::string::String as ::livestore_schema::SchemaType>::schema(),
            ),
            (
                "pins",
                <::std::vec::Vec<Version> as ::livestore_schema::SchemaType>::schema(),
            ),
            (
                "summary",
                <::std::option::Option<
                    ::std::string::String,
                > as ::livestore_schema::SchemaType>::schema(),
            ),
            (
                "withdrawn",
                <::std::option::Option<
                    ::std::string::String,
                > as ::livestore_schema::SchemaType>::schema(),
            ),
        ])
    }
}
impl ::livestore_schema::SchemaType for ScannedDependenciesItemLookupsItem {
    fn schema() -> ::livestore_schema::ValueSchema {
        ::livestore_schema::value_schema::struct_([
            ("asked_at", <Time as ::livestore_schema::SchemaType>::schema()),
            (
                "failed",
                <::std::option::Option<
                    ::std::string::String,
                > as ::livestore_schema::SchemaType>::schema(),
            ),
            ("lookup", <Lookup as ::livestore_schema::SchemaType>::schema()),
            (
                "notes_lookup",
                <::std::option::Option<
                    ::std::string::String,
                > as ::livestore_schema::SchemaType>::schema(),
            ),
            (
                "pin",
                <::std::option::Option<
                    ::std::string::String,
                > as ::livestore_schema::SchemaType>::schema(),
            ),
            (
                "releases",
                <::std::vec::Vec<
                    ScannedDependenciesItemLookupsItemReleasesItem,
                > as ::livestore_schema::SchemaType>::schema(),
            ),
        ])
    }
}
impl ::livestore_schema::SchemaType for ScannedDependenciesItemLookupsItemReleasesItem {
    fn schema() -> ::livestore_schema::ValueSchema {
        ::livestore_schema::value_schema::struct_([
            (
                "date",
                <::std::option::Option<
                    ::std::string::String,
                > as ::livestore_schema::SchemaType>::schema(),
            ),
            (
                "level",
                <::std::option::Option<
                    ScannedDependenciesItemLookupsItemReleasesItemLevel,
                > as ::livestore_schema::SchemaType>::schema(),
            ),
            (
                "link",
                <::std::string::String as ::livestore_schema::SchemaType>::schema(),
            ),
            (
                "prerelease",
                <::std::option::Option<bool> as ::livestore_schema::SchemaType>::schema(),
            ),
            ("tag", <::std::string::String as ::livestore_schema::SchemaType>::schema()),
            (
                "upstream_facts",
                <::std::collections::BTreeMap<
                    ::std::string::String,
                    ::std::string::String,
                > as ::livestore_schema::SchemaType>::schema(),
            ),
            ("version", <Version as ::livestore_schema::SchemaType>::schema()),
            ("withdrawn", <bool as ::livestore_schema::SchemaType>::schema()),
        ])
    }
}
impl ::livestore_schema::SchemaType
for ScannedDependenciesItemLookupsItemReleasesItemLevel {
    fn schema() -> ::livestore_schema::ValueSchema {
        ::livestore_schema::value_schema::literals([
            "major",
            "minor",
            "patch",
            "prerelease",
            "undecided",
        ])
    }
}
impl ::livestore_schema::SchemaType for ScannedDependenciesItemPin {
    fn schema() -> ::livestore_schema::ValueSchema {
        ::livestore_schema::value_schema::struct_([
            (
                "unknown",
                <::std::option::Option<
                    ::std::string::String,
                > as ::livestore_schema::SchemaType>::schema(),
            ),
            (
                "version",
                <::std::option::Option<
                    Version,
                > as ::livestore_schema::SchemaType>::schema(),
            ),
        ])
    }
}
impl ::livestore_schema::SchemaType for ScannedDependenciesItemScanned {
    fn schema() -> ::livestore_schema::ValueSchema {
        ::livestore_schema::value_schema::struct_([
            ("complete", <bool as ::livestore_schema::SchemaType>::schema()),
        ])
    }
}
impl ::livestore_schema::SchemaType for ScannedTiersItem {
    fn schema() -> ::livestore_schema::ValueSchema {
        ::livestore_schema::value_schema::struct_([
            ("complete", <bool as ::livestore_schema::SchemaType>::schema()),
            ("name", <Tier as ::livestore_schema::SchemaType>::schema()),
        ])
    }
}
impl ::livestore_schema::SchemaType for Tier {
    fn schema() -> ::livestore_schema::ValueSchema {
        <::std::string::String as ::livestore_schema::SchemaType>::schema()
    }
}
impl ::livestore_schema::SchemaType for Time {
    fn schema() -> ::livestore_schema::ValueSchema {
        <::std::string::String as ::livestore_schema::SchemaType>::schema()
    }
}
impl ::livestore_schema::SchemaType for Version {
    fn schema() -> ::livestore_schema::ValueSchema {
        <::std::string::String as ::livestore_schema::SchemaType>::schema()
    }
}
/// The text of each file of the version, as the schema's folder
/// holds it.
pub const SCHEMA: ::weir_instance::Version<'static> = ::weir_instance::Version {
    number: 1,
    shared: ::std::option::Option::Some(
        "{\n  \"$schema\": \"https://json-schema.org/draft/2020-12/schema\",\n  \"$comment\": \"What version 1's events share: the repository each names, an identity, a version, a time headwater writes, a lookup's name and a person's name.\",\n  \"$defs\": {\n    \"repository\": {\n      \"description\": \"The repository of the drive, as headwater names it: the owner and the name in the address of its clone's `origin` remote, the last two parts of its path without `.git`, lowercased, `<owner>/<name>`.\",\n      \"type\": \"string\",\n      \"pattern\": \"^[^/A-Z]+/[^/A-Z]+$\"\n    },\n    \"identity\": {\n      \"description\": \"A dependency's identity, its Package URL with no version.\",\n      \"type\": \"string\",\n      \"minLength\": 5,\n      \"pattern\": \"^pkg:\"\n    },\n    \"version\": {\n      \"description\": \"A version in the dependency's normal spelling, without a tag's prefix: a release's one identity, whichever tag spells it.\",\n      \"type\": \"string\",\n      \"minLength\": 1\n    },\n    \"time\": {\n      \"description\": \"A time headwater writes, in UTC to the second, so every time it writes orders as text.\",\n      \"type\": \"string\",\n      \"format\": \"date-time\",\n      \"pattern\": \"^[0-9]{4}-[0-9]{2}-[0-9]{2}T[0-9]{2}:[0-9]{2}:[0-9]{2}Z$\"\n    },\n    \"lookup\": {\n      \"description\": \"A lookup, by the name of its profile, as a binding and a report give it.\",\n      \"type\": \"string\",\n      \"pattern\": \"^[a-z][a-z0-9-]*$\"\n    },\n    \"tier\": {\n      \"description\": \"A tier, by the name the tiers declaration gives it.\",\n      \"type\": \"string\",\n      \"minLength\": 1\n    }\n  }\n}\n",
    ),
    files: &[
        (
            "Acknowledged",
            "{\n  \"$schema\": \"https://json-schema.org/draft/2020-12/schema\",\n  \"title\": \"A release acknowledged\",\n  \"description\": \"A person's word on one release of one dependency of a repository, given only by an explicit request: dismissed, skipped until a newer release is listed, or withdrawn, which leaves the release as if no word had been given. The latest word of a release decides.\",\n  \"x-permission\": \"headwater.acknowledge\",\n  \"type\": \"object\",\n  \"additionalProperties\": false,\n  \"required\": [\"repository\", \"identity\", \"version\", \"word\", \"by\", \"at\"],\n  \"properties\": {\n    \"repository\": { \"$ref\": \"shared.schema.json#/$defs/repository\" },\n    \"identity\": { \"$ref\": \"shared.schema.json#/$defs/identity\" },\n    \"version\": {\n      \"description\": \"The release, in the dependency's normal spelling.\",\n      \"$ref\": \"shared.schema.json#/$defs/version\"\n    },\n    \"word\": {\n      \"description\": \"The word given: `dismissed` leaves the release out of every report, `skipped` leaves it out until a newer release that is not withdrawn is listed, and `withdrawn` takes back the word before it.\",\n      \"type\": \"string\",\n      \"enum\": [\"dismissed\", \"skipped\", \"withdrawn\"]\n    },\n    \"by\": {\n      \"description\": \"Who gave it, as the request named them or as git names the asker, recorded as given and never authenticated.\",\n      \"type\": \"string\",\n      \"minLength\": 1\n    },\n    \"at\": {\n      \"description\": \"When it was given.\",\n      \"$ref\": \"shared.schema.json#/$defs/time\"\n    }\n  },\n  \"examples\": [\n    {\n      \"repository\": \"boomdrivedev/headwater\",\n      \"identity\": \"pkg:npm/lodash\",\n      \"version\": \"4.17.21\",\n      \"word\": \"dismissed\",\n      \"by\": \"Ada <ada@example.com>\",\n      \"at\": \"2026-12-10T09:05:00Z\"\n    },\n    {\n      \"repository\": \"boomdrivedev/headwater\",\n      \"identity\": \"pkg:github/boomdrivedev/sluice\",\n      \"version\": \"0.98.0\",\n      \"word\": \"skipped\",\n      \"by\": \"Ada\",\n      \"at\": \"2026-12-10T09:06:00Z\"\n    }\n  ]\n}\n",
        ),
        (
            "Scanned",
            "{\n  \"$schema\": \"https://json-schema.org/draft/2020-12/schema\",\n  \"title\": \"A repository scanned\",\n  \"description\": \"One run's findings of a repository, written once by a run that scanned at least one tier: the repository state read, each tier scanned, and each dependency of the repository state with its pin, its advisories and, where its tier was scanned, each release lookup's answer of the releases at or after its pin, or the lookup's failure. It holds no release's notes and no credential.\",\n  \"x-permission\": \"headwater.scan\",\n  \"type\": \"object\",\n  \"additionalProperties\": false,\n  \"required\": [\n    \"repository\",\n    \"began\",\n    \"commit\",\n    \"uncommitted\",\n    \"headwater\",\n    \"tiers\",\n    \"dependencies\"\n  ],\n  \"properties\": {\n    \"repository\": { \"$ref\": \"shared.schema.json#/$defs/repository\" },\n    \"began\": {\n      \"description\": \"When the run began: the time each of its lookups was asked.\",\n      \"$ref\": \"shared.schema.json#/$defs/time\"\n    },\n    \"commit\": {\n      \"description\": \"The commit the checkout read was at, or null where git names none.\",\n      \"type\": [\"string\", \"null\"],\n      \"minLength\": 1\n    },\n    \"uncommitted\": {\n      \"description\": \"Whether the checkout held changes its commit does not.\",\n      \"type\": \"boolean\"\n    },\n    \"headwater\": {\n      \"description\": \"The tree of the headwater that made the findings: the tree id that its program names.\",\n      \"type\": \"string\",\n      \"minLength\": 1\n    },\n    \"tiers\": {\n      \"description\": \"Each tier the run scanned, by name, and whether every lookup asked about each of its dependencies answered.\",\n      \"type\": \"array\",\n      \"items\": {\n        \"type\": \"object\",\n        \"additionalProperties\": false,\n        \"required\": [\"name\", \"complete\"],\n        \"properties\": {\n          \"name\": { \"$ref\": \"shared.schema.json#/$defs/tier\" },\n          \"complete\": {\n            \"description\": \"Whether the tier's scan is complete.\",\n            \"type\": \"boolean\"\n          }\n        }\n      }\n    },\n    \"dependencies\": {\n      \"description\": \"Each dependency of the repository state, in identity order, whether or not its tier was scanned.\",\n      \"type\": \"array\",\n      \"items\": {\n        \"type\": \"object\",\n        \"additionalProperties\": false,\n        \"required\": [\n          \"identity\",\n          \"labels\",\n          \"tier\",\n          \"pin\",\n          \"unread\",\n          \"scanned\",\n          \"advisories\",\n          \"lookups\"\n        ],\n        \"properties\": {\n          \"identity\": { \"$ref\": \"shared.schema.json#/$defs/identity\" },\n          \"labels\": {\n            \"description\": \"The names its declarations give it for people and recorders, each once.\",\n            \"type\": \"array\",\n            \"items\": { \"type\": \"string\", \"minLength\": 1 }\n          },\n          \"tier\": {\n            \"description\": \"Its tier, or null where two tiers name it alike.\",\n            \"type\": [\"string\", \"null\"],\n            \"minLength\": 1\n          },\n          \"pin\": {\n            \"description\": \"Its pin: the version it is pinned at, or why its pin is unknown.\",\n            \"type\": \"object\",\n            \"additionalProperties\": false,\n            \"properties\": {\n              \"version\": { \"$ref\": \"shared.schema.json#/$defs/version\" },\n              \"unknown\": {\n                \"description\": \"Why its pin is unknown.\",\n                \"type\": \"string\",\n                \"minLength\": 1\n              }\n            }\n          },\n          \"unread\": {\n            \"description\": \"Why it is unread, where it is: two tiers name it alike. Null otherwise.\",\n            \"type\": [\"string\", \"null\"],\n            \"minLength\": 1\n          },\n          \"scanned\": {\n            \"description\": \"Its scan in this run, or null where the run did not ask its release lookups.\",\n            \"type\": [\"object\", \"null\"],\n            \"additionalProperties\": false,\n            \"required\": [\"complete\"],\n            \"properties\": {\n              \"complete\": {\n                \"description\": \"Whether every release lookup and every advisory lookup asked about it answered.\",\n                \"type\": \"boolean\"\n              }\n            }\n          },\n          \"advisories\": {\n            \"description\": \"Each advisory lookup's answer of its pins; none where no advisory lookup knows it or its pin is unknown.\",\n            \"type\": \"array\",\n            \"items\": {\n              \"type\": \"object\",\n              \"additionalProperties\": false,\n              \"required\": [\"lookup\", \"named\", \"unread\"],\n              \"properties\": {\n                \"lookup\": { \"$ref\": \"shared.schema.json#/$defs/lookup\" },\n                \"named\": {\n                  \"description\": \"Each advisory naming one of its pins, as the lookup gave it.\",\n                  \"type\": \"array\",\n                  \"items\": {\n                    \"type\": \"object\",\n                    \"additionalProperties\": false,\n                    \"required\": [\"advisory\", \"aliases\", \"summary\", \"withdrawn\", \"link\", \"pins\"],\n                    \"properties\": {\n                      \"advisory\": {\n                        \"description\": \"The advisory's identity in its database.\",\n                        \"type\": \"string\",\n                        \"minLength\": 1\n                      },\n                      \"aliases\": {\n                        \"description\": \"Its identities in other databases.\",\n                        \"type\": \"array\",\n                        \"items\": { \"type\": \"string\", \"minLength\": 1 }\n                      },\n                      \"summary\": {\n                        \"description\": \"Its summary as written, or null where it gives none.\",\n                        \"type\": [\"string\", \"null\"]\n                      },\n                      \"withdrawn\": {\n                        \"description\": \"When it was withdrawn, as the database spells it, or null where it was not.\",\n                        \"type\": [\"string\", \"null\"],\n                        \"minLength\": 1\n                      },\n                      \"link\": {\n                        \"description\": \"A link to it.\",\n                        \"type\": \"string\",\n                        \"minLength\": 1\n                      },\n                      \"pins\": {\n                        \"description\": \"The dependency's pins it names, in version order.\",\n                        \"type\": \"array\",\n                        \"items\": { \"$ref\": \"shared.schema.json#/$defs/version\" }\n                      }\n                    }\n                  }\n                },\n                \"unread\": {\n                  \"description\": \"Why the lookup's answer is unread, or null where it answered of every pin.\",\n                  \"type\": [\"string\", \"null\"],\n                  \"minLength\": 1\n                }\n              }\n            }\n          },\n          \"lookups\": {\n            \"description\": \"Each release lookup asked of it in this run, in the order asked: its answer or its failure. None where the run did not ask its release lookups.\",\n            \"type\": \"array\",\n            \"items\": {\n              \"type\": \"object\",\n              \"additionalProperties\": false,\n              \"required\": [\"lookup\", \"asked_at\", \"pin\"],\n              \"properties\": {\n                \"lookup\": { \"$ref\": \"shared.schema.json#/$defs/lookup\" },\n                \"asked_at\": {\n                  \"description\": \"When the lookup was asked.\",\n                  \"$ref\": \"shared.schema.json#/$defs/time\"\n                },\n                \"pin\": {\n                  \"description\": \"The pin the lookup was asked at, which its releases' levels are against, or null where the pin was unknown.\",\n                  \"type\": [\"string\", \"null\"],\n                  \"minLength\": 1\n                },\n                \"notes_lookup\": {\n                  \"description\": \"The notes lookup that read the releases' notes in the same answer, or null where none did. The notes are kept on the host that read them, never here.\",\n                  \"type\": [\"string\", \"null\"],\n                  \"pattern\": \"^[a-z][a-z0-9-]*$\"\n                },\n                \"releases\": {\n                  \"description\": \"The releases it listed at or after the pin, the pin's own among them and those whose order against it is undecided; of an unknown pin, its newest release alone. Absent where it failed.\",\n                  \"type\": \"array\",\n                  \"items\": {\n                    \"type\": \"object\",\n                    \"additionalProperties\": false,\n                    \"required\": [\n                      \"version\",\n                      \"tag\",\n                      \"date\",\n                      \"link\",\n                      \"prerelease\",\n                      \"withdrawn\",\n                      \"upstream_facts\"\n                    ],\n                    \"properties\": {\n                      \"version\": { \"$ref\": \"shared.schema.json#/$defs/version\" },\n                      \"tag\": {\n                        \"description\": \"The tag the release is at: its link's name.\",\n                        \"type\": \"string\"\n                      },\n                      \"date\": {\n                        \"description\": \"When it was published, as the lookup spells it, or null where it does not say.\",\n                        \"type\": [\"string\", \"null\"]\n                      },\n                      \"link\": {\n                        \"description\": \"A link to the release.\",\n                        \"type\": \"string\"\n                      },\n                      \"prerelease\": {\n                        \"description\": \"The lookup's own prerelease mark, or null where it gives none.\",\n                        \"type\": [\"boolean\", \"null\"]\n                      },\n                      \"withdrawn\": {\n                        \"description\": \"Whether upstream withdrew it.\",\n                        \"type\": \"boolean\"\n                      },\n                      \"level\": {\n                        \"description\": \"How big a step it is from the pin the lookup was asked at; absent for the pin's own release and of an unknown pin.\",\n                        \"type\": \"string\",\n                        \"enum\": [\"major\", \"minor\", \"patch\", \"prerelease\", \"undecided\"]\n                      },\n                      \"upstream_facts\": {\n                        \"description\": \"The facts upstream states of the release, by name, given apart from headwater's own: each fact's value as its JSON text.\",\n                        \"type\": \"object\",\n                        \"additionalProperties\": { \"type\": \"string\" }\n                      }\n                    }\n                  }\n                },\n                \"failed\": {\n                  \"description\": \"Why the lookup was not reached, where it was not. Absent where it answered.\",\n                  \"type\": \"string\",\n                  \"minLength\": 1\n                }\n              }\n            }\n          }\n        }\n      }\n    }\n  },\n  \"examples\": [\n    {\n      \"repository\": \"boomdrivedev/headwater\",\n      \"began\": \"2026-12-10T09:00:00Z\",\n      \"commit\": \"32e2674f98df252875689f690f09a4d6694b289c\",\n      \"uncommitted\": false,\n      \"headwater\": \"9c1786a960ddfa50f30e8739c1130313336b0c18\",\n      \"tiers\": [{ \"name\": \"favorites\", \"complete\": false }],\n      \"dependencies\": [\n        {\n          \"identity\": \"pkg:npm/lodash\",\n          \"labels\": [],\n          \"tier\": \"favorites\",\n          \"pin\": { \"version\": \"4.17.20\" },\n          \"unread\": null,\n          \"scanned\": { \"complete\": false },\n          \"advisories\": [{ \"lookup\": \"osv\", \"named\": [], \"unread\": null }],\n          \"lookups\": [\n            {\n              \"lookup\": \"npm\",\n              \"asked_at\": \"2026-12-10T09:00:00Z\",\n              \"pin\": \"4.17.20\",\n              \"notes_lookup\": null,\n              \"releases\": [\n                {\n                  \"version\": \"4.17.20\",\n                  \"tag\": \"4.17.20\",\n                  \"date\": \"2020-08-13T17:00:00Z\",\n                  \"link\": \"https://www.npmjs.com/package/lodash/v/4.17.20\",\n                  \"prerelease\": false,\n                  \"withdrawn\": false,\n                  \"upstream_facts\": {}\n                },\n                {\n                  \"version\": \"4.17.21\",\n                  \"tag\": \"4.17.21\",\n                  \"date\": \"2021-02-20T15:42:00Z\",\n                  \"link\": \"https://www.npmjs.com/package/lodash/v/4.17.21\",\n                  \"prerelease\": false,\n                  \"withdrawn\": false,\n                  \"level\": \"patch\",\n                  \"upstream_facts\": {}\n                }\n              ]\n            },\n            {\n              \"lookup\": \"deps-dev\",\n              \"asked_at\": \"2026-12-10T09:00:00Z\",\n              \"pin\": \"4.17.20\",\n              \"failed\": \"HTTP 502\"\n            }\n          ]\n        },\n        {\n          \"identity\": \"pkg:github/boomdrivedev/sluice\",\n          \"labels\": [\"sluice\"],\n          \"tier\": \"default\",\n          \"pin\": { \"version\": \"0.97.0\" },\n          \"unread\": null,\n          \"scanned\": null,\n          \"advisories\": [],\n          \"lookups\": []\n        }\n      ]\n    }\n  ]\n}\n",
        ),
    ],
};
