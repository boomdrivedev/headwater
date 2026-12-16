//! The tiers declaration, `.config/headwater.toml`: each tier's name, its
//! cadence, the identities it names outright or by a prefix and whether it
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
//! is held to timber's `stable` and schemas to its branch `stable`.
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

use crate::identity::Identity;
use crate::reading::Types;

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
    pub cadence: String,
}

impl Default for DefaultTier {
    fn default() -> DefaultTier {
        DefaultTier {
            cadence: default_cadence(),
        }
    }
}

fn default_cadence() -> String {
    DEFAULT_CADENCE.to_string()
}

/// A named set of a repository's dependencies, with a cadence.
#[derive(Clone, Debug, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct TierDeclaration {
    #[serde(default = "default_cadence")]
    pub cadence: String,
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

    /// Whether it names a dependency of the Package URL type `kind`, by its
    /// spelling as `closeness` reads it: an identity of that type, or a
    /// prefix that `pkg:<kind>/` begins, or that begins `pkg:<kind>/`.
    fn names_type(&self, kind: &str) -> bool {
        let start = format!("pkg:{kind}/");
        self.identities()
            .iter()
            .any(|named| Identity::parse(named).is_some_and(|named| named.kind() == kind))
            || self
                .prefixes()
                .iter()
                .any(|prefix| start.starts_with(prefix.as_str()) || prefix.starts_with(&start))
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
            .map(|(name, _, _)| *name)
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
            if length(cadence).is_none() {
                return Err(ConfigError(format!(
                    "the cadence of the tier {tier}, {cadence}, is not a whole number of hours, days or weeks, as 12h, 1d or 2w"
                )));
            }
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

    /// A tier's cadence, the default tier's included.
    pub fn cadence(&self, tier: &str) -> &str {
        self.tiers
            .get(tier)
            .map_or(self.default.cadence.as_str(), |t| t.cadence.as_str())
    }

    /// How long a tier's cadence is, the default tier's included; none
    /// where its spelling is not a cadence, which no file `parse` accepted
    /// gives.
    pub fn cadence_length(&self, tier: &str) -> Option<Duration> {
        length(self.cadence(tier))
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

    /// The dependency channel of `identity`: the channel or branch of the
    /// entry that names it closest, and none where no entry names it.
    pub fn dependency_channel(&self, identity: &Identity) -> Option<DependencyChannel> {
        self.closest(identity).map(|entry| entry.channel())
    }

    /// Whether a `[[timber]]` or `[[git]]` entry names a dependency of one
    /// of `types`: an identity of one of them, or a prefix that such an
    /// identity can begin; for every type, any entry that names an identity
    /// or gives a prefix. `[tiers]` and `[updates] ignore` name no
    /// dependency channel, and none of them is read.
    pub fn names_dependency_of(&self, types: Types) -> bool {
        let mut entries = self
            .timber
            .iter()
            .map(Entry::Timber)
            .chain(self.git.iter().map(Entry::Git));
        match types {
            Types::Every => {
                entries.any(|entry| !entry.identities().is_empty() || !entry.prefixes().is_empty())
            }
            Types::Of(kinds) => {
                entries.any(|entry| kinds.iter().any(|kind| entry.names_type(kind)))
            }
        }
    }

    /// The timber binding that answers for `identity`, where its dependency
    /// channel is a `[[timber]]` entry.
    pub fn timber_for(&self, identity: &Identity) -> Option<&TimberBinding> {
        match self.closest(identity)? {
            Entry::Timber(binding) => Some(binding),
            Entry::Git(_) => None,
        }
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

/// The length a cadence spells: a whole number greater than nought
/// followed by `h` for hours, `d` for days or `w` for weeks; none for any
/// other spelling, or for one too long to count in seconds.
fn length(cadence: &str) -> Option<Duration> {
    let unit = match cadence.chars().last()? {
        'h' => 3_600,
        'd' => 86_400,
        'w' => 604_800,
        _ => return None,
    };
    let count = &cadence[..cadence.len() - 1];
    if count.starts_with('0') || count.is_empty() || !count.bytes().all(|b| b.is_ascii_digit()) {
        return None;
    }
    let seconds = count.parse::<i64>().ok()?.checked_mul(unit)?;
    Some(Duration::seconds(seconds))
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
    fn c7_a_cadence_is_hours_days_or_weeks() {
        let config = Config::parse(
            "[tiers.hourly]\ncadence = \"12h\"\n\n[tiers.favorites]\ncadence = \"1d\"\n\n[tiers.slow]\ncadence = \"2w\"\n",
        )
        .unwrap();
        assert_eq!(config.cadence("hourly"), "12h");
        assert_eq!(config.cadence_length("hourly"), Some(Duration::hours(12)));
        assert_eq!(config.cadence_length("favorites"), Some(Duration::days(1)));
        assert_eq!(config.cadence_length("slow"), Some(Duration::days(14)));
        assert_eq!(config.cadence_length("default"), Some(Duration::days(7)));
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

    /// Each Package URL type a description can declare, alone.
    const TYPES: [&[&str]; 6] = [
        &["github"],
        &["docker"],
        &["cargo"],
        &["npm"],
        &["pypi"],
        &["golang"],
    ];

    /// The types of `TYPES` that an entry of `config` names, each asked
    /// alone.
    fn named(config: &Config) -> Vec<&'static str> {
        TYPES
            .into_iter()
            .filter(|kinds| config.names_dependency_of(Types::Of(kinds)))
            .map(|kinds| kinds[0])
            .collect()
    }

    #[test]
    fn unread_scope_an_identity_names_its_type() {
        let config = Config::parse(
            "[[git]]\nidentities = [\"pkg:github/boomdrivedev/schemas\"]\nbranch = \"stable\"\n",
        )
        .unwrap();
        assert_eq!(named(&config), vec!["github"]);
        assert!(config.names_dependency_of(Types::Of(&["cargo", "github"])));
        let config =
            Config::parse("[[timber]]\nidentities = [\"pkg:cargo/weir\"]\nchannel = \"stable\"\n")
                .unwrap();
        assert_eq!(named(&config), vec!["cargo"]);
    }

    #[test]
    fn unread_scope_a_prefix_names_the_type_it_begins() {
        let config = Config::parse(TEXT).unwrap();
        assert_eq!(named(&config), vec!["github"]);
        assert!(config.names_dependency_of(Types::Of(&["golang", "github"])));
        assert!(!config.names_dependency_of(Types::Of(&["golang", "docker"])));
    }

    #[test]
    fn unread_scope_a_prefix_shorter_than_a_type_names_every_type() {
        let config =
            Config::parse("[[timber]]\nprefixes = [\"pkg:\"]\nchannel = \"stable\"\n").unwrap();
        assert_eq!(named(&config), TYPES.map(|kinds| kinds[0]).to_vec());
        // `pkg:go` begins `pkg:golang/`, and not `pkg:github/`.
        let config =
            Config::parse("[[timber]]\nprefixes = [\"pkg:go\"]\nchannel = \"stable\"\n").unwrap();
        assert_eq!(named(&config), vec!["golang"]);
    }

    #[test]
    fn unread_scope_tiers_and_ignore_name_no_type() {
        let config = Config::parse(
            "[tiers.family]\nprefixes = [\"pkg:github/boomdrivedev/\"]\n\n[tiers.favorites]\nidentities = [\"pkg:cargo/weir\"]\n\n[updates]\nignore = [\"pkg:npm/left-pad\", \"pkg:github/acme/\"]\n",
        )
        .unwrap();
        assert!(named(&config).is_empty());
        assert!(!config.names_dependency_of(Types::Every));
    }

    #[test]
    fn unread_scope_every_is_named_by_any_entry() {
        for text in [
            "[[timber]]\nidentities = [\"pkg:cargo/weir\"]\nchannel = \"stable\"\n",
            "[[git]]\nprefixes = [\"pkg:github/boomdrivedev/\"]\nbranch = \"stable\"\n",
        ] {
            let config = Config::parse(text).unwrap();
            assert!(config.names_dependency_of(Types::Every), "{text}");
        }
    }

    #[test]
    fn unread_scope_no_entry_names_no_type() {
        let config = Config::default();
        assert!(named(&config).is_empty());
        assert!(!config.names_dependency_of(Types::Every));
    }
}
