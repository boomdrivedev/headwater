//! The tiers declaration, `.config/headwater.toml`: each tier's name, its
//! cadence, the identities it names outright or by a prefix and whether it
//! asks for prereleases, with the default tier's cadence; and the binding:
//! the lookups named, release and advisory, and the identities the timber
//! lookup answers for, each with the channel it reads.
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
//! identities = ["pkg:github/boomdrivedev/sluice"]
//! channel = "stable"
//! ```
//!
//! A repository with no such file has the default tier alone, with a
//! cadence of seven days, and binds every profile: each description that
//! recognises a file it tracks, and every release lookup.

use std::collections::BTreeMap;
use std::fmt;

use serde::{Deserialize, Serialize};
use time::Duration;

use crate::identity::Identity;

/// Where the file stands in a repository state.
pub const PATH: &str = ".config/headwater.toml";

/// The release lookups a binding names, by their profiles' names.
pub const RELEASE_LOOKUPS: [&str; 8] = [
    "timber",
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

impl TimberBinding {
    /// How closely it names `identity`: outright beats a prefix.
    fn names(&self, identity: &str) -> Option<Naming> {
        naming(&self.identities, &self.prefixes, identity)
    }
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
            .chain(config.timber.iter().flat_map(|t| t.identities.iter()));
        for identity in named {
            if Identity::parse(identity).is_none() {
                return Err(ConfigError(format!(
                    "{identity} is not a Package URL without a version"
                )));
            }
        }
        Ok(config)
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

    /// The timber binding that answers for `identity`, the closest naming
    /// first.
    pub fn timber_for(&self, identity: &Identity) -> Option<&TimberBinding> {
        let identity = identity.to_string();
        self.timber
            .iter()
            .filter_map(|binding| binding.names(&identity).map(|n| (n, binding)))
            .max_by_key(|(n, _)| *n)
            .map(|(_, binding)| binding)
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

    /// A binding that names a description or a lookup by a name its seam
    /// does not define is refused, naming it.
    #[test]
    fn sixty_seven_a_misspelt_binding_is_refused() {
        let cases = [
            (
                "[binding]\ndependency_descriptions = [\"npm\", \"npn\"]\n",
                "names npn among its dependency descriptions",
            ),
            (
                "[binding]\nrelease_lookups = [\"github\"]\n",
                "names github among its release lookups",
            ),
        ];
        for (text, said) in cases {
            let error = Config::parse(text).unwrap_err();
            assert!(error.0.contains(said), "{text}: {error}");
        }
        let every = Config::parse(&format!(
            "[binding]\ndependency_descriptions = [{}]\nrelease_lookups = [{}]\n",
            crate::reading::DESCRIPTIONS
                .iter()
                .map(|(name, _)| format!("\"{name}\""))
                .collect::<Vec<_>>()
                .join(", "),
            RELEASE_LOOKUPS
                .iter()
                .map(|name| format!("\"{name}\""))
                .collect::<Vec<_>>()
                .join(", "),
        ));
        assert!(every.is_ok(), "{every:?}");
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
    fn a_file_that_names_no_package_url_is_refused() {
        assert!(Config::parse("[tiers.x]\nidentities = [\"sluice\"]\n").is_err());
        assert!(Config::parse("[tiers.default]\n").is_err());
        assert!(Config::parse("[nonsense]\n").is_err());
        assert_eq!(Config::parse("").unwrap(), Config::default());
    }
}
