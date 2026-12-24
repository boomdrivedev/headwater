//! The held state: what headwater keeps of its own for one repository of
//! the drive so a run need not ask a lookup it asked within a tier's
//! cadence, and the acknowledgements a person gave on its releases. It is
//! kept by identity and lookup, never by repository state, so a run of any
//! checkout of the repository, on any host of the drive, reads and writes
//! it as any other does.
//!
//! The held state is the fold of the repository's events, in any order: a
//! run's findings, [`Recorded::Scanned`], and a person's word on a
//! release, [`Recorded::Acknowledged`], each as headwater's store keeps
//! them (`schema/v1/`). For each identity it keeps each release lookup's
//! last answer with the time it was asked and the pin it was asked at, the
//! last failure beside it while that failure is later, and the identity's
//! newest scan and last complete scan; and it keeps every
//! acknowledgement. Each field keeps the later of two, so folding two
//! events in either order gives one held state.
//!
//! A run's findings as an event, one release lookup's answer of lodash
//! among them:
//!
//! ```json
//! {
//!   "repository": "boomdrivedev/headwater",
//!   "began": "2026-12-10T09:00:00Z",
//!   "commit": "32e2674f98df252875689f690f09a4d6694b289c",
//!   "uncommitted": false,
//!   "headwater": "9c1786a960ddfa50f30e8739c1130313336b0c18",
//!   "tiers": [{ "name": "favorites", "complete": true }],
//!   "dependencies": [{
//!     "identity": "pkg:npm/lodash", "labels": [], "tier": "favorites",
//!     "pin": { "version": "4.17.20" }, "unread": null,
//!     "scanned": { "complete": true },
//!     "advisories": [{ "lookup": "osv", "named": [], "unread": null }],
//!     "lookups": [{
//!       "lookup": "npm", "asked_at": "2026-12-10T09:00:00Z", "pin": "4.17.20",
//!       "releases": [{ "version": "4.17.21", "tag": "4.17.21", "date": null,
//!         "link": "https://www.npmjs.com/package/lodash/v/4.17.21",
//!         "prerelease": false, "withdrawn": false, "level": "patch",
//!         "upstream_facts": {} }]
//!     }]
//!   }]
//! }
//! ```
//!
//! Every time is RFC 3339, compared as a time and never as text.

use std::cmp::Ordering;
use std::collections::{BTreeMap, BTreeSet};

use serde::{Deserialize, Serialize};
use serde_json::Value;
use time::format_description::well_known::Rfc3339;
use time::OffsetDateTime;

use crate::breaking_changes::{self, level, versions_not_read};
use crate::config::Placed;
use crate::declaration::{Dependency, Pin};
use crate::identity::Identity;
use crate::reading::Reading;
use crate::report::{advisories_report, named_alike, AdvisoryAnswered, Answered};
use crate::seams::{Advisories, BreakingVersion, Listed, Listing, UnreadVersion};
use crate::version::{Level, Order, Rules};

/// One event of a repository's held state, as the core reads it: a run's
/// findings, or a person's word on one release.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Recorded {
    Scanned(Findings),
    Acknowledged(Acknowledgement),
}

impl Recorded {
    /// The repository the event names.
    pub fn repository(&self) -> &str {
        match self {
            Recorded::Scanned(findings) => &findings.repository,
            Recorded::Acknowledged(given) => &given.repository,
        }
    }
}

/// One run's findings of a repository: the repository state it read, each
/// tier it scanned, and each dependency of the repository state, written
/// as the event `Scanned` holds it.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Findings {
    /// The repository of the drive, `<owner>/<name>` of its `origin`.
    pub repository: String,
    /// When the run began, in RFC 3339.
    pub began: String,
    /// The commit read, where git names one.
    pub commit: Option<String>,
    /// Whether the checkout held changes its commit does not.
    pub uncommitted: bool,
    /// The revision of headwater that made the findings (31).
    pub headwater: String,
    /// Each tier the run scanned.
    pub tiers: Vec<TierFound>,
    /// Each dependency of the repository state.
    pub dependencies: Vec<Found>,
}

/// One tier a run scanned, and whether its scan is complete.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct TierFound {
    pub name: String,
    pub complete: bool,
}

/// One dependency of a run's findings.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Found {
    /// Its Package URL.
    pub identity: String,
    pub labels: Vec<String>,
    /// Its tier, none where two tiers name it alike.
    pub tier: Option<String>,
    pub pin: FoundPin,
    /// Why it is unread, where it is.
    pub unread: Option<String>,
    /// Its scan in this run, none where the run did not ask its release
    /// lookups.
    pub scanned: Option<FoundScan>,
    pub advisories: Vec<FoundAdvisories>,
    /// Each release lookup asked of it in this run.
    pub lookups: Vec<FoundLookup>,
}

/// A dependency's pin: its version, or why it is unknown.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct FoundPin {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub version: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub unknown: Option<String>,
}

/// Whether every lookup asked about a dependency in a run answered.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct FoundScan {
    pub complete: bool,
}

/// One advisory lookup's answer of a dependency's pins: each advisory
/// naming one of them, and why it is unread, where it is.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct FoundAdvisories {
    pub lookup: String,
    pub named: Vec<FoundAdvisory>,
    pub unread: Option<String>,
}

/// One advisory naming a dependency's pins, as its lookup gave it.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct FoundAdvisory {
    pub advisory: String,
    pub aliases: Vec<String>,
    pub summary: Option<String>,
    pub withdrawn: Option<String>,
    pub link: String,
    pub pins: Vec<String>,
}

/// One release lookup's answer in a run: when it was asked, the pin it was
/// asked at, and the releases at or after that pin, or its failure.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct FoundLookup {
    pub lookup: String,
    pub asked_at: String,
    /// The pin it was asked at, none where the pin was unknown.
    pub pin: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub notes_lookup: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub releases: Option<Vec<FoundRelease>>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub failed: Option<String>,
}

/// One release a lookup listed, with its level against the pin the lookup
/// was asked at, and never its notes.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct FoundRelease {
    pub version: String,
    pub tag: String,
    pub date: Option<String>,
    pub link: String,
    pub prerelease: Option<bool>,
    pub withdrawn: bool,
    /// Its level against the answer's pin; none for the pin's own release
    /// and of an unknown pin.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub level: Option<Level>,
    /// The facts upstream states of it, each value as its JSON text. Among
    /// them, as [`BREAKING`], each version after the answer's pin and up to
    /// this one that its publisher says holds a breaking change.
    pub upstream_facts: BTreeMap<String, String>,
}

/// The upstream fact that keeps the versions that hold a breaking change:
/// a JSON list of their names, oldest first. It is a fact and no property
/// of its own, since the schema admits no other property, and an older
/// headwater on another host of the drive reads the event all the same.
const BREAKING: &str = "breaking";

impl FoundRelease {
    /// The release as a lookup lists it, with no notes: each upstream fact
    /// read back from its JSON text, and the versions that hold a breaking
    /// change taken from among them.
    pub fn listed(&self) -> Listed {
        let breaking: Vec<String> = self
            .upstream_facts
            .get(BREAKING)
            .and_then(|text| serde_json::from_str(text).ok())
            .unwrap_or_default();
        Listed {
            tag: self.tag.clone(),
            version: self.version.clone(),
            date: self.date.clone(),
            link: self.link.clone(),
            prerelease: self.prerelease,
            withdrawn: self.withdrawn,
            notes: None,
            upstream_facts: self
                .upstream_facts
                .iter()
                .filter(|(name, _)| *name != BREAKING)
                .map(|(name, text)| {
                    let value =
                        serde_json::from_str(text).unwrap_or_else(|_| Value::String(text.clone()));
                    (name.clone(), value)
                })
                .collect(),
            breaking: breaking
                .into_iter()
                .map(|version| BreakingVersion {
                    version,
                    notes: None,
                })
                .collect(),
            breaking_unread: vec![],
        }
    }
}

/// A person's word on one release of one dependency of a repository.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Acknowledgement {
    pub repository: String,
    /// The dependency's Package URL.
    pub identity: String,
    /// The release, in the dependency's normal spelling.
    pub version: String,
    pub word: Word,
    /// Who gave it, as the request named them.
    pub by: String,
    /// When it was given, in RFC 3339.
    pub at: String,
}

/// The word an acknowledgement gives a release.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Word {
    /// Left out of every report.
    Dismissed,
    /// Left out until a newer release that is not withdrawn is listed.
    Skipped,
    /// The word before it taken back.
    Withdrawn,
}

impl Word {
    /// The word as an event and a report spell it.
    pub fn as_str(self) -> &'static str {
        match self {
            Word::Dismissed => "dismissed",
            Word::Skipped => "skipped",
            Word::Withdrawn => "withdrawn",
        }
    }
}

/// The held state of one repository.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Held {
    /// What is held of each identity, by its Package URL.
    pub identities: BTreeMap<String, HeldIdentity>,
    /// Every acknowledgement given, oldest first: by when it was given, and
    /// of two at one time by its content, so the order never depends on
    /// which was folded first.
    pub acknowledgements: Vec<Acknowledgement>,
}

/// What is held of one identity: its scans, and each release lookup's
/// answer by the lookup's name.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct HeldIdentity {
    pub scans: Scans,
    pub lookups: BTreeMap<String, HeldLookup>,
}

/// An identity's newest scan, and when its last complete scan began.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize)]
pub struct Scans {
    pub newest: Option<NewestScan>,
    pub last_complete: Option<String>,
}

/// When a scan began, and whether every lookup asked about the identity
/// in it answered.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct NewestScan {
    pub began: String,
    pub complete: bool,
}

/// One release lookup's last answer for an identity, and its last failure
/// while that failure is later than the answer.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct HeldLookup {
    pub answer: Option<HeldAnswer>,
    pub failed: Option<Failure>,
}

/// A lookup's answer as it is kept, with when it was asked and the pin it
/// was asked at: the releases it listed at or after that pin, each with no
/// notes, since notes are kept on the host that read them. A report's
/// answer of it carries each release's notes as this host keeps them.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct HeldAnswer {
    pub asked_at: String,
    /// The pin it was asked at, none where the pin was unknown.
    pub pin: Option<String>,
    pub notes_lookup: Option<String>,
    pub releases: Vec<Listed>,
}

impl HeldAnswer {
    /// The answer's content, by which of two answers asked at one time the
    /// greater is kept: its JSON.
    pub fn content(&self) -> String {
        serde_json::to_string(self).unwrap_or_default()
    }
}

/// A lookup that was not reached, with why and when it was asked.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct Failure {
    pub asked_at: String,
    pub reason: String,
}

impl Failure {
    /// The failure's content, by which of two failures at one time the
    /// greater is kept: its JSON.
    pub fn content(&self) -> String {
        serde_json::to_string(self).unwrap_or_default()
    }
}

impl Acknowledgement {
    /// The acknowledgement's content, by which of two given at one time the
    /// one given later is decided: its JSON.
    pub fn content(&self) -> String {
        serde_json::to_string(self).unwrap_or_default()
    }

    /// Oldest first: by when it was given, as a time, then by content.
    pub fn oldest_first(a: &Acknowledgement, b: &Acknowledgement) -> Ordering {
        compare(&a.at, &b.at).then_with(|| a.content().cmp(&b.content()))
    }
}

impl FoundLookup {
    /// The lookup's answer as it is kept, where it answered.
    pub fn answer(&self) -> Option<HeldAnswer> {
        let releases = self.releases.as_ref()?;
        Some(HeldAnswer {
            asked_at: self.asked_at.clone(),
            pin: self.pin.clone(),
            notes_lookup: self.notes_lookup.clone(),
            releases: releases.iter().map(FoundRelease::listed).collect(),
        })
    }

    /// The lookup's failure, where it was not reached and gave no answer.
    pub fn failure(&self) -> Option<Failure> {
        if self.releases.is_some() {
            return None;
        }
        let reason = self.failed.as_ref()?;
        Some(Failure {
            asked_at: self.asked_at.clone(),
            reason: reason.clone(),
        })
    }

    /// Each version that the lookup could not read, where it failed since a
    /// version after the pin could not be read; none where it failed for
    /// any other reason, or answered.
    pub fn versions_not_read(&self) -> Vec<String> {
        self.failure()
            .map(|failure| versions_not_read(&failure.reason))
            .unwrap_or_default()
    }
}

/// What the drive's store holds of the versions of one identity that one
/// release lookup could not read, over every repository of the drive.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct UnreadVersions {
    /// Each version that a run could not read, with that run.
    pub runs: BTreeSet<UnreadRun>,
    /// The lookup's last answer for each repository that has one.
    pub answers: BTreeMap<String, HeldAnswer>,
}

/// One version that one run, of one repository, could not read.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct UnreadRun {
    pub repository: String,
    pub version: String,
    /// When the lookup was asked, in RFC 3339.
    pub asked_at: String,
}

/// When a run of the drive first could not read one of `unread`, by what
/// its store holds, `reads`: the earliest such run that no later answer
/// followed, and `now`, this run's own time, where there is none before it.
/// An answer follows a run where it was asked at a pin older than the
/// version and lists a release at or past it, since a run that could not
/// read the version would have held that release back.
pub fn since(rules: Rules, unread: &[UnreadVersion], reads: &UnreadVersions, now: &str) -> String {
    let names = |run: &UnreadRun| {
        unread.iter().any(|u| {
            u.version == run.version || rules.order(&u.version, &run.version) == Order::Same
        })
    };
    let followed = |run: &UnreadRun| {
        reads.answers.values().any(|answer| {
            compare(&answer.asked_at, &run.asked_at) == Ordering::Greater
                && answer
                    .pin
                    .as_deref()
                    .is_some_and(|pin| rules.order(pin, &run.version) == Order::Older)
                && answer.releases.iter().any(|l| {
                    matches!(
                        rules.order(&l.version, &run.version),
                        Order::Newer | Order::Same
                    )
                })
        })
    };
    reads
        .runs
        .iter()
        .filter(|run| time_of(&run.asked_at).is_some() && names(run) && !followed(run))
        .map(|run| run.asked_at.as_str())
        .chain([now])
        .min_by(|a, b| compare(a, b))
        .unwrap_or(now)
        .to_string()
}

impl Held {
    /// `recorded` folded in. A run's findings: for each dependency it
    /// scanned and each release lookup asked of it, the answer kept where
    /// it is later than the one held, a failure kept where it is later
    /// than both the failure and the answer held, the newest scan where it
    /// began later, and the last complete scan where it is complete and
    /// began later. An acknowledgement: kept beside every other. Each field
    /// keeps the later of two, so two events folded in either order give
    /// one held state.
    pub fn apply(&mut self, recorded: &Recorded) {
        match recorded {
            Recorded::Scanned(findings) => {
                for found in &findings.dependencies {
                    let Some(scanned) = &found.scanned else {
                        continue;
                    };
                    let held = self.identities.entry(found.identity.clone()).or_default();
                    held.scans.record(&findings.began, scanned.complete);
                    for asked in &found.lookups {
                        held.lookups
                            .entry(asked.lookup.clone())
                            .or_default()
                            .record(asked);
                    }
                }
            }
            Recorded::Acknowledged(acknowledgement) => {
                let at = self.acknowledgements.partition_point(|held| {
                    Acknowledgement::oldest_first(held, acknowledgement) != Ordering::Greater
                });
                self.acknowledgements.insert(at, acknowledgement.clone());
            }
        }
    }

    /// Whether every answer that `findings`, a run's of `reading`, gives of
    /// a dependency asked at each run is as held: the listing, or the
    /// failure's words, that the held state gives at the dependency's pin,
    /// whatever time each was asked. A run that found nothing else keeps
    /// nothing by writing it.
    pub fn holds_each_run(&self, reading: &Reading, findings: &Findings) -> bool {
        reading
            .deps
            .dependencies
            .iter()
            .zip(&findings.dependencies)
            .filter(|(dependency, _)| reading.asked_each_run(dependency))
            .all(|(dependency, found)| {
                let (rules, pin) = (reading.rules(dependency), reading.pin(dependency));
                let held = self.identities.get(&found.identity);
                found.lookups.iter().all(|asked| {
                    let mut now = HeldLookup::default();
                    now.record(asked);
                    let listing = |lookup: &HeldLookup| {
                        lookup
                            .answered(&asked.lookup, rules, &pin)
                            .map(|answered| answered.listing)
                    };
                    let before = held.and_then(|h| h.lookups.get(&asked.lookup));
                    before.and_then(listing) == listing(&now)
                })
            })
    }

    /// Each dependency of `reading` with the answers held for it of each
    /// release lookup the binding binds: the last listing with its time,
    /// or, where a failure is held after it, the failure with its time and
    /// the last listing beside it. A listing stands for the dependency only
    /// where the pin it was asked at is the dependency's pin now, or before
    /// it by the version order, and then gives the releases newer than the
    /// pin now and those whose order against it is undecided; an unknown
    /// pin takes only a listing of an unknown pin, whole. A dependency with
    /// none held has none.
    pub fn answers(&self, reading: &Reading) -> BTreeMap<Identity, Vec<Answered>> {
        let mut answers = BTreeMap::new();
        for dependency in &reading.deps.dependencies {
            let Some(held) = self.identities.get(&dependency.identity.to_string()) else {
                continue;
            };
            let pin = reading.pin(dependency);
            let rules = reading.rules(dependency);
            let given: Vec<Answered> = held
                .lookups
                .iter()
                .filter(|(lookup, _)| reading.config.binds_release_lookup(lookup))
                .filter_map(|(lookup, held)| held.answered(lookup, rules, &pin))
                .collect();
            if !given.is_empty() {
                answers.insert(dependency.identity.clone(), given);
            }
        }
        answers
    }
}

impl HeldAnswer {
    /// Whether the answer stands for a dependency pinned at `pin` now: its
    /// own pin is `pin` or before it, or both are unknown.
    pub fn stands_for(&self, rules: Rules, pin: &Pin) -> bool {
        match (&self.pin, pin) {
            (Some(asked), Pin::Known(now)) => {
                matches!(rules.order(asked, now), Order::Same | Order::Older)
            }
            (None, Pin::Unknown(_)) => true,
            (Some(_), Pin::Unknown(_)) | (None, Pin::Known(_)) => false,
        }
    }

    /// The answer as it stands for a dependency pinned at `pin` now: the
    /// releases newer than a known pin and those whose order against it is
    /// undecided, or every release of an unknown pin's answer; and of each,
    /// the versions after the pin that hold a breaking change.
    fn for_pin(&self, rules: Rules, pin: &Pin) -> HeldAnswer {
        let releases = match pin {
            Pin::Known(now) => self
                .releases
                .iter()
                .filter(|l| {
                    matches!(
                        rules.order(&l.version, now),
                        Order::Newer | Order::Undecided
                    )
                })
                .map(|l| Listed {
                    breaking: breaking_changes::since(rules, now, &l.version, &l.breaking)
                        .into_iter()
                        .cloned()
                        .collect(),
                    ..l.clone()
                })
                .collect(),
            Pin::Unknown(_) => self.releases.clone(),
        };
        HeldAnswer {
            releases,
            ..self.clone()
        }
    }
}

impl HeldIdentity {
    /// Whether what is held of the identity stands for a dependency pinned
    /// at `pin` now: it holds no listing of a lookup the binding binds, or
    /// one of them stands for the pin. One whose every listing was asked at
    /// a later pin, or at a pin of another kind, counts as never scanned.
    pub fn stands_for(&self, reading: &Reading, rules: Rules, pin: &Pin) -> bool {
        let mut kept = self
            .lookups
            .iter()
            .filter(|(lookup, _)| reading.config.binds_release_lookup(lookup))
            .filter_map(|(_, held)| held.answer.as_ref())
            .peekable();
        kept.peek().is_none() || kept.any(|answer| answer.stands_for(rules, pin))
    }
}

impl Scans {
    /// A scan that began at `began`, complete or not, folded in.
    pub fn record(&mut self, began: &str, complete: bool) {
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
                Some(held) => later(held, began.to_string(), String::as_str, String::clone),
            });
        }
    }
}

impl HeldLookup {
    /// What is held, as one answer of `lookup` for a dependency pinned at
    /// `pin` now: a listing only where it stands for the pin.
    fn answered(&self, lookup: &str, rules: Rules, pin: &Pin) -> Option<Answered> {
        let standing = self
            .answer
            .as_ref()
            .filter(|answer| answer.stands_for(rules, pin))
            .map(|answer| answer.for_pin(rules, pin));
        let notes_lookup = standing.as_ref().and_then(|a| a.notes_lookup.clone());
        match (&self.failed, &standing) {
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

    /// One run's answer or failure of the lookup folded in.
    pub fn record(&mut self, asked: &FoundLookup) {
        if let Some(given) = asked.answer() {
            self.answer = Some(match self.answer.take() {
                None => given,
                Some(held) => later(held, given, |a| &a.asked_at, HeldAnswer::content),
            });
        }
        if let Some(given) = asked.failure() {
            self.failed = Some(match self.failed.take() {
                None => given,
                Some(held) => later(held, given, |f| &f.asked_at, Failure::content),
            });
        }
        self.settle();
    }

    /// A failure never erases the answer, and is kept only while it is
    /// later than it: one at or before the answer is dropped.
    pub fn settle(&mut self) {
        if let (Some(failed), Some(answer)) = (&self.failed, &self.answer) {
            if compare(&failed.asked_at, &answer.asked_at) != Ordering::Greater {
                self.failed = None;
            }
        }
    }
}

/// One run's findings of the repository `repository` from `reading`,
/// begun at `began` by headwater `headwater`: each tier of `scanned`, the
/// tiers whose release lookups it asked, with whether each scan is
/// complete; and each dependency of the reading with its identity, labels,
/// tier, pin and advisories, as `advisories` answered them, and where its
/// tier was scanned or two tiers name it alike, each release lookup's
/// answer of `answers` with the releases at or after its pin, or its
/// failure; and so for a dependency asked at each run, whatever its tier.
/// A dependency is scanned completely where every release and advisory
/// lookup asked about it answered, and a tier where each of its
/// dependencies not asked at each run is, or, where it has none, each of
/// them all. The findings hold no notes.
pub fn findings(
    repository: &str,
    reading: &Reading,
    scanned: &BTreeSet<String>,
    answers: &BTreeMap<Identity, Vec<Answered>>,
    advisories: &BTreeMap<Identity, Vec<AdvisoryAnswered>>,
    began: &str,
    headwater: &str,
) -> Findings {
    let none = Vec::new();
    let dependencies: Vec<Found> = reading
        .deps
        .dependencies
        .iter()
        .map(|dependency| {
            let identity = &dependency.identity;
            let answered = answers.get(identity).unwrap_or(&none);
            let advised = advisories.get(identity).map_or(&[][..], Vec::as_slice);
            let (tier, unread, asked) = match reading.config.place(identity) {
                Placed::Tier { name, .. } => {
                    let asked = scanned.contains(&name) || reading.asked_each_run(dependency);
                    (Some(name), None, asked)
                }
                Placed::NamedAlike(names) => (None, Some(named_alike(&names)), true),
            };
            let pin = reading.pin(dependency);
            let rules = reading.rules(dependency);
            let complete = answered
                .iter()
                .all(|a| matches!(a.listing, Listing::Listed(_)))
                && advised
                    .iter()
                    .all(|a| matches!(a.answer, Advisories::Read(_)));
            Found {
                identity: identity.to_string(),
                labels: dependency.labels(),
                tier,
                pin: match &pin {
                    Pin::Known(version) => FoundPin {
                        version: Some(version.clone()),
                        unknown: None,
                    },
                    Pin::Unknown(why) => FoundPin {
                        version: None,
                        unknown: Some(why.clone()),
                    },
                },
                unread,
                scanned: asked.then_some(FoundScan { complete }),
                advisories: found_advisories(dependency, rules, advised),
                lookups: if asked {
                    answered
                        .iter()
                        .map(|a| found_lookup(rules, &pin, a))
                        .collect()
                } else {
                    vec![]
                },
            }
        })
        .collect();
    let tiers = scanned
        .iter()
        .map(|name| {
            let members: Vec<(bool, bool)> = reading
                .deps
                .dependencies
                .iter()
                .zip(&dependencies)
                .filter(|(_, found)| found.tier.as_ref() == Some(name))
                .map(|(dependency, found)| {
                    (
                        reading.asked_each_run(dependency),
                        found.scanned.as_ref().is_some_and(|s| s.complete),
                    )
                })
                .collect();
            let all_each_run = members.iter().all(|(each_run, _)| *each_run);
            TierFound {
                name: name.clone(),
                complete: members
                    .iter()
                    .filter(|(each_run, _)| all_each_run || !each_run)
                    .all(|(_, complete)| *complete),
            }
        })
        .collect();
    Findings {
        repository: repository.to_string(),
        began: began.to_string(),
        commit: reading.state.commit.clone(),
        uncommitted: reading.state.changes,
        headwater: headwater.to_string(),
        tiers,
        dependencies,
    }
}

/// Each advisory lookup's answer of `dependency`'s pins, as a report reads
/// them: the advisories each names, and why it is unread, where it is.
fn found_advisories(
    dependency: &Dependency,
    rules: Rules,
    advised: &[AdvisoryAnswered],
) -> Vec<FoundAdvisories> {
    let report = advisories_report(dependency, rules, advised);
    report
        .lookups
        .iter()
        .map(|lookup| FoundAdvisories {
            lookup: lookup.lookup.clone(),
            named: report
                .named
                .iter()
                .filter(|named| named.lookup == lookup.lookup)
                .map(|named| FoundAdvisory {
                    advisory: named.advisory.clone(),
                    aliases: named.aliases.clone(),
                    summary: named.summary.clone(),
                    withdrawn: named.withdrawn.clone(),
                    link: named.link.clone(),
                    pins: named.pins.clone(),
                })
                .collect(),
            unread: lookup.reason.clone(),
        })
        .collect()
}

/// One release lookup's answer of a dependency pinned at `pin`, ordered by
/// `rules`, as a run's findings keep it: the releases at or after a known
/// pin, those whose order against it is undecided among them, each with
/// its level against the pin, the pin's own with none; of an unknown pin,
/// the lookup's newest release alone; or its failure. No release keeps its
/// notes.
fn found_lookup(rules: Rules, pin: &Pin, answered: &Answered) -> FoundLookup {
    let (releases, failed) = match &answered.listing {
        Listing::Unreached(reason) => (None, Some(reason.clone())),
        Listing::Listed(listed) => {
            let kept: Vec<FoundRelease> = match pin {
                Pin::Known(pin) => listed
                    .iter()
                    .filter(|l| rules.order(&l.version, pin) != Order::Older)
                    .map(|l| found_release(rules, Some(pin), l))
                    .collect(),
                Pin::Unknown(_) => newest(rules, listed)
                    .map(|l| found_release(rules, None, l))
                    .into_iter()
                    .collect(),
            };
            (Some(kept), None)
        }
    };
    FoundLookup {
        lookup: answered.lookup.clone(),
        asked_at: answered.asked_at.clone(),
        pin: pin.version().map(str::to_string),
        notes_lookup: answered.notes_lookup.clone(),
        releases,
        failed,
    }
}

/// The newest of `listed` that the rules read, none where they read none.
fn newest(rules: Rules, listed: &[Listed]) -> Option<&Listed> {
    listed
        .iter()
        .filter(|l| rules.reads(&l.version))
        .max_by(|a, b| match rules.order(&a.version, &b.version) {
            Order::Newer => Ordering::Greater,
            Order::Older => Ordering::Less,
            Order::Same | Order::Undecided => b.version.cmp(&a.version),
        })
}

/// `listed` as a run's findings keep it, with its level against `pin`:
/// none for the pin's own release and of an unknown pin; and with the
/// versions since the pin that hold a breaking change among its upstream
/// facts, where there are any.
fn found_release(rules: Rules, pin: Option<&str>, listed: &Listed) -> FoundRelease {
    let prerelease = listed
        .prerelease
        .unwrap_or_else(|| rules.marks_prerelease(&listed.version));
    let level = pin
        .filter(|pin| rules.order(&listed.version, pin) != Order::Same)
        .map(|pin| level(rules, pin, &listed.version, prerelease, &listed.breaking));
    let breaking: Vec<&str> = pin
        .map(|pin| breaking_changes::since(rules, pin, &listed.version, &listed.breaking))
        .into_iter()
        .flatten()
        .map(|b| b.version.as_str())
        .collect();
    let breaking =
        (!breaking.is_empty()).then(|| (BREAKING.to_string(), Value::from(breaking).to_string()));
    FoundRelease {
        version: listed.version.clone(),
        tag: listed.tag.clone(),
        date: listed.date.clone(),
        link: listed.link.clone(),
        prerelease: listed.prerelease,
        withdrawn: listed.withdrawn,
        level,
        upstream_facts: listed
            .upstream_facts
            .iter()
            .map(|(name, value)| (name.clone(), value.to_string()))
            .chain(breaking)
            .collect(),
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
    /// cadence, in UTC. None of a tier whose every dependency is asked at
    /// each run, which is always due.
    pub due_at: Option<String>,
}

/// Each tier of `reading` as it stands at `at` by the scans `held` keeps
/// of its dependencies. A tier is due where one of its dependencies has no
/// scan held, or none that stands for its pin now, where one's newest scan
/// was incomplete, where `at` is at or
/// past its last complete scan plus its cadence, or where it names a
/// dependency another tier names alike, which stays due while they do.
/// A dependency asked at each run has no cadence, so a tier's scans are
/// read from its others; a tier that has no other is due at every run.
/// Due is read from the identities' scans each time it is asked, never
/// kept by a tier's name, so two checkouts whose tiers differ each find
/// their own tiers due from one held state.
pub fn tiers(reading: &Reading, held: &Held, at: &str) -> BTreeMap<String, TierScans> {
    #[derive(Default)]
    struct Members<'a> {
        scans: Vec<Option<&'a Scans>>,
        each_run: Vec<Option<&'a Scans>>,
        alike: bool,
    }
    let mut members: BTreeMap<String, Members> = BTreeMap::new();
    for dependency in &reading.deps.dependencies {
        let (rules, pin) = (reading.rules(dependency), reading.pin(dependency));
        let scans = held
            .identities
            .get(&dependency.identity.to_string())
            .filter(|h| h.stands_for(reading, rules, &pin))
            .map(|h| &h.scans);
        match reading.config.place(&dependency.identity) {
            Placed::Tier { name, .. } => {
                let members = members.entry(name).or_default();
                if reading.asked_each_run(dependency) {
                    members.each_run.push(scans);
                } else {
                    members.scans.push(scans);
                }
            }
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
            let always = members.scans.is_empty();
            let scans = if always {
                members.each_run
            } else {
                members.scans
            };
            let newest: Vec<Option<&NewestScan>> = scans
                .iter()
                .map(|s| s.and_then(|s| s.newest.as_ref()))
                .collect();
            let latest = newest
                .iter()
                .flatten()
                .map(|n| n.began.as_str())
                .max_by(|a, b| compare(a, b).then_with(|| a.cmp(b)))
                .map(str::to_string);
            let lasts: Option<Vec<&str>> = scans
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
            let due = always || members.alike || never || incomplete || passed;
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

/// The tiers of `reading` that a cadence makes due: each that holds a
/// dependency not asked at each run, or one that another tier names alike.
/// Any other is asked at every run and never scanned by its cadence.
pub fn by_cadence(reading: &Reading) -> BTreeSet<String> {
    let mut tiers = BTreeSet::new();
    for dependency in &reading.deps.dependencies {
        match reading.config.place(&dependency.identity) {
            Placed::Tier { name, .. } if !reading.asked_each_run(dependency) => {
                tiers.insert(name);
            }
            Placed::Tier { .. } => {}
            Placed::NamedAlike(names) => tiers.extend(names),
        }
    }
    tiers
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
/// one time, the one whose content is greater, so the choice never depends
/// on which was folded first.
fn later<T>(held: T, given: T, at: impl Fn(&T) -> &str, content: impl Fn(&T) -> String) -> T {
    let key = |value: &T| (time_of(at(value)), content(value));
    if key(&given) > key(&held) {
        given
    } else {
        held
    }
}
