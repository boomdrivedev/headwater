//! The breaking changes between a pin and a release, as the publisher says
//! which version holds one
//! (a-version-that-timber-calls-breaking-is-offered-as-a-major-one). A
//! version that is said to hold one, after the pin and up to the release,
//! makes the release a major one, whatever number changed; a version of
//! which nothing is said is judged by its number. The notes give the words
//! of a breaking change that the publisher said, and never the change
//! itself. A release is held back where a lookup could not read whether a
//! version in that span holds one, since a failed read taken for no
//! breaking change would send one out at once.

use std::collections::BTreeMap;

use serde::Serialize;

use crate::host_steps::items;
use crate::identity::Identity;
use crate::reading::Reading;
use crate::report::{oldest_first, Answered};
use crate::seams::{BreakingVersion, Listed, Listing, NotesAnswer, UnreadVersion};
use crate::version::{Level, Order, Rules};

/// git-cliff's mark of a breaking change, which its default template
/// writes into the item.
const MARK: &str = "[**breaking**]";

/// Each line of `notes` that says what broke, once: each list item under a
/// heading `Breaking changes`, of any level and ASCII case, and each other
/// that holds [`MARK`].
pub fn lines_named(notes: &str) -> Vec<String> {
    let mut lines: Vec<String> = Vec::new();
    for item in items(notes) {
        let named = item.under("Breaking changes") || item.text.contains(MARK);
        if named && !lines.iter().any(|line| line == item.text) {
            lines.push(item.text.to_string());
        }
    }
    lines
}

/// One version since a pin that its publisher says holds a breaking
/// change, with each line of its notes that says what broke.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct BreakingChange {
    pub version: String,
    /// The notes lookup that gave its notes.
    pub lookup: String,
    /// Each line that says what broke, none where the notes name none or
    /// could not be read.
    pub lines: Vec<String>,
    /// Why its notes could not be read, where they could not.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub unread: Option<String>,
}

impl BreakingChange {
    /// `breaking` with the lines of its notes, which `lookup` gave.
    pub fn of(breaking: &BreakingVersion, lookup: &str) -> BreakingChange {
        let (lines, unread) = match &breaking.notes {
            Some(NotesAnswer::Text(notes)) => (lines_named(notes), None),
            Some(NotesAnswer::WroteNothing) => (vec![], None),
            Some(NotesAnswer::Unread(why)) => (vec![], Some(why.clone())),
            None => (vec![], Some(format!("{lookup} gave none for it"))),
        };
        BreakingChange {
            version: breaking.version.clone(),
            lookup: lookup.to_string(),
            lines,
            unread,
        }
    }

    /// Its lines, or where it has none, the one that `instead` makes of
    /// what is known of its notes: that they do not say what, or could not
    /// be read, with why. So a breaking change with no words is still said.
    pub fn lines_or(&self, instead: impl Fn(&str) -> String) -> Vec<String> {
        if !self.lines.is_empty() {
            return self.lines.clone();
        }
        vec![match &self.unread {
            None => instead("its notes do not say what"),
            Some(why) => instead(&format!("its notes could not be read: {why}")),
        }]
    }
}

/// Whether `version` is after `pin` and up to `release`, by the version
/// order.
fn in_span(rules: Rules, pin: &str, release: &str, version: &str) -> bool {
    rules.order(version, pin) == Order::Newer
        && matches!(rules.order(version, release), Order::Older | Order::Same)
}

/// Each of `breaking` after `pin` and up to `release`, oldest first.
pub fn since<'a>(
    rules: Rules,
    pin: &str,
    release: &str,
    breaking: &'a [BreakingVersion],
) -> Vec<&'a BreakingVersion> {
    let mut since: Vec<&BreakingVersion> = breaking
        .iter()
        .filter(|b| in_span(rules, pin, release, &b.version))
        .collect();
    since.sort_by(|a, b| oldest_first(rules, &a.version, &b.version));
    since
}

/// The level of `release` against `pin`: major where one of `breaking` is
/// after the pin and up to it, else the one that the version rules give.
pub fn level(
    rules: Rules,
    pin: &str,
    release: &str,
    prerelease: bool,
    breaking: &[BreakingVersion],
) -> Level {
    if since(rules, pin, release, breaking).is_empty() {
        rules.level(pin, release, prerelease)
    } else {
        Level::Major
    }
}

/// The words that [`sentence`] puts between what it names, which
/// [`versions_not_read`] reads back.
const NOT_OFFERED: &str = " is not offered: ";
const COULD_NOT_SAY: &str = " could not say whether ";
const A_BREAKING_CHANGE: &str = " a breaking change: ";
const BY_HAND: &str = ". You can also read what changed and move the pin by hand";

/// Each of `unread` after `pin` and up to `release`, oldest first, once.
fn unread_since(
    rules: Rules,
    pin: &str,
    release: &str,
    unread: &[UnreadVersion],
) -> Vec<UnreadVersion> {
    let mut since: Vec<UnreadVersion> = unread
        .iter()
        .filter(|u| in_span(rules, pin, release, &u.version))
        .cloned()
        .collect();
    since.sort_by(|a, b| oldest_first(rules, &a.version, &b.version));
    since.dedup();
    since
}

/// Why `release` is not offered to a dependency pinned at `pin`, where
/// `lookup` could not read whether a version after the pin and up to it
/// holds a breaking change: one sentence that names each such version, and
/// each reason once; and none where it read them all.
pub fn not_offered(
    rules: Rules,
    pin: &str,
    release: &str,
    lookup: &str,
    unread: &[UnreadVersion],
) -> Option<String> {
    let since = unread_since(rules, pin, release, unread);
    (!since.is_empty()).then(|| sentence(release, lookup, &since))
}

/// The sentence of [`not_offered`], whose `unread` are the versions since
/// the pin, oldest first.
fn sentence(release: &str, lookup: &str, unread: &[UnreadVersion]) -> String {
    let reasons: Vec<&str> = by_reason(unread).iter().map(|(_, why)| *why).collect();
    format!(
        "{release}{NOT_OFFERED}{lookup}{COULD_NOT_SAY}{}{A_BREAKING_CHANGE}{}{BY_HAND}",
        that_hold(unread),
        reasons.join("; ")
    )
}

/// The versions of `unread`, each once, and the verb: `0.97.5 holds`,
/// `0.97.5, 0.97.6 and 0.98.0 hold`.
pub fn that_hold(unread: &[UnreadVersion]) -> String {
    let mut versions: Vec<&str> = unread.iter().map(|u| u.version.as_str()).collect();
    versions.dedup();
    match versions.as_slice() {
        [one] => format!("{one} holds"),
        several => format!("{} hold", listed(several)),
    }
}

/// `words` as a sentence lists them: `a`, `a and b`, `a, b and c`.
pub fn listed(words: &[&str]) -> String {
    match words {
        [] => String::new(),
        [one] => one.to_string(),
        [first @ .., last] => format!("{} and {last}", first.join(", ")),
    }
}

/// The versions of `unread` by the reason they could not be read, in the
/// order first given: reasons that differ in the version alone are one, the
/// first of them, and none ends in a full stop.
pub fn by_reason(unread: &[UnreadVersion]) -> Vec<(Vec<&str>, &str)> {
    let mut given: Vec<(String, Vec<&str>, &str)> = Vec::new();
    for one in unread {
        let alike = one.reason.replace(&one.version, "");
        match given.iter_mut().find(|(reason, _, _)| *reason == alike) {
            Some((_, versions, _)) => versions.push(&one.version),
            None => given.push((alike, vec![&one.version], one.reason.trim_end_matches('.'))),
        }
    }
    given
        .into_iter()
        .map(|(_, versions, why)| (versions, why))
        .collect()
}

/// The versions that `text` says could not be read, where it is the
/// sentence of a release held back, as [`hold_back`] writes it into a
/// lookup's failure and so into the store; and none where it is any other
/// text. The reasons come after the versions, so one that holds the
/// sentence's own words changes nothing.
pub fn versions_not_read(text: &str) -> Vec<String> {
    let read = || {
        let (release, rest) = text.strip_suffix(BY_HAND)?.split_once(NOT_OFFERED)?;
        let (lookup, rest) = rest.split_once(COULD_NOT_SAY)?;
        let (named, _) = rest.split_once(A_BREAKING_CHANGE)?;
        let versions: Vec<&str> = match named.strip_suffix(" holds") {
            Some(one) => vec![one],
            None => {
                let (first, last) = named.strip_suffix(" hold")?.rsplit_once(" and ")?;
                first.split(", ").chain([last]).collect()
            }
        };
        let is_word = |word: &&str| !word.is_empty() && !word.contains(char::is_whitespace);
        [release, lookup]
            .iter()
            .chain(&versions)
            .all(is_word)
            .then(|| versions.into_iter().map(str::to_string).collect())
    };
    read().unwrap_or_default()
}

/// A release that a run held back from a dependency: the lookup's answer
/// that lists it, as this run read it, the release, each version since the
/// pin that the lookup could not read, with why, and since when.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Withheld {
    pub answered: Answered,
    pub release: Listed,
    pub unread: Vec<UnreadVersion>,
    /// When a run of the drive first could not read one of them: this
    /// run's time, until the store is asked.
    pub first_unread_at: String,
}

/// Each answer of `answers` that lists a release with a version since the
/// pin of its dependency of `reading` that the lookup could not read, made
/// unreached with the sentence of [`not_offered`]: the lookup's last answer
/// stands, and the lookup is asked again, as for any that was not reached.
/// Each release held back is given, by its identity.
pub fn hold_back(
    reading: &Reading,
    answers: &mut BTreeMap<Identity, Vec<Answered>>,
) -> BTreeMap<Identity, Withheld> {
    let mut held_back = BTreeMap::new();
    for dependency in &reading.deps.dependencies {
        let pin = reading.pin(dependency);
        let (Some(pin), Some(answered)) = (pin.version(), answers.get_mut(&dependency.identity))
        else {
            continue;
        };
        let rules = reading.rules(dependency);
        for answer in answered {
            let Listing::Listed(listed) = &answer.listing else {
                continue;
            };
            let held = listed.iter().find_map(|l| {
                let unread = unread_since(rules, pin, &l.version, &l.breaking_unread);
                (!unread.is_empty()).then(|| (l.clone(), unread))
            });
            let Some((release, unread)) = held else {
                continue;
            };
            let why = sentence(&release.version, &answer.lookup, &unread);
            let withheld = Withheld {
                answered: answer.clone(),
                release,
                unread,
                first_unread_at: answer.asked_at.clone(),
            };
            held_back
                .entry(dependency.identity.clone())
                .or_insert(withheld);
            answer.listing = Listing::Unreached(why);
        }
    }
    held_back
}

#[cfg(test)]
mod tests {
    use proptest::prelude::*;

    use super::*;

    #[test]
    fn breaking_lines_of_the_section() {
        let notes = "- An item under no heading\n### BREAKING changes\r\n\n\
            - **queue**: Rename queue.toml to sluice.toml\r\n\
            - **queue**: Rename queue.toml to sluice.toml\n  - an indented line\nprose\n\
            * Drop the v1 call\n### Features\n- **queue**: Add a pool\n";
        assert_eq!(
            lines_named(notes),
            [
                "**queue**: Rename queue.toml to sluice.toml",
                "Drop the v1 call"
            ]
        );
    }

    #[test]
    fn breaking_lines_of_git_cliffs_mark() {
        let notes = "### Features\n\n- *(api)* [**breaking**] Drop the v1 call\n- Add a v3 call\n";
        assert_eq!(
            lines_named(notes),
            ["*(api)* [**breaking**] Drop the v1 call"]
        );
    }

    #[test]
    fn breaking_lines_none_in_other_notes() {
        for notes in [
            "",
            "### Fixes\n- BREAKING is a word\n",
            "Breaking changes\n- none\n",
        ] {
            assert_eq!(lines_named(notes), Vec::<String>::new(), "{notes}");
        }
    }

    fn a_reason() -> impl Strategy<Value = String> {
        prop_oneof![
            Just("the store did not answer.".to_string()),
            Just(format!(
                "0.1.0{NOT_OFFERED}x{COULD_NOT_SAY}0.1.0 holds{A_BREAKING_CHANGE}no"
            )),
            Just(format!(
                "9.9.9 and 8.8.8 hold{A_BREAKING_CHANGE}lost{BY_HAND}"
            )),
            ".{0,40}",
        ]
    }

    proptest! {
        /// The one property of the sentence and its reading: whatever the
        /// versions and the reasons, each version is read back, once.
        #[test]
        fn held_back_versions_read_back_from_the_sentence(
            named in proptest::collection::btree_map(
                (0u64..3, 0u64..20, 0u64..20), a_reason(), 1..=5),
        ) {
            let unread: Vec<UnreadVersion> = named
                .into_iter()
                .map(|((major, minor, patch), reason)| UnreadVersion {
                    version: format!("{major}.{minor}.{patch}"),
                    reason,
                })
                .collect();
            let versions: Vec<String> = unread.iter().map(|u| u.version.clone()).collect();
            let said = sentence("3.0.0", "timber", &unread);
            prop_assert_eq!(versions_not_read(&said), versions);
        }
    }

    /// The words that the stores of today hold, written out.
    #[test]
    fn held_back_versions_of_an_event_there_today() {
        let held = "0.98.0 is not offered: timber could not say whether 0.97.5 holds a breaking \
            change: the store did not answer. You can also read what changed and move the pin by \
            hand";
        assert_eq!(versions_not_read(held), ["0.97.5"]);
        let several = held.replace("0.97.5 holds", "0.97.5, 0.97.6 and 0.98.0 hold");
        assert_eq!(versions_not_read(&several), ["0.97.5", "0.97.6", "0.98.0"]);
        for other in ["", "HTTP 502", "timber's serving process did not answer"] {
            assert_eq!(versions_not_read(other), Vec::<String>::new(), "{other}");
        }
    }
}
