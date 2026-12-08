//! The held state: what headwater keeps of its own for one repository so a
//! run need not ask a lookup it asked within a tier's cadence. It is kept
//! by identity and lookup, never by repository state, so a run of any
//! checkout of the clone reads and writes it as any other does.
//!
//! For each identity it keeps each release lookup's last answer with the
//! time it was asked, the last failure beside it while that failure is
//! later, and the identity's newest scan and last complete scan. A run's
//! record is merged in so that each field keeps the later of two, which
//! makes recording two runs in either order give one held state.
//!
//! ```json
//! {
//!   "format": 1,
//!   "identities": {
//!     "pkg:npm/lodash": {
//!       "scans": {
//!         "newest": { "began": "2026-12-08T09:00:00Z", "complete": false },
//!         "last_complete": "2026-12-07T09:00:00Z"
//!       },
//!       "lookups": {
//!         "npm": {
//!           "answer": { "asked_at": "2026-12-07T09:00:00Z", "notes_lookup": null, "releases": [] },
//!           "failed": { "asked_at": "2026-12-08T09:00:00Z", "reason": "HTTP 502" }
//!         }
//!       }
//!     }
//!   }
//! }
//! ```
//!
//! Every time is RFC 3339, compared as a time and never as text.

use std::cmp::Ordering;
use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};
use time::format_description::well_known::Rfc3339;
use time::OffsetDateTime;

use crate::config::Placed;
use crate::identity::Identity;
use crate::reading::Reading;
use crate::report::Answered;
use crate::seams::{Listed, Listing};

/// The number of the held state's form. A held state of another form is
/// read as unread, and nothing is written over it.
pub const FORMAT: u64 = 1;

/// The held state of one clone.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Held {
    pub format: u64,
    /// What is held of each identity, by its Package URL.
    #[serde(default)]
    pub identities: BTreeMap<String, HeldIdentity>,
}

impl Default for Held {
    fn default() -> Held {
        Held {
            format: FORMAT,
            identities: BTreeMap::new(),
        }
    }
}

/// What is held of one identity: its scans, and each release lookup's
/// answer by the lookup's name.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct HeldIdentity {
    #[serde(default)]
    pub scans: Scans,
    #[serde(default)]
    pub lookups: BTreeMap<String, HeldLookup>,
}

/// An identity's newest scan, and when its last complete scan began.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Scans {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub newest: Option<NewestScan>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub last_complete: Option<String>,
}

/// When a scan began, and whether every lookup asked about the identity
/// in it answered.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct NewestScan {
    pub began: String,
    pub complete: bool,
}

/// One release lookup's last answer for an identity, and its last failure
/// while that failure is later than the answer.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct HeldLookup {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub answer: Option<HeldAnswer>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub failed: Option<Failure>,
}

/// A lookup's listing as it gave it, notes whole, with when it was asked.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct HeldAnswer {
    pub asked_at: String,
    pub notes_lookup: Option<String>,
    pub releases: Vec<Listed>,
}

/// A lookup that was not reached, with why and when it was asked.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Failure {
    pub asked_at: String,
    pub reason: String,
}

/// What one run learned: when it began, and for each identity it scanned,
/// each release lookup's answer and whether its scan was complete. An
/// identity asked of no release lookup is scanned too, and complete.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Scan {
    pub began: String,
    pub identities: BTreeMap<String, Scanned>,
}

/// One identity's part of a run.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Scanned {
    /// Each release lookup's answer, by the lookup's name.
    pub lookups: BTreeMap<String, Asked>,
    /// Whether every release lookup and every advisory lookup asked about
    /// the identity answered.
    pub complete: bool,
}

/// One release lookup's answer in a run.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Asked {
    pub notes_lookup: Option<String>,
    pub listing: Listing,
}

impl Held {
    /// `scan` merged in: for each identity and lookup, a listing kept as
    /// the answer where it is later than the one held, a failure kept
    /// where it is later than both the failure and the answer held, the
    /// newest scan where it began later, and the last complete scan where
    /// it is complete and began later. Each field keeps the later of two,
    /// so two runs recorded in either order give one held state.
    pub fn record(&mut self, scan: &Scan) {
        for (identity, scanned) in &scan.identities {
            let held = self.identities.entry(identity.clone()).or_default();
            held.scans.record(&scan.began, scanned.complete);
            for (lookup, asked) in &scanned.lookups {
                held.lookups
                    .entry(lookup.clone())
                    .or_default()
                    .record(&scan.began, asked);
            }
        }
    }

    /// Each dependency of `reading` with the answers held for it of each
    /// release lookup the binding binds: the last listing with its time,
    /// or, where a failure is held after it, the failure with its time and
    /// the last listing beside it. A dependency with none held has none.
    pub fn answers(&self, reading: &Reading) -> BTreeMap<Identity, Vec<Answered>> {
        let mut answers = BTreeMap::new();
        for dependency in &reading.deps.dependencies {
            let Some(held) = self.identities.get(&dependency.identity.to_string()) else {
                continue;
            };
            let given: Vec<Answered> = held
                .lookups
                .iter()
                .filter(|(lookup, _)| reading.config.binds_release_lookup(lookup))
                .filter_map(|(lookup, held)| held.answered(lookup))
                .collect();
            if !given.is_empty() {
                answers.insert(dependency.identity.clone(), given);
            }
        }
        answers
    }
}

impl Scans {
    fn record(&mut self, began: &str, complete: bool) {
        let given = NewestScan {
            began: began.to_string(),
            complete,
        };
        self.newest = Some(match self.newest.take() {
            None => given,
            Some(held) => match compare(&given.began, &held.began) {
                Ordering::Greater => given,
                Ordering::Less => held,
                // Two scans that began at one time: the later spelling, and
                // complete only where both were.
                Ordering::Equal => NewestScan {
                    began: given.began.max(held.began),
                    complete: given.complete && held.complete,
                },
            },
        });
        if complete {
            self.last_complete = Some(match self.last_complete.take() {
                None => began.to_string(),
                Some(held) => later(held, began.to_string(), |t| t),
            });
        }
    }
}

impl HeldLookup {
    /// What is held, as one answer of `lookup`.
    fn answered(&self, lookup: &str) -> Option<Answered> {
        let notes_lookup = self.answer.as_ref().and_then(|a| a.notes_lookup.clone());
        match (&self.failed, &self.answer) {
            (Some(failed), held) => Some(Answered {
                lookup: lookup.to_string(),
                notes_lookup,
                listing: Listing::Unreached(failed.reason.clone()),
                asked_at: failed.asked_at.clone(),
                held: held.clone(),
            }),
            (None, Some(answer)) => Some(Answered {
                lookup: lookup.to_string(),
                notes_lookup,
                listing: Listing::Listed(answer.releases.clone()),
                asked_at: answer.asked_at.clone(),
                held: None,
            }),
            (None, None) => None,
        }
    }

    fn record(&mut self, began: &str, asked: &Asked) {
        match &asked.listing {
            Listing::Listed(releases) => {
                let given = HeldAnswer {
                    asked_at: began.to_string(),
                    notes_lookup: asked.notes_lookup.clone(),
                    releases: releases.clone(),
                };
                self.answer = Some(match self.answer.take() {
                    None => given,
                    Some(held) => later(held, given, |a| &a.asked_at),
                });
            }
            Listing::Unreached(reason) => {
                let given = Failure {
                    asked_at: began.to_string(),
                    reason: reason.clone(),
                };
                self.failed = Some(match self.failed.take() {
                    None => given,
                    Some(held) => later(held, given, |f| &f.asked_at),
                });
            }
        }
        // A failure never erases the answer, and is kept only while it is
        // later than it.
        if let (Some(failed), Some(answer)) = (&self.failed, &self.answer) {
            if compare(&failed.asked_at, &answer.asked_at) != Ordering::Greater {
                self.failed = None;
            }
        }
    }
}

/// How a tier stands by its dependencies' scans, at the time asked.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TierScans {
    /// When the newest of its dependencies' newest scans began.
    pub newest: Option<String>,
    /// When its last complete scan began: the earliest of its
    /// dependencies' last complete scans, none where one has none.
    pub last_complete: Option<String>,
    pub due: bool,
    /// When it falls due, where it is not: its last complete scan plus its
    /// cadence, in UTC.
    pub due_at: Option<String>,
}

/// Each tier of `reading` as it stands at `at` by the scans `held` keeps
/// of its dependencies. A tier is due where one of its dependencies has no
/// scan held, where one's newest scan was incomplete, where `at` is at or
/// past its last complete scan plus its cadence, or where it names a
/// dependency another tier names alike, which stays due while they do.
/// Due is read from the identities' scans each time it is asked, never
/// kept by a tier's name, so two checkouts whose tiers differ each find
/// their own tiers due from one held state.
pub fn tiers(reading: &Reading, held: &Held, at: &str) -> BTreeMap<String, TierScans> {
    #[derive(Default)]
    struct Members<'a> {
        scans: Vec<Option<&'a Scans>>,
        alike: bool,
    }
    let mut members: BTreeMap<String, Members> = BTreeMap::new();
    for dependency in &reading.deps.dependencies {
        let scans = held
            .identities
            .get(&dependency.identity.to_string())
            .map(|h| &h.scans);
        match reading.config.place(&dependency.identity) {
            Placed::Tier { name, .. } => members.entry(name).or_default().scans.push(scans),
            Placed::NamedAlike(names) => {
                for name in names {
                    members.entry(name).or_default().alike = true;
                }
            }
        }
    }
    members
        .into_iter()
        .map(|(name, members)| {
            let newest: Vec<Option<&NewestScan>> = members
                .scans
                .iter()
                .map(|s| s.and_then(|s| s.newest.as_ref()))
                .collect();
            let latest = newest
                .iter()
                .flatten()
                .map(|n| n.began.as_str())
                .max_by(|a, b| compare(a, b).then_with(|| a.cmp(b)))
                .map(str::to_string);
            let lasts: Option<Vec<&str>> = members
                .scans
                .iter()
                .map(|s| s.and_then(|s| s.last_complete.as_deref()))
                .collect();
            let last_complete = lasts
                .and_then(|lasts| {
                    lasts
                        .into_iter()
                        .min_by(|a, b| compare(a, b).then_with(|| a.cmp(b)))
                })
                .map(str::to_string);
            let never = newest.iter().any(Option::is_none);
            let incomplete = newest.iter().flatten().any(|n| !n.complete);
            let falls_due = last_complete
                .as_deref()
                .and_then(time_of)
                .zip(reading.config.cadence_length(&name))
                .and_then(|(last, cadence)| last.checked_add(cadence))
                .map(|due| due.to_offset(time::UtcOffset::UTC));
            let passed = match (falls_due, time_of(at)) {
                (Some(due), Some(at)) => at >= due,
                _ => true,
            };
            let due = members.alike || never || incomplete || passed;
            let scans = TierScans {
                newest: latest,
                last_complete,
                due,
                due_at: falls_due
                    .filter(|_| !due)
                    .and_then(|t| t.format(&Rfc3339).ok()),
            };
            (name, scans)
        })
        .collect()
}

/// The time `text` spells in RFC 3339; none where it spells none.
pub fn time_of(text: &str) -> Option<OffsetDateTime> {
    OffsetDateTime::parse(text, &Rfc3339).ok()
}

/// Two RFC 3339 times compared as times; one that does not read is
/// earlier than any that does.
fn compare(a: &str, b: &str) -> Ordering {
    time_of(a).cmp(&time_of(b))
}

/// The later of two values by the time each was asked; of two asked at
/// one time, the one whose JSON is greater, so the choice never depends on
/// which was recorded first.
fn later<T: Serialize>(held: T, given: T, at: impl Fn(&T) -> &str) -> T {
    let key = |value: &T| {
        (
            time_of(at(value)),
            serde_json::to_string(value).unwrap_or_default(),
        )
    };
    if key(&given) > key(&held) {
        given
    } else {
        held
    }
}
