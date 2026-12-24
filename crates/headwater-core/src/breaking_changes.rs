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

/// Why `release` is not offered to a dependency pinned at `pin`, where
/// `lookup` could not read whether a version after the pin and up to it
/// holds a breaking change: one sentence that names each such version, and
/// each reason once, reasons that differ in the version alone being one;
/// and none where it read them all.
pub fn not_offered(
    rules: Rules,
    pin: &str,
    release: &str,
    lookup: &str,
    unread: &[UnreadVersion],
) -> Option<String> {
    let mut since: Vec<&UnreadVersion> = unread
        .iter()
        .filter(|u| in_span(rules, pin, release, &u.version))
        .collect();
    since.sort_by(|a, b| oldest_first(rules, &a.version, &b.version));
    since.dedup_by(|a, b| a.version == b.version && a.reason == b.reason);
    let mut versions: Vec<&str> = since.iter().map(|u| u.version.as_str()).collect();
    versions.dedup();
    let named = match versions.as_slice() {
        [] => return None,
        [one] => format!("{one} holds"),
        [first @ .., last] => format!("{} and {last} hold", first.join(", ")),
    };
    let mut reasons: BTreeMap<String, &str> = BTreeMap::new();
    let mut given: Vec<&str> = Vec::new();
    for one in since {
        let alike = one.reason.replace(&one.version, "");
        if reasons.insert(alike, &one.reason).is_none() {
            given.push(one.reason.trim_end_matches('.'));
        }
    }
    Some(format!(
        "{release} is not offered: {lookup} could not say whether {named} a breaking change: {}. You can also read what changed and move the pin by hand",
        given.join("; ")
    ))
}

/// Each answer of `answers` that lists a release which [`not_offered`]
/// holds back from its dependency of `reading`, made unreached with that
/// sentence: the lookup's last answer stands, and the lookup is asked
/// again, as for any that was not reached.
pub fn hold_back(reading: &Reading, answers: &mut BTreeMap<Identity, Vec<Answered>>) {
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
            let why = |l: &Listed| {
                not_offered(rules, pin, &l.version, &answer.lookup, &l.breaking_unread)
            };
            if let Some(why) = listed.iter().find_map(why) {
                answer.listing = Listing::Unreached(why);
            }
        }
    }
}

#[cfg(test)]
mod tests {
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
}
