//! The version rules of each dependency's ecosystem (6, 7, 44, 45, 70,
//! 73; C.1, C.3): how its versions are spelled, ordered and levelled, and
//! which mark a prerelease; and the tag scheme that spells a version as a
//! tag (10; C.1).
//!
//! The rules follow from the identity's Package URL type and its tag
//! scheme (design D1): Semantic Versioning for `npm`, `cargo`, `golang` and
//! `github`, PEP 440 for `pypi`, a calendar version where the tag scheme
//! says so, and none for every other type. Under any rules a pair that
//! does not parse is undecided unless the two are spelled alike. Never a
//! date, a name's spelling or a lookup's listing order (6).

use std::cmp::Ordering;
use std::str::FromStr;

use serde::Serialize;

use crate::identity::Identity;

/// How a dependency's tags spell its versions: the prefix that comes off a
/// tag to leave the version (C.1). `v` and the empty prefix each read a tag
/// with or without a leading `v`, since Semantic Versioning's normal form
/// has none. `calendar` says its versions are calendar versions, compared
/// field by field (C.3), and is given only where true.
#[derive(Clone, Debug, PartialEq, Eq, Hash, Serialize)]
pub struct TagScheme {
    pub prefix: String,
    #[serde(skip_serializing_if = "is_false")]
    pub calendar: bool,
}

fn is_false(value: &bool) -> bool {
    !*value
}

impl Default for TagScheme {
    fn default() -> TagScheme {
        TagScheme {
            prefix: "v".to_string(),
            calendar: false,
        }
    }
}

impl TagScheme {
    /// The scheme and the version a ref spells as a tag, as a flake's
    /// `github:owner/repo/v1.2.3` does: what comes before its first digit
    /// is the prefix, and the rest the version. None where the ref spells
    /// no version: a branch's name, a commit, or a prefix holding anything
    /// but letters, digits, `-`, `_`, `.` and `@`, as npm's
    /// `semver:^1.2.0` does (C.2).
    pub fn of_ref(reference: &str) -> Option<(TagScheme, String)> {
        if commit(reference) {
            return None;
        }
        let at = reference.find(|c: char| c.is_ascii_digit())?;
        let (prefix, rest) = reference.split_at(at);
        let a_prefix = prefix
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || matches!(c, '-' | '_' | '.' | '@'));
        if !a_prefix || !spells_a_version(rest) {
            return None;
        }
        let scheme = TagScheme {
            prefix: prefix.to_string(),
            calendar: false,
        };
        Some((scheme, normal(rest)))
    }

    /// The version `tag` spells under this scheme, in the normal spelling
    /// of `rules`, the identity's (10, C.1), or none where the tag is not
    /// one of the scheme's (43).
    pub fn version_of(&self, tag: &str, rules: Rules) -> Option<String> {
        let rest = match self.prefix.as_str() {
            "" | "v" => tag.strip_prefix('v').unwrap_or(tag),
            prefix => tag.strip_prefix(prefix)?,
        };
        spells_a_version(rest).then(|| rules.normal(rest))
    }

    /// The tag this scheme spells `version` as: the release's link (10).
    pub fn tag_of(&self, version: &str) -> String {
        format!("{}{version}", self.prefix)
    }
}

/// Whether a ref names a commit: 7 to 40 hexadecimal digits, a letter
/// among them, as git writes a commit whole or abbreviated.
fn commit(reference: &str) -> bool {
    (7..=40).contains(&reference.len())
        && reference.chars().all(|c| c.is_ascii_hexdigit())
        && reference.chars().any(|c| c.is_ascii_alphabetic())
}

/// A version begins with a digit and holds only what a version's grammar
/// does: digits, letters, `.`, `-` and `+`.
fn spells_a_version(text: &str) -> bool {
    text.starts_with(|c: char| c.is_ascii_digit())
        && text
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || matches!(c, '.' | '-' | '+'))
}

/// Semantic Versioning's own spelling where the version parses, and the
/// text as written otherwise (C.1).
fn normal(text: &str) -> String {
    semver::Version::parse(text).map_or_else(|_| text.to_string(), |v| v.to_string())
}

/// Of two versions, which is newer (44).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Order {
    /// The first is newer.
    Newer,
    /// The second is newer.
    Older,
    Same,
    Undecided,
}

impl From<Ordering> for Order {
    fn from(ordering: Ordering) -> Order {
        match ordering {
            Ordering::Greater => Order::Newer,
            Ordering::Less => Order::Older,
            Ordering::Equal => Order::Same,
        }
    }
}

/// Which part of the version a release changes against the pin (70).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Level {
    Major,
    Minor,
    Patch,
    Prerelease,
    Undecided,
}

impl Level {
    pub fn as_str(self) -> &'static str {
        match self {
            Level::Major => "major",
            Level::Minor => "minor",
            Level::Patch => "patch",
            Level::Prerelease => "prerelease",
            Level::Undecided => "undecided",
        }
    }
}

/// A dependency's version rules (design D1).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Rules {
    /// Semantic Versioning 2.0.0, a leading `v` read off.
    Semver,
    /// PEP 440, as Python's packaging reads it.
    Pep440,
    /// A calendar version: numeric fields compared left to right.
    Calendar,
    /// No rules: two versions are the same where spelled alike, and
    /// undecided otherwise.
    None,
}

impl Rules {
    /// The rules of `identity`'s ecosystem, or the calendar version's
    /// where its tag scheme says so, whatever the type (6, 45, C.3).
    pub fn of(identity: &Identity, scheme: &TagScheme) -> Rules {
        if scheme.calendar {
            return Rules::Calendar;
        }
        match identity.kind() {
            "npm" | "cargo" | "golang" | "github" => Rules::Semver,
            "pypi" => Rules::Pep440,
            _ => Rules::None,
        }
    }

    /// `version` in the rules' normal spelling: Semantic Versioning's with
    /// no leading `v`, PEP 440's normalised form, and as written under a
    /// calendar version or no rules (10, C.1).
    pub fn normal(self, version: &str) -> String {
        match self {
            Rules::Semver => {
                semver_of(version).map_or_else(|| version.to_string(), |v| v.to_string())
            }
            Rules::Pep440 => {
                pep440_of(version).map_or_else(|| version.to_string(), |v| v.to_string())
            }
            Rules::Calendar | Rules::None => version.to_string(),
        }
    }

    /// The order of `a` against `b`: `Newer` where `a` is later (6, 7, 44,
    /// 45). A pair the rules cannot read is the same where spelled alike,
    /// and undecided otherwise.
    pub fn order(self, a: &str, b: &str) -> Order {
        let read = match self {
            Rules::Semver => match (semver_of(a), semver_of(b)) {
                (Some(a), Some(b)) => Some(a.cmp_precedence(&b)),
                _ => None,
            },
            Rules::Pep440 => match (pep440_of(a), pep440_of(b)) {
                (Some(a), Some(b)) => Some(a.cmp(&b)),
                _ => None,
            },
            Rules::Calendar => match (calendar_of(a), calendar_of(b)) {
                (Some(a), Some(b)) => Some(compare_fields(&a, &b)),
                _ => None,
            },
            Rules::None => None,
        };
        match read {
            Some(ordering) => ordering.into(),
            None if a == b => Order::Same,
            None => Order::Undecided,
        }
    }

    /// Whether the rules read `version`, so it can be ordered against any
    /// other they read.
    pub fn reads(self, version: &str) -> bool {
        match self {
            Rules::Semver => semver_of(version).is_some(),
            Rules::Pep440 => pep440_of(version).is_some(),
            Rules::Calendar => calendar_of(version).is_some(),
            Rules::None => false,
        }
    }

    /// Whether the version's own grammar marks it a prerelease: Semantic
    /// Versioning's pre-release identifiers, and PEP 440's `a`, `b`, `rc`
    /// and `dev` (8, C.3).
    pub fn marks_prerelease(self, version: &str) -> bool {
        match self {
            Rules::Semver => semver_of(version).is_some_and(|v| !v.pre.is_empty()),
            Rules::Pep440 => pep440_of(version).is_some_and(|v| v.any_prerelease()),
            Rules::Calendar | Rules::None => false,
        }
    }

    /// The level of `version` against `pin` (70, 73): undecided where their
    /// order is, prerelease for a prerelease, and otherwise the first of
    /// the major, minor and patch numbers that differs, or patch where none
    /// does; PEP 440's first three release numbers, a missing one read as
    /// zero, and a changed epoch as major; undecided under a calendar
    /// version or no rules. Read from the two versions alone, never from
    /// notes, a date or an advisory.
    pub fn level(self, pin: &str, version: &str, prerelease: bool) -> Level {
        if self.order(version, pin) == Order::Undecided {
            return Level::Undecided;
        }
        if prerelease {
            return Level::Prerelease;
        }
        let parts = match self {
            Rules::Semver => match (semver_of(pin), semver_of(version)) {
                (Some(p), Some(v)) => Some((
                    false,
                    [p.major, p.minor, p.patch],
                    [v.major, v.minor, v.patch],
                )),
                _ => None,
            },
            Rules::Pep440 => match (pep440_of(pin), pep440_of(version)) {
                (Some(p), Some(v)) => {
                    Some((p.epoch() != v.epoch(), first_three(&p), first_three(&v)))
                }
                _ => None,
            },
            Rules::Calendar | Rules::None => None,
        };
        match parts {
            None => Level::Undecided,
            Some((true, _, _)) => Level::Major,
            Some((false, p, v)) if p[0] != v[0] => Level::Major,
            Some((false, p, v)) if p[1] != v[1] => Level::Minor,
            Some(_) => Level::Patch,
        }
    }
}

impl Rules {
    /// Whether `version` is inside `range`, read by the grammar of the
    /// ecosystem whose description declared it (56): npm's range grammar
    /// for `npm`, Cargo's requirement grammar for `cargo`, PEP 440's
    /// specifiers for `python`, and mise's version prefix for `mise`; for
    /// any other description, the grammar of these rules, Cargo's for
    /// Semantic Versioning and PEP 440's specifiers for PEP 440. None where
    /// the grammar cannot read the range or place the version: a mark is
    /// never given then, and never leaves a release out.
    pub fn inside(self, description: &str, range: &str, version: &str) -> Option<bool> {
        let grammar = match (description, self) {
            ("npm" | "cargo" | "python" | "mise", _) => description,
            (_, Rules::Semver) => "cargo",
            (_, Rules::Pep440) => "python",
            (_, Rules::Calendar | Rules::None) => return None,
        };
        match grammar {
            "npm" => {
                let range = node_semver::Range::parse(range).ok()?;
                let version = node_semver::Version::parse(version).ok()?;
                Some(version.satisfies(&range))
            }
            "python" => {
                let specifiers = pep440_rs::VersionSpecifiers::from_str(range).ok()?;
                Some(specifiers.contains(&pep440_of(version)?))
            }
            "mise" => mise_prefix(range, version),
            _ => {
                let requirement = semver::VersionReq::parse(range).ok()?;
                Some(requirement.matches(&semver_of(version)?))
            }
        }
    }
}

/// mise's prefix: a version is inside where its fields begin with the
/// prefix's, so `22` holds `22.11.0` and not `23.1.0` or `220.1.0`.
fn mise_prefix(prefix: &str, version: &str) -> Option<bool> {
    let prefix = prefix.strip_prefix('v').unwrap_or(prefix);
    if prefix.is_empty() || !prefix.starts_with(|c: char| c.is_ascii_digit()) {
        return None;
    }
    Some(
        version == prefix
            || version
                .strip_prefix(prefix)
                .is_some_and(|rest| rest.starts_with(['.', '-', '+'])),
    )
}

/// A Semantic Versioning version, a leading `v` read off, as a Go module
/// and a tag spell it (C.1).
fn semver_of(text: &str) -> Option<semver::Version> {
    semver::Version::parse(text.strip_prefix('v').unwrap_or(text)).ok()
}

fn pep440_of(text: &str) -> Option<pep440_rs::Version> {
    pep440_rs::Version::from_str(text).ok()
}

fn first_three(version: &pep440_rs::Version) -> [u64; 3] {
    let release = version.release();
    [0, 1, 2].map(|n| release.get(n).copied().unwrap_or(0))
}

/// A calendar version's numeric fields, split at `.`, `-` and `_`; none
/// where a field is not a number.
fn calendar_of(text: &str) -> Option<Vec<u64>> {
    text.split(['.', '-', '_'])
        .map(|field| field.parse::<u64>().ok())
        .collect()
}

/// Field by field, left to right, a missing field read as zero.
fn compare_fields(a: &[u64], b: &[u64]) -> Ordering {
    let length = a.len().max(b.len());
    (0..length)
        .map(|n| {
            let field = |v: &[u64]| v.get(n).copied().unwrap_or(0);
            field(a).cmp(&field(b))
        })
        .find(|o| o.is_ne())
        .unwrap_or(Ordering::Equal)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_ref_spells_its_scheme_and_version() {
        let (scheme, version) = TagScheme::of_ref("v0.97.2").unwrap();
        assert_eq!(scheme.prefix, "v");
        assert_eq!(version, "0.97.2");
        let (scheme, version) = TagScheme::of_ref("cli-v1.2.3").unwrap();
        assert_eq!(scheme.prefix, "cli-v");
        assert_eq!(version, "1.2.3");
        assert_eq!(scheme.tag_of("1.2.4"), "cli-v1.2.4");
    }

    /// C.1, C.2: a commit, whole or abbreviated, and a range under npm's
    /// `semver:` spell no tag; a tag whose prefix holds `@` or `_` does.
    #[test]
    fn c1_a_commit_and_a_range_spell_no_tag() {
        assert_eq!(TagScheme::of_ref("4b7bdae"), None);
        assert_eq!(TagScheme::of_ref("abcdef12"), None);
        assert_eq!(
            TagScheme::of_ref("4b7bdae0c1f5e3a2b9d8c7f6e5d4c3b2a1f0e9d8"),
            None
        );
        assert_eq!(TagScheme::of_ref("semver:^1.2.0"), None);
        assert_eq!(TagScheme::of_ref("semver:1.2.0"), None);
        let (scheme, version) = TagScheme::of_ref("cli@1.2.0").unwrap();
        assert_eq!(
            (scheme.prefix.as_str(), version.as_str()),
            ("cli@", "1.2.0")
        );
        let (scheme, version) = TagScheme::of_ref("release_2.0.1").unwrap();
        assert_eq!(
            (scheme.prefix.as_str(), version.as_str()),
            ("release_", "2.0.1")
        );
        // A calendar tag of digits alone is no commit.
        let (_, version) = TagScheme::of_ref("20241203").unwrap();
        assert_eq!(version, "20241203");
    }

    #[test]
    fn a_branch_spells_no_version() {
        assert_eq!(TagScheme::of_ref("nixos-unstable"), None);
        assert_eq!(TagScheme::of_ref("main"), None);
        assert_eq!(TagScheme::of_ref("release/1.2"), None);
    }

    #[test]
    fn a_scheme_reads_only_its_own_tags() {
        let v = TagScheme::default();
        assert_eq!(
            v.version_of("v1.2.3", Rules::Semver).as_deref(),
            Some("1.2.3")
        );
        assert_eq!(
            v.version_of("1.2.3", Rules::Semver).as_deref(),
            Some("1.2.3")
        );
        assert_eq!(v.version_of("nightly", Rules::Semver), None);
        let cli = TagScheme {
            prefix: "cli-v".into(),
            calendar: false,
        };
        assert_eq!(
            cli.version_of("cli-v1.2.3", Rules::Semver).as_deref(),
            Some("1.2.3")
        );
        assert_eq!(cli.version_of("v1.2.3", Rules::Semver), None);
    }

    #[test]
    fn the_order_is_semantic_versionings_and_undecided_otherwise() {
        assert_eq!(Rules::Semver.order("1.10.0", "1.9.0"), Order::Newer);
        assert_eq!(Rules::Semver.order("1.0.0-rc.1", "1.0.0"), Order::Older);
        assert_eq!(Rules::Semver.order("1.0.0+a", "1.0.0+b"), Order::Same);
        assert_eq!(Rules::Semver.order("2026.10", "2026.9"), Order::Undecided);
        assert_eq!(Rules::Semver.order("2026.10", "2026.10"), Order::Same);
    }

    #[test]
    fn s16_levels_follow_the_versions_alone() {
        assert_eq!(Rules::Semver.level("1.4.2", "1.4.3", false), Level::Patch);
        assert_eq!(Rules::Semver.level("1.4.2", "1.5.0", false), Level::Minor);
        assert_eq!(
            Rules::Semver.level("1.4.2", "2.0.0-rc.1", true),
            Level::Prerelease
        );
        assert_eq!(Rules::Semver.level("1.4.2", "2.0.0", false), Level::Major);
        assert_eq!(
            Rules::Semver.level("1.0.0-rc.1", "1.0.0", false),
            Level::Patch
        );
        assert_eq!(
            Rules::Semver.level("2026.9", "2026.10", false),
            Level::Undecided
        );
    }

    fn rules(identity: &str) -> Rules {
        Rules::of(&Identity::parse(identity).unwrap(), &TagScheme::default())
    }

    #[test]
    fn c3_each_identity_has_the_rules_of_its_ecosystem() {
        assert_eq!(rules("pkg:npm/react"), Rules::Semver);
        assert_eq!(rules("pkg:cargo/serde"), Rules::Semver);
        assert_eq!(rules("pkg:golang/github.com/spf13/cobra"), Rules::Semver);
        assert_eq!(rules("pkg:github/jdx/mise"), Rules::Semver);
        assert_eq!(rules("pkg:pypi/fastapi"), Rules::Pep440);
        let calendar = TagScheme {
            prefix: "v".into(),
            calendar: true,
        };
        assert_eq!(
            Rules::of(&Identity::github("jdx", "mise"), &calendar),
            Rules::Calendar
        );
        let maven = rules("pkg:maven/org.slf4j/slf4j-api");
        assert_eq!(maven, Rules::None);
        assert_eq!(maven.order("2.0.16", "2.0.9"), Order::Undecided);
        assert_eq!(maven.order("2.0.16", "2.0.16"), Order::Same);
    }

    #[test]
    fn c1_a_version_in_its_normal_spelling() {
        assert_eq!(Rules::Semver.normal("v0.14.0"), "0.14.0");
        assert_eq!(Rules::Semver.normal("1.2.3+build"), "1.2.3+build");
        assert_eq!(Rules::Pep440.normal("1.0.0RC1"), "1.0.0rc1");
        assert_eq!(Rules::Pep440.normal("1.0-post1"), "1.0.post1");
        assert_eq!(Rules::Calendar.normal("2026.09.30"), "2026.09.30");
        assert_eq!(Rules::None.normal("v2"), "v2");
    }

    #[test]
    fn six_pep_440_orders_a_post_release_after_its_final() {
        let pep = Rules::Pep440;
        assert_eq!(pep.order("1.0.0rc1", "1.0.0"), Order::Older);
        assert_eq!(pep.order("1.0.0", "1.0.0.post1"), Order::Older);
        assert_eq!(pep.order("1.0.0.post1", "1.0.0rc1"), Order::Newer);
        assert_eq!(pep.order("1.0", "1.0.0"), Order::Same);
    }

    #[test]
    fn c3_calendar_fields_compare_left_to_right() {
        let calendar = Rules::Calendar;
        assert_eq!(calendar.order("2026.10.1", "2026.9.30"), Order::Newer);
        assert_eq!(calendar.order("2026.9.30", "2026.10.1"), Order::Older);
        assert_eq!(calendar.order("2026.10", "2026.10.0"), Order::Same);
        assert_eq!(calendar.order("nightly", "2026.10.1"), Order::Undecided);
        assert_eq!(
            calendar.level("2026.9.30", "2026.10.1", false),
            Level::Undecided
        );
    }

    #[test]
    fn seventy_pep_440_levels_and_a_changed_epoch() {
        let pep = Rules::Pep440;
        assert_eq!(pep.level("2.1", "2.2.0", false), Level::Minor);
        assert_eq!(pep.level("2.0", "1!1.0", false), Level::Major);
        assert_eq!(pep.level("2.1", "3.0", false), Level::Major);
        assert_eq!(pep.level("2.1", "2.1.1", false), Level::Patch);
        assert_eq!(pep.level("1.0.0", "1.0.0.post1", false), Level::Patch);
    }

    #[test]
    fn c3_a_pep_440_development_release_is_a_prerelease() {
        assert!(Rules::Pep440.marks_prerelease("3.0.0.dev2"));
        assert!(Rules::Pep440.marks_prerelease("3.0.0b1"));
        assert!(!Rules::Pep440.marks_prerelease("3.0.0.post1"));
        assert!(Rules::Semver.marks_prerelease("3.0.0-rc.1"));
        assert!(!Rules::Calendar.marks_prerelease("2026.10.1"));
    }

    #[test]
    fn fifty_six_each_ecosystem_reads_its_own_range() {
        // npm's caret and Cargo's bare requirement.
        let semver = Rules::Semver;
        assert_eq!(semver.inside("npm", "^1.2.0", "1.3.0"), Some(true));
        assert_eq!(semver.inside("npm", "^1.2.0", "2.0.0"), Some(false));
        assert_eq!(semver.inside("cargo", "1.2", "1.3.0"), Some(true));
        assert_eq!(semver.inside("cargo", "1.2", "2.0.0"), Some(false));
        // PEP 440 specifiers.
        let pep = Rules::Pep440;
        assert_eq!(pep.inside("python", ">=2.1,<3", "2.5.0"), Some(true));
        assert_eq!(pep.inside("python", ">=2.1,<3", "3.0.0"), Some(false));
        // A mise prefix.
        assert_eq!(semver.inside("mise", "22", "22.11.0"), Some(true));
        assert_eq!(semver.inside("mise", "22", "23.1.0"), Some(false));
        assert_eq!(semver.inside("mise", "22", "220.1.0"), Some(false));
        // A range its grammar cannot read, or a version it cannot place.
        assert_eq!(semver.inside("npm", "not a range ^", "1.0.0"), None);
        assert_eq!(semver.inside("cargo", "^1", "nightly"), None);
        assert_eq!(Rules::None.inside("watch-list", "^1", "1.0.0"), None);
    }
}
