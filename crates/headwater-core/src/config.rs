//! The tiers declaration, `.config/headwater.toml`: each tier's name, its
//! cadence, a whole number and one unit, `s`, `m`, `h`, `d` or `w`, of an
//! hour or more, the identities it names outright or by a prefix and whether it
//! asks for prereleases, with the default tier's cadence; the binding:
//! the lookups named, release and advisory; and each producer's dependency
//! channel, a `[[timber]]` entry's channel, which the timber lookup alone
//! answers for, or a `[[git]]` entry's branch of the producer's repository
//! on GitHub, which the branch lookup alone answers for; and the identities
//! the repository takes no update of, `[updates] ignore`.
//!
//! ```toml
//! [default]
//! cadence = "7d"
//!
//! [tiers.family]
//! cadence = "1d"
//! prefixes = ["pkg:github/boomdrivedev/"]
//! prereleases = false
//!
//! [binding]
//! release_lookups = ["github-releases", "timber"]
//! advisory_lookups = ["osv"]
//!
//! [[timber]]
//! prefixes = ["pkg:github/boomdrivedev/"]
//! channel = "stable"
//!
//! [[git]]
//! identities = ["pkg:github/boomdrivedev/schemas"]
//! branch = "stable"
//!
//! [updates]
//! ignore = ["pkg:npm/left-pad", "pkg:github/acme/"]
//! ```
//!
//! An identity's dependency channel is the entry of either kind that names
//! it outright, else the one whose prefix of it is longest: above, sluice
//! is held to timber's `stable` and schemas to its branch `stable`. An
//! entry may hold `commit`, `fix`, `feat` or `chore`: the type of the
//! commit that moves a pin of an identity whose channel it is, `chore`
//! where it holds none.
//!
//! An `ignore` entry that is a Package URL without a version names that
//! identity outright, and one ending in `/` names each identity it begins:
//! above, the repository takes no update of left-pad or of any of acme's
//! repositories, and a scan still reports each of their releases.
//!
//! A repository with no such file has the default tier alone, with a
//! cadence of seven days, and binds every profile: each description that
//! recognises a file it tracks, and every release lookup.

use std::collections::{BTreeMap, BTreeSet};
use std::fmt;

use serde::{Deserialize, Serialize};
use time::Duration;
use weir_duration::{parse_duration, DurationOptions};

use crate::identity::Identity;

/// Where the file stands in a repository state.
pub const PATH: &str = ".config/headwater.toml";

/// The release lookups a binding names, by their profiles' names.
pub const RELEASE_LOOKUPS: [&str; 9] = [
    "timber",
    "branch",
    "github-releases",
    "npm",
    "go",
    "mise",
    "python-index",
    "cargo-index",
    "deps-dev",
];

/// The default tier's name and cadence where the file sets none.
pub const DEFAULT_TIER: &str = "default";
pub const DEFAULT_CADENCE: &str = "7d";

/// What a cadence takes: an hour or more, since a finer one asks a source
/// again for nothing.
const CADENCE: DurationOptions = DurationOptions::new().min(std::time::Duration::from_secs(3600));

#[derive(Clone, Debug, Default, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Config {
    #[serde(default)]
    pub default: DefaultTier,
    #[serde(default)]
    pub tiers: BTreeMap<String, TierDeclaration>,
    #[serde(default)]
    pub binding: Binding,
    #[serde(default)]
    pub timber: Vec<TimberBinding>,
    #[serde(default)]
    pub git: Vec<GitBinding>,
    #[serde(default)]
    pub updates: Updates,
    /// The settings that are asked for the dependency channel of an
    /// identity that no entry here names; no file sets it.
    #[serde(skip)]
    fallback: Option<Box<Config>>,
    /// The dependency descriptions that the file itself names, where a
    /// fallback joined its own to them.
    #[serde(skip)]
    own_descriptions: Option<Vec<String>>,
}

/// The identities the repository takes no update of, each a Package URL
/// without a version, which names one outright, or a prefix ending in `/`,
/// which names each identity it begins.
#[derive(Clone, Debug, Default, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Updates {
    #[serde(default)]
    pub ignore: Vec<String>,
}

impl Updates {
    /// Whether an entry names `identity`: one that `Identity::parse` spells
    /// as it, or a prefix it begins with.
    fn names(&self, identity: &Identity) -> bool {
        let spelled = identity.to_string();
        self.ignore.iter().any(|entry| {
            if entry.ends_with('/') {
                spelled.starts_with(entry.as_str())
            } else {
                Identity::parse(entry).is_some_and(|named| named == *identity)
            }
        })
    }
}

/// Whether `entry` is a prefix an `ignore` entry may give: `pkg:`, then a
/// type of letters, digits, `.`, `+` and `-`, then `/`, ending in `/`.
fn is_ignore_prefix(entry: &str) -> bool {
    let Some(rest) = entry.strip_prefix("pkg:") else {
        return false;
    };
    let Some((kind, _)) = rest.split_once('/') else {
        return false;
    };
    entry.ends_with('/')
        && !kind.is_empty()
        && kind
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || matches!(c, '.' | '+' | '-'))
}

#[derive(Clone, Debug, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct DefaultTier {
    #[serde(default = "default_cadence")]
    pub cadence: Cadence,
}

impl Default for DefaultTier {
    fn default() -> DefaultTier {
        DefaultTier {
            cadence: default_cadence(),
        }
    }
}

fn default_cadence() -> Cadence {
    Cadence::Text(DEFAULT_CADENCE.to_string())
}

/// A cadence as the file writes it, of whatever type, so that
/// [`Config::parse`], which knows the tier, words each refusal. A file it
/// accepts holds texts alone.
#[derive(Clone, Debug, PartialEq, Deserialize)]
#[serde(untagged)]
pub enum Cadence {
    Text(String),
    Number(i64),
    Other(serde::de::IgnoredAny),
}

impl Eq for Cadence {}

impl Cadence {
    /// The length of time it spells, or what is wrong with it and what to
    /// write in its place.
    fn length(&self) -> Result<Duration, String> {
        let refused = match self {
            Cadence::Text(text) => match parse_duration(text, &CADENCE) {
                Ok(length) => {
                    return Duration::try_from(length).map_err(|error| format!("`{text}`: {error}"))
                }
                Err(refused) => refused.to_string(),
            },
            // An integer is no length, whatever weir reads of its digits.
            Cadence::Number(number) => match parse_duration(&number.to_string(), &CADENCE) {
                Ok(_) => format!("`{number}` has no unit"),
                Err(refused) => format!("{refused}, in quotes"),
            },
            Cadence::Other(_) => "is not a length of time: write a whole number and one unit in \
                                  quotes, such as `\"1d\"`"
                .to_string(),
        };
        Err(refused)
    }
}

/// The table of the tier `name`, as the file writes its header.
fn table_of(name: &str) -> String {
    let bare = !name.is_empty()
        && name
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || matches!(c, '-' | '_'));
    match name {
        DEFAULT_TIER => format!("[{DEFAULT_TIER}]"),
        _ if bare => format!("[tiers.{name}]"),
        _ => format!("[tiers.{}]", serde_json::Value::from(name)),
    }
}

/// A named set of a repository's dependencies, with a cadence.
#[derive(Clone, Debug, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct TierDeclaration {
    #[serde(default = "default_cadence")]
    pub cadence: Cadence,
    #[serde(default)]
    pub identities: Vec<String>,
    #[serde(default)]
    pub prefixes: Vec<String>,
    #[serde(default)]
    pub prereleases: bool,
}

/// The profiles named for each seam, each by a name its seam defines; a
/// seam left out binds every profile of it, each dependency description
/// that recognises a file the checkout tracks, and one that names none
/// binds none.
#[derive(Clone, Debug, Default, PartialEq, Eq, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct Binding {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub dependency_descriptions: Option<Vec<String>>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub release_lookups: Option<Vec<String>>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub advisory_lookups: Option<Vec<String>>,
}

/// The type of the commit that moves a pin, as Conventional Commits spells
/// it: `chore`, unless the entry of the pin's dependency channel says that
/// the move is a fix or a feature of what the repository itself releases.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Deserialize, Serialize)]
#[serde(rename_all = "kebab-case")]
pub enum CommitType {
    Fix,
    Feat,
    #[default]
    Chore,
}

impl fmt::Display for CommitType {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            CommitType::Fix => "fix",
            CommitType::Feat => "feat",
            CommitType::Chore => "chore",
        })
    }
}

/// Identities the timber lookup answers for, outright or by a prefix, and
/// the channel it reads for them; no other release lookup answers for
/// them. `component` names the component of the publishing repository
/// where it publishes more than one.
#[derive(Clone, Debug, PartialEq, Eq, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct TimberBinding {
    #[serde(default)]
    pub identities: Vec<String>,
    #[serde(default)]
    pub prefixes: Vec<String>,
    pub channel: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub component: Option<String>,
    /// The type of the commit that moves a pin of one of them.
    #[serde(default)]
    pub commit: CommitType,
}

/// Identities whose dependency channel is a branch of their repository on
/// GitHub, outright or by a prefix, with the branch; no release lookup
/// answers for them.
#[derive(Clone, Debug, PartialEq, Eq, Deserialize, Serialize)]
#[serde(try_from = "GitEntry")]
pub struct GitBinding {
    pub identities: Vec<String>,
    pub prefixes: Vec<String>,
    pub branch: String,
    /// The type of the commit that moves a pin of one of them.
    pub commit: CommitType,
}

/// A `[[git]]` entry as the file spells it, before its `branch` is found.
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct GitEntry {
    #[serde(default)]
    identities: Vec<String>,
    #[serde(default)]
    prefixes: Vec<String>,
    branch: Option<String>,
    #[serde(default)]
    commit: CommitType,
}

impl TryFrom<GitEntry> for GitBinding {
    type Error = String;

    fn try_from(entry: GitEntry) -> Result<GitBinding, String> {
        let Some(branch) = entry.branch else {
            let named: Vec<&str> = entry
                .identities
                .iter()
                .chain(&entry.prefixes)
                .map(String::as_str)
                .collect();
            return Err(format!(
                "the [[git]] entry that names {} gives no branch",
                if named.is_empty() {
                    "nothing".to_string()
                } else {
                    named.join(", ")
                }
            ));
        };
        Ok(GitBinding {
            identities: entry.identities,
            prefixes: entry.prefixes,
            branch,
            commit: entry.commit,
        })
    }
}

/// The channel of a producer from which a consumer takes each pin of it:
/// a timber channel, of the component where the repository publishes more
/// than one, or a branch of the producer's repository.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Serialize)]
#[serde(tag = "kind", rename_all = "kebab-case")]
pub enum DependencyChannel {
    Timber {
        channel: String,
        #[serde(skip_serializing_if = "Option::is_none")]
        component: Option<String>,
    },
    Git {
        branch: String,
    },
}

impl fmt::Display for DependencyChannel {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            DependencyChannel::Timber {
                channel,
                component: None,
            } => write!(f, "timber {channel}"),
            DependencyChannel::Timber {
                channel,
                component: Some(component),
            } => write!(f, "timber {channel} of {component}"),
            DependencyChannel::Git { branch } => write!(f, "branch {branch}"),
        }
    }
}

/// An entry of either kind that names an identity.
#[derive(Clone, Copy, Debug)]
enum Entry<'a> {
    Timber(&'a TimberBinding),
    Git(&'a GitBinding),
}

impl Entry<'_> {
    fn identities(&self) -> &[String] {
        match self {
            Entry::Timber(t) => &t.identities,
            Entry::Git(g) => &g.identities,
        }
    }

    fn prefixes(&self) -> &[String] {
        match self {
            Entry::Timber(t) => &t.prefixes,
            Entry::Git(g) => &g.prefixes,
        }
    }

    /// How closely it names `identity`: outright beats any prefix, and a
    /// longer prefix a shorter one.
    fn closeness(&self, identity: &str) -> Option<Closeness> {
        if self.identities().iter().any(|named| named == identity) {
            return Some(Closeness::Outright);
        }
        self.prefixes()
            .iter()
            .filter(|prefix| identity.starts_with(prefix.as_str()))
            .map(|prefix| Closeness::Prefix(prefix.len()))
            .max()
    }

    fn channel(&self) -> DependencyChannel {
        match self {
            Entry::Timber(t) => DependencyChannel::Timber {
                channel: t.channel.clone(),
                component: t.component.clone(),
            },
            Entry::Git(g) => DependencyChannel::Git {
                branch: g.branch.clone(),
            },
        }
    }
}

/// How closely an entry of a dependency channel names an identity.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
enum Closeness {
    Prefix(usize),
    Outright,
}

/// The file refused, with why.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ConfigError(pub String);

impl fmt::Display for ConfigError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{PATH}: {}", self.0)
    }
}

impl std::error::Error for ConfigError {}

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
enum Naming {
    Prefix,
    Outright,
}

fn naming(identities: &[String], prefixes: &[String], identity: &str) -> Option<Naming> {
    if identities.iter().any(|named| named == identity) {
        Some(Naming::Outright)
    } else if prefixes
        .iter()
        .any(|prefix| identity.starts_with(prefix.as_str()))
    {
        Some(Naming::Prefix)
    } else {
        None
    }
}

/// A dependency's tier, or the tiers that name it alike, which headwater
/// never chooses between.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Placed {
    Tier { name: String, prereleases: bool },
    NamedAlike(Vec<String>),
}

impl Config {
    /// The file's text read, or why it is refused. Every identity it names
    /// must be a Package URL, and every profile its binding names one of
    /// its seam's.
    pub fn parse(text: &str) -> Result<Config, ConfigError> {
        let config: Config =
            toml::from_str(text).map_err(|e| ConfigError(e.message().to_string()))?;
        let descriptions: Vec<&str> = crate::reading::DESCRIPTIONS
            .iter()
            .map(|(name, _)| *name)
            .collect();
        let seams = [
            (
                "dependency descriptions",
                &config.binding.dependency_descriptions,
                descriptions.as_slice(),
            ),
            (
                "release lookups",
                &config.binding.release_lookups,
                RELEASE_LOOKUPS.as_slice(),
            ),
        ];
        for (seam, named, known) in seams {
            if let Some(name) = named
                .iter()
                .flatten()
                .find(|name| !known.contains(&name.as_str()))
            {
                return Err(ConfigError(format!(
                    "the binding names {name} among its {seam}, and none is so named: {}",
                    known.join(", ")
                )));
            }
        }
        if config.tiers.contains_key(DEFAULT_TIER) {
            return Err(ConfigError(format!(
                "a tier may not be named {DEFAULT_TIER}: [default] sets its cadence"
            )));
        }
        let cadences = std::iter::once((DEFAULT_TIER, &config.default.cadence)).chain(
            config
                .tiers
                .iter()
                .map(|(name, tier)| (name.as_str(), &tier.cadence)),
        );
        for (tier, cadence) in cadences {
            cadence
                .length()
                .map_err(|why| ConfigError(format!("{} cadence: {why}", table_of(tier))))?;
        }
        let named = config
            .tiers
            .values()
            .flat_map(|tier| tier.identities.iter())
            .chain(config.timber.iter().flat_map(|t| t.identities.iter()))
            .chain(config.git.iter().flat_map(|g| g.identities.iter()));
        for identity in named {
            if Identity::parse(identity).is_none() {
                return Err(ConfigError(format!(
                    "{identity} is not a Package URL without a version"
                )));
            }
        }
        if let Some(entry) = config.updates.ignore.iter().find(|entry| {
            if entry.ends_with('/') {
                !is_ignore_prefix(entry)
            } else {
                Identity::parse(entry).is_none()
            }
        }) {
            return Err(ConfigError(format!(
                "the [updates] ignore entry {entry} is neither a Package URL without a version nor a prefix ending in /"
            )));
        }
        config.refuse_two_entries_alike()?;
        Ok(config)
    }

    /// Refuses a file in which two `[[timber]]` or `[[git]]` entries name
    /// one identity outright or give one prefix, so that at most one entry
    /// names an identity closest.
    fn refuse_two_entries_alike(&self) -> Result<(), ConfigError> {
        let entries: Vec<Entry<'_>> = self
            .timber
            .iter()
            .map(Entry::Timber)
            .chain(self.git.iter().map(Entry::Git))
            .collect();
        for (how, prefixes) in [("name", false), ("give the prefix", true)] {
            let mut seen = BTreeSet::new();
            for entry in &entries {
                let names = if prefixes {
                    entry.prefixes()
                } else {
                    entry.identities()
                };
                let named: BTreeSet<&String> = names.iter().collect();
                if let Some(twice) = named.into_iter().find(|name| !seen.insert(*name)) {
                    return Err(ConfigError(format!(
                        "two [[timber]] or [[git]] entries {how} {twice}, and a dependency takes its pins from one channel"
                    )));
                }
            }
        }
        Ok(())
    }

    /// The tier that names `identity`: one naming it outright before one
    /// naming it by a prefix, and the default tier where none names it.
    /// Two that name it alike are both given, and headwater chooses
    /// neither.
    pub fn place(&self, identity: &Identity) -> Placed {
        let identity = identity.to_string();
        let named: Vec<(Naming, &String, &TierDeclaration)> = self
            .tiers
            .iter()
            .filter_map(|(name, tier)| {
                naming(&tier.identities, &tier.prefixes, &identity).map(|n| (n, name, tier))
            })
            .collect();
        let Some(closest) = named.iter().map(|(n, _, _)| *n).max() else {
            return Placed::Tier {
                name: DEFAULT_TIER.to_string(),
                prereleases: false,
            };
        };
        let alike: Vec<&(Naming, &String, &TierDeclaration)> =
            named.iter().filter(|(n, _, _)| *n == closest).collect();
        match alike.as_slice() {
            [(_, name, tier)] => Placed::Tier {
                name: (*name).clone(),
                prereleases: tier.prereleases,
            },
            several => {
                Placed::NamedAlike(several.iter().map(|(_, name, _)| (*name).clone()).collect())
            }
        }
    }

    fn cadence_of(&self, tier: &str) -> &Cadence {
        self.tiers
            .get(tier)
            .map_or(&self.default.cadence, |t| &t.cadence)
    }

    /// A tier's cadence as the file spells it, the default tier's included;
    /// empty where it is no text, which no file `parse` accepted gives.
    pub fn cadence(&self, tier: &str) -> &str {
        match self.cadence_of(tier) {
            Cadence::Text(text) => text,
            Cadence::Number(_) | Cadence::Other(_) => "",
        }
    }

    /// How long a tier's cadence is, the default tier's included; none
    /// where its spelling is not a cadence, which no file `parse` accepted
    /// gives.
    pub fn cadence_length(&self, tier: &str) -> Option<Duration> {
        self.cadence_of(tier).length().ok()
    }

    /// The `[[timber]]` or `[[git]]` entry that names `identity` closest:
    /// outright, else by its longest prefix. `parse` refuses a file in
    /// which two entries name one identity outright or give one prefix, so
    /// no two are closest alike.
    fn closest(&self, identity: &Identity) -> Option<Entry<'_>> {
        let identity = identity.to_string();
        self.timber
            .iter()
            .map(Entry::Timber)
            .chain(self.git.iter().map(Entry::Git))
            .filter_map(|entry| entry.closeness(&identity).map(|c| (c, entry)))
            .max_by_key(|(c, _)| *c)
            .map(|(_, entry)| entry)
    }

    /// These settings with `base` as their fallback, for a check with
    /// `--base`: `base` names the dependency channel, and the component, of
    /// each identity that no entry here names, and each dependency
    /// description that either binds is bound.
    #[must_use]
    pub fn with_fallback(mut self, base: Config) -> Config {
        let own = self.binding.dependency_descriptions.take();
        // One that names none binds each that recognises a file, so the two
        // together do.
        self.binding.dependency_descriptions = own
            .clone()
            .zip(base.binding.dependency_descriptions.clone())
            .map(|(mut named, bases)| {
                for name in bases {
                    if !named.contains(&name) {
                        named.push(name);
                    }
                }
                named
            });
        self.own_descriptions = own;
        self.fallback = Some(Box::new(base));
        self
    }

    /// The dependency descriptions that these settings themselves name,
    /// whatever their fallback binds; none where they leave them out, which
    /// binds each that recognises a file.
    pub fn own_descriptions(&self) -> Option<&[String]> {
        match self.fallback {
            Some(_) => self.own_descriptions.as_deref(),
            None => self.binding.dependency_descriptions.as_deref(),
        }
    }

    /// The entry that names `identity` closest, else its fallback's.
    fn effective(&self, identity: &Identity) -> Option<Entry<'_>> {
        self.closest(identity)
            .or_else(|| self.fallback.as_ref()?.effective(identity))
    }

    /// The dependency channel of `identity`: the channel or branch of the
    /// entry that names it closest, else the fallback's, and none where no
    /// entry names it.
    pub fn dependency_channel(&self, identity: &Identity) -> Option<DependencyChannel> {
        self.effective(identity).map(|entry| entry.channel())
    }

    /// The dependency channel that an entry of these settings themselves
    /// names for `identity`, whatever their fallback names.
    pub fn own_dependency_channel(&self, identity: &Identity) -> Option<DependencyChannel> {
        self.closest(identity).map(|entry| entry.channel())
    }

    /// The type of the commit that moves a pin of `identity`: the one the
    /// entry that names it closest gives, and `chore` where none names it.
    pub fn commit_type(&self, identity: &Identity) -> CommitType {
        match self.closest(identity) {
            Some(Entry::Timber(binding)) => binding.commit,
            Some(Entry::Git(binding)) => binding.commit,
            None => CommitType::default(),
        }
    }

    /// The timber binding that answers for `identity`, where its dependency
    /// channel is a `[[timber]]` entry, the fallback's where no entry of
    /// either kind here names it.
    pub fn timber_for(&self, identity: &Identity) -> Option<&TimberBinding> {
        match self.effective(identity)? {
            Entry::Timber(binding) => Some(binding),
            Entry::Git(_) => None,
        }
    }

    /// Each bolt's channel that a `[[timber]]` entry of the file itself
    /// names, one whose name begins with `alpha/`, with what it is named
    /// for: the entry's identities, then its prefixes.
    pub fn bolt_channels(&self) -> Vec<(&str, Vec<&str>)> {
        self.timber
            .iter()
            .filter(|entry| entry.channel.starts_with("alpha/"))
            .map(|entry| {
                let of = entry.identities.iter().chain(&entry.prefixes);
                (entry.channel.as_str(), of.map(String::as_str).collect())
            })
            .collect()
    }

    /// Whether `[updates] ignore` names `identity`, outright or by a prefix
    /// it begins with, so that the repository takes no update of it.
    pub fn ignores(&self, identity: &Identity) -> bool {
        self.updates.names(identity)
    }

    /// Whether the binding names `lookup` for the release lookups, or
    /// leaves them out, which binds every one; a list that names none
    /// binds none.
    pub fn binds_release_lookup(&self, lookup: &str) -> bool {
        self.binding
            .release_lookups
            .as_ref()
            .is_none_or(|named| named.iter().any(|n| n == lookup))
    }

    /// Whether the binding names `lookup` for the advisory lookups, or
    /// names none, which binds every advisory lookup that knows one of the
    /// repository's identities; an empty list binds none.
    pub fn binds_advisory_lookup(&self, lookup: &str) -> bool {
        self.binding
            .advisory_lookups
            .as_ref()
            .is_none_or(|named| named.iter().any(|n| n == lookup))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const TEXT: &str = r#"
[default]
cadence = "14d"

[tiers.family]
cadence = "1d"
prefixes = ["pkg:github/boomdrivedev/"]

[tiers.favorites]
identities = ["pkg:github/boomdrivedev/sluice"]
prereleases = true

[tiers.twin]
identities = ["pkg:github/max-sixty/worktrunk"]

[tiers.other-twin]
identities = ["pkg:github/max-sixty/worktrunk"]

[[timber]]
prefixes = ["pkg:github/boomdrivedev/"]
channel = "stable"
"#;

    /// A binding that leaves its release lookups out binds `branch` beside
    /// every other, and one that names `branch` is read.
    #[test]
    fn branch_pin_release_lookups_left_out_bind_branch() {
        let config = Config::parse("[default]\ncadence = \"7d\"\n").unwrap();
        assert!(config.binding.release_lookups.is_none());
        for lookup in RELEASE_LOOKUPS {
            assert!(config.binds_release_lookup(lookup), "{lookup}");
        }
        assert!(RELEASE_LOOKUPS.contains(&"branch"));
        let named = Config::parse("[binding]\nrelease_lookups = [\"branch\"]\n").unwrap();
        assert!(named.binds_release_lookup("branch"));
        assert!(!named.binds_release_lookup("github-releases"));
    }

    #[test]
    fn fifty_seven_outright_beats_a_prefix() {
        let config = Config::parse(TEXT).unwrap();
        let place = |id: &str| config.place(&Identity::parse(id).unwrap());
        assert_eq!(
            place("pkg:github/boomdrivedev/sluice"),
            Placed::Tier {
                name: "favorites".into(),
                prereleases: true
            }
        );
        assert_eq!(
            place("pkg:github/boomdrivedev/flume"),
            Placed::Tier {
                name: "family".into(),
                prereleases: false
            }
        );
        assert_eq!(
            place("pkg:github/nixos/nixpkgs"),
            Placed::Tier {
                name: "default".into(),
                prereleases: false
            }
        );
        assert_eq!(config.cadence("default"), "14d");
    }

    #[test]
    fn fifty_seven_two_tiers_alike_are_both_named() {
        let config = Config::parse(TEXT).unwrap();
        assert_eq!(
            config.place(&Identity::github("max-sixty", "worktrunk")),
            Placed::NamedAlike(vec!["other-twin".into(), "twin".into()])
        );
    }

    #[test]
    fn c7_a_cadence_is_a_whole_number_and_one_unit() {
        let config = Config::parse(
            "[tiers.hourly]\ncadence = \"12h\"\n\n[tiers.favorites]\ncadence = \"1d\"\n\n[tiers.slow]\ncadence = \"2w\"\n\n[tiers.minutes]\ncadence = \"90m\"\n\n[tiers.seconds]\ncadence = \"3600s\"\n",
        )
        .unwrap();
        assert_eq!(
            config.cadence_length("minutes"),
            Some(Duration::minutes(90))
        );
        assert_eq!(config.cadence_length("seconds"), Some(Duration::hours(1)));
        assert_eq!(config.cadence("hourly"), "12h");
        assert_eq!(config.cadence_length("hourly"), Some(Duration::hours(12)));
        assert_eq!(config.cadence_length("favorites"), Some(Duration::days(1)));
        assert_eq!(config.cadence_length("slow"), Some(Duration::days(14)));
        assert_eq!(config.cadence_length("default"), Some(Duration::days(7)));
    }

    #[test]
    fn c7_a_refusal_quotes_a_tiers_name_as_the_file_does() {
        let refused = Config::parse("[tiers.\"my tools\"]\ncadence = \"0d\"\n").unwrap_err();
        let refused = refused.to_string();
        assert!(
            refused.contains("[tiers.\"my tools\"] cadence: `0d` is under the least time, `1h`"),
            "{refused}"
        );
    }

    #[test]
    fn c7_the_timber_binding_names_its_channel() {
        let config = Config::parse(TEXT).unwrap();
        let binding = config
            .timber_for(&Identity::github("boomdrivedev", "crew"))
            .unwrap();
        assert_eq!(binding.channel, "stable");
        assert!(config
            .timber_for(&Identity::github("max-sixty", "worktrunk"))
            .is_none());
        assert!(config.binds_release_lookup("github-releases"));
    }

    #[test]
    fn dependency_channel_a_branch_outright_beats_a_timber_prefix() {
        let config = Config::parse(
            "[[timber]]\nprefixes = [\"pkg:github/boomdrivedev/\"]\nchannel = \"stable\"\n\n[[git]]\nidentities = [\"pkg:github/boomdrivedev/schemas\"]\nbranch = \"stable\"\n",
        )
        .unwrap();
        let schemas = Identity::github("boomdrivedev", "schemas");
        assert_eq!(
            config.dependency_channel(&schemas),
            Some(DependencyChannel::Git {
                branch: "stable".into()
            })
        );
        assert!(config.timber_for(&schemas).is_none());
        let flume = Identity::github("boomdrivedev", "flume");
        assert_eq!(
            config.dependency_channel(&flume),
            Some(DependencyChannel::Timber {
                channel: "stable".into(),
                component: None
            })
        );
        assert_eq!(config.timber_for(&flume).unwrap().channel, "stable");
        let lodash = Identity::parse("pkg:npm/lodash").unwrap();
        assert_eq!(config.dependency_channel(&lodash), None);
    }

    #[test]
    fn dependency_channel_the_longer_prefix_wins() {
        let config = Config::parse(
            "[[timber]]\nprefixes = [\"pkg:github/boomdrivedev/\"]\nchannel = \"stable\"\n\n[[timber]]\nprefixes = [\"pkg:github/boomdrivedev/crew\"]\nchannel = \"beta\"\n",
        )
        .unwrap();
        let channel = |name: &str| {
            config
                .dependency_channel(&Identity::github("boomdrivedev", name))
                .unwrap()
        };
        assert_eq!(
            channel("crew"),
            DependencyChannel::Timber {
                channel: "beta".into(),
                component: None
            }
        );
        assert_eq!(
            channel("flume"),
            DependencyChannel::Timber {
                channel: "stable".into(),
                component: None
            }
        );
    }

    #[test]
    fn c7_the_binding_names_the_advisory_lookups() {
        // No advisory lookups named: every advisory lookup is bound.
        let config = Config::parse(TEXT).unwrap();
        assert_eq!(config.binding.advisory_lookups, None);
        assert!(config.binds_advisory_lookup("osv"));

        // An empty list: none is.
        let config = Config::parse("[binding]\nadvisory_lookups = []\n").unwrap();
        assert_eq!(config.binding.advisory_lookups, Some(vec![]));
        assert!(!config.binds_advisory_lookup("osv"));

        let config = Config::parse("[binding]\nadvisory_lookups = [\"osv\"]\n").unwrap();
        assert!(config.binds_advisory_lookup("osv"));
        assert!(!config.binds_advisory_lookup("another"));
    }

    #[test]
    fn takes_ignore_names_one_package_outright() {
        let config = Config::parse("[updates]\nignore = [\"pkg:npm/left-pad\"]\n").unwrap();
        let ignores = |id: &str| config.ignores(&Identity::parse(id).unwrap());
        assert!(ignores("pkg:npm/left-pad"));
        assert!(!ignores("pkg:npm/left-pad-plus"));
        assert!(!ignores("pkg:npm/lodash"));
    }

    #[test]
    fn takes_ignore_names_a_prefix() {
        let config = Config::parse("[updates]\nignore = [\"pkg:github/acme/\"]\n").unwrap();
        assert!(config.ignores(&Identity::github("acme", "ui")));
        assert!(config.ignores(&Identity::github("acme", "infra")));
        assert!(!config.ignores(&Identity::github("acmecorp", "ui")));
    }

    #[test]
    fn takes_no_updates_table_takes_every_identity() {
        let config = Config::parse(TEXT).unwrap();
        assert_eq!(config.updates, Updates::default());
        for id in [
            "pkg:npm/left-pad",
            "pkg:github/acme/ui",
            "pkg:github/boomdrivedev/sluice",
        ] {
            assert!(!config.ignores(&Identity::parse(id).unwrap()), "{id}");
        }
    }

    /// The settings `own` with `base` as their fallback.
    fn falling_back(own: &str, base: &str) -> Config {
        Config::parse(own)
            .unwrap()
            .with_fallback(Config::parse(base).unwrap())
    }

    fn on_timber(channel: &str) -> Option<DependencyChannel> {
        Some(DependencyChannel::Timber {
            channel: channel.into(),
            component: None,
        })
    }

    const FLUME_ON_BETA: &str =
        "[[timber]]\nidentities = [\"pkg:github/boomdrivedev/flume\"]\nchannel = \"beta\"\n";

    #[test]
    fn fallback_names_only_what_the_file_does_not() {
        let config = falling_back(
            "[[timber]]\nidentities = [\"pkg:github/boomdrivedev/sluice\"]\nchannel = \"stable\"\n",
            "[[timber]]\nprefixes = [\"pkg:github/boomdrivedev/\"]\nchannel = \"beta\"\n",
        );
        let sluice = Identity::github("boomdrivedev", "sluice");
        let flume = Identity::github("boomdrivedev", "flume");
        assert_eq!(config.dependency_channel(&sluice), on_timber("stable"));
        assert_eq!(config.dependency_channel(&flume), on_timber("beta"));
        assert_eq!(config.own_dependency_channel(&flume), None);
        assert_eq!(
            config.dependency_channel(&Identity::github("acme", "ui")),
            None
        );
    }

    /// The base names flume outright, and the file by a prefix of either
    /// kind, which is less close and still the file's own.
    #[test]
    fn fallback_is_not_asked_where_a_prefix_names_it() {
        let flume = Identity::github("boomdrivedev", "flume");
        let config = falling_back(TEXT, FLUME_ON_BETA);
        assert_eq!(config.dependency_channel(&flume), on_timber("stable"));
        let config = falling_back(
            "[[git]]\nprefixes = [\"pkg:github/boomdrivedev/\"]\nbranch = \"main\"\n",
            FLUME_ON_BETA,
        );
        assert_eq!(
            config.dependency_channel(&flume),
            Some(DependencyChannel::Git {
                branch: "main".into()
            })
        );
        assert!(config.timber_for(&flume).is_none());
    }

    #[test]
    fn fallback_gives_the_component() {
        let config = falling_back(
            "",
            "[[timber]]\nidentities = [\"pkg:github/acme/tools\"]\nchannel = \"stable\"\ncomponent = \"cli\"\n",
        );
        let binding = config.timber_for(&Identity::github("acme", "tools"));
        assert_eq!(binding.unwrap().component.as_deref(), Some("cli"));
    }

    #[test]
    fn fallback_joins_the_descriptions() {
        let cargo = "[binding]\ndependency_descriptions = [\"cargo\"]\n";
        let both = "[binding]\ndependency_descriptions = [\"nix-flake\", \"cargo\"]\n";
        let joined = |own, base| falling_back(own, base).binding.dependency_descriptions;
        assert_eq!(
            joined(cargo, both),
            Some(vec!["cargo".to_string(), "nix-flake".to_string()])
        );
        // One that names none binds each that recognises a file.
        assert_eq!(joined(cargo, ""), None);
        assert_eq!(joined("", cargo), None);
    }
}
