//! The derivation: a report from one reading and what the lookups
//! answered. It reaches no lookup and writes nothing; the same reading,
//! answers and options give the same report, byte for byte, whoever asks
//! and through whichever surface.

use std::cmp::Ordering;
use std::collections::{BTreeMap, BTreeSet};

use serde::Serialize;
use serde_json::{json, Map, Value};
use sha2::{Digest, Sha256};

use crate::breaking_changes::{self, BreakingChange, Withheld};
use crate::config::Placed;
use crate::declaration::{Declaration, Dependency, Pin, Unread};
use crate::held::{time_of, Acknowledgement, HeldAnswer, TierScans, Word};
use crate::host_steps::{steps_named, HostSteps, NamedStep, UnreadNotes};
use crate::identity::Identity;
use crate::reading::{Reading, RepositoryState};
use crate::release_files::MissingFile;
use crate::seams::{
    Advisories, Advisory, BreakingVersion, Listed, Listing, NotesAnswer, Severity, UnreadVersion,
};
use crate::version::{Level, Order, Rules};

/// What the asker chose.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Options {
    /// The leading portion of each release's notes to give, in bytes, cut
    /// at the end of a line; whole where none.
    pub notes_bytes: Option<usize>,
    /// When the report was asked for, in RFC 3339.
    pub asked_at: String,
    /// The tree of the headwater that derived the report, one of the
    /// things an answer depends on (32).
    pub headwater: String,
    /// Whether the report is the one the pins alone decide: every release
    /// held as though no acknowledgement had been given, and none counted
    /// as left out by one (23).
    pub disregard_acknowledgements: bool,
}

/// One lookup's answer for one identity, by the lookup's name, with when
/// it was asked, and the last listing held beside it where it failed.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Answered {
    pub lookup: String,
    pub notes_lookup: Option<String>,
    pub listing: Listing,
    /// When the answer was asked, in RFC 3339.
    pub asked_at: String,
    /// The lookup's last listing and its time, where `listing` is a
    /// failure and an earlier listing is held.
    pub held: Option<HeldAnswer>,
}

/// One advisory lookup's answer for one identity at one version, by the
/// lookup's name.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct AdvisoryAnswered {
    pub lookup: String,
    pub version: String,
    pub answer: Advisories,
}

/// What a run did by its held state: each tier's scans as they stand once
/// its answers are recorded, the tiers whose release lookups it asked,
/// and the held state's account.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct RunAccount {
    pub tiers: BTreeMap<String, TierScans>,
    pub asked: BTreeSet<String>,
    pub held: HeldReport,
    /// Every acknowledgement the held state keeps of the repository's
    /// releases, oldest first.
    pub acknowledgements: Vec<Acknowledgement>,
    /// The release that the run held back from a dependency, by its
    /// identity, since a version after the pin could not be read.
    pub held_back: BTreeMap<Identity, Withheld>,
    /// The files of a newer version, by its dependency's identity and the
    /// version as its lookup spells it, that were not shown to be there when
    /// the run asked.
    pub missing_files: BTreeMap<(Identity, String), Vec<MissingFile>>,
    /// What each advisory lookup answered of each release of a dependency
    /// whose pin an advisory names, by the dependency's identity.
    pub release_advisories: BTreeMap<Identity, Vec<AdvisoryAnswered>>,
}

/// Where the held state is kept, the drive, the store and the repository
/// it is kept for, whether it was read and whether this run wrote it, with
/// why where it was not read or not written.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize)]
pub struct HeldReport {
    /// Where the held state is kept: the store's id.
    pub place: Option<String>,
    /// The drive whose store keeps it.
    pub drive: Option<String>,
    /// The store, `headwater_<drive>`.
    pub store: Option<String>,
    /// The repository of the drive it is kept for, none where the
    /// checkout names none.
    pub repository: Option<String>,
    pub read: bool,
    pub written: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub reason: Option<String>,
}

/// The lookups asked and the descriptions read, as a report names them.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize)]
pub struct BindingReport {
    pub dependency_descriptions: Vec<String>,
    pub release_lookups: Vec<String>,
    pub notes_lookups: Vec<String>,
    pub advisory_lookups: Vec<String>,
}

/// The answer of a scan: one form a program reads, the same for every
/// surface, which only ever gains fields from the version that gives a
/// tier's `cadence_seconds` on.
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct Report {
    pub answer: &'static str,
    /// The tree of the headwater that derived the report (32).
    pub headwater: String,
    pub repository: RepositoryState,
    pub asked_at: String,
    pub held: HeldReport,
    pub binding: BindingReport,
    /// Declarations that could not be read, whatever tiers were asked.
    pub unread_declarations: Vec<Unread>,
    /// Dependencies two tiers name alike, reported unread.
    pub unplaced: Vec<DependencyReport>,
    pub tiers: Vec<TierReport>,
}

/// One tier and its dependencies. Its cadence is a number of seconds in
/// JSON, whose field names the unit, and as the file spells it in text
/// (a-length-of-time-is-a-whole-number-and-one-unit).
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct TierReport {
    pub name: String,
    /// The cadence as the file spells it, which the JSON leaves out.
    #[serde(skip)]
    pub cadence: String,
    pub cadence_seconds: i64,
    pub prereleases: bool,
    /// Whether this run asked the tier's release lookups.
    pub asked: bool,
    /// When the newest scan of one of its dependencies began.
    pub newest_scan: Option<String>,
    /// When its last complete scan began.
    pub last_complete_scan: Option<String>,
    /// Whether it is due at the time the report was asked.
    pub due: bool,
    /// When it falls due, where it is not.
    pub due_at: Option<String>,
    pub dependencies: Vec<DependencyReport>,
}

#[derive(Clone, Debug, PartialEq, Serialize)]
#[serde(tag = "status", rename_all = "snake_case")]
pub enum Status {
    Read,
    Unread { reason: String },
    KnownToNoLookup,
}

#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct PinReport {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub version: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub unknown: Option<String>,
}

#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct LookupReport {
    pub lookup: String,
    pub answer: &'static str,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub releases: Option<usize>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub reason: Option<String>,
    /// When the answer given was asked.
    pub asked_at: String,
    /// The last listing held beside a failure, whose releases the report
    /// gives.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub held: Option<HeldListing>,
}

/// A listing held from an earlier run: when it was asked, and how many
/// releases it listed.
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct HeldListing {
    pub asked_at: String,
    pub releases: usize,
}

/// How a dependency's advisories were read: whether it is affected only
/// where they were, else why they could not be, never not affected then.
#[derive(Clone, Debug, PartialEq, Serialize)]
#[serde(tag = "status", rename_all = "snake_case")]
pub enum AdvisoriesStatus {
    Read { affected: bool },
    Unread { reason: String },
    KnownToNoLookup,
    PinUnknown,
}

/// One advisory lookup's account of a dependency: the versions it was
/// asked about, and whether it answered.
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct AdvisoryLookupReport {
    pub lookup: String,
    pub answer: &'static str,
    pub versions: Vec<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub reason: Option<String>,
}

/// One advisory naming a dependency's pins, as its lookup gave it, once
/// per lookup.
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct NamedAdvisory {
    pub advisory: String,
    pub aliases: Vec<String>,
    pub summary: Option<String>,
    pub severity: Vec<Severity>,
    pub database_severity: Option<String>,
    pub withdrawn: Option<String>,
    pub link: String,
    pub lookup: String,
    /// The dependency's pins it names, in version order.
    pub pins: Vec<String>,
}

impl NamedAdvisory {
    /// Whether `still`, which names a release, is this advisory or another
    /// database's of the same weakness, by their aliases, and not withdrawn.
    fn stands_in(&self, still: &Advisory) -> bool {
        let is_named = |id: &String| *id == still.id || still.aliases.contains(id);
        still.withdrawn.is_none() && (is_named(&self.advisory) || self.aliases.iter().any(is_named))
    }
}

/// A dependency's advisories.
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct AdvisoriesReport {
    #[serde(flatten)]
    pub status: AdvisoriesStatus,
    pub lookups: Vec<AdvisoryLookupReport>,
    /// Each advisory naming one of its pins, ordered by its identity.
    pub named: Vec<NamedAdvisory>,
}

impl AdvisoriesReport {
    /// The `advisories` fact of the release `version`: the identities of the
    /// advisories that it fixes, those not withdrawn that name a pin it
    /// would replace and, by `released`, the lookups' answers of the
    /// dependency's releases, no longer name it; else a word a recorder's
    /// rule can match, never a list of no values, which weir refuses. It is
    /// `unread` where an advisory names such a pin and its lookup did not
    /// answer of the release. The default rules leave each of these words
    /// out where a rule is for a release that fixes an advisory.
    pub fn fact(&self, version: &str, rules: Rules, released: &[AdvisoryAnswered]) -> Value {
        match &self.status {
            AdvisoriesStatus::Read { .. } => {
                let replaces =
                    |pin: &String| !matches!(rules.order(version, pin), Order::Same | Order::Older);
                let mut ids: Vec<&str> = Vec::new();
                for advisory in &self.named {
                    if advisory.withdrawn.is_some() || !advisory.pins.iter().any(replaces) {
                        continue;
                    }
                    let answer = released
                        .iter()
                        .find(|a| a.lookup == advisory.lookup && a.version == version)
                        .map(|a| &a.answer);
                    let Some(Advisories::Read(naming)) = answer else {
                        return json!("unread");
                    };
                    if !naming.iter().any(|still| advisory.stands_in(still)) {
                        ids.push(&advisory.advisory);
                    }
                }
                ids.dedup();
                if ids.is_empty() {
                    json!("none")
                } else {
                    json!(ids)
                }
            }
            AdvisoriesStatus::Unread { .. } => json!("unread"),
            AdvisoriesStatus::KnownToNoLookup => json!("known to no lookup"),
            AdvisoriesStatus::PinUnknown => json!("pin unknown"),
        }
    }
}

#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct DependencyReport {
    pub identity: Identity,
    pub labels: Vec<String>,
    /// Its tier, or none where two tiers name it alike.
    pub tier: Option<String>,
    /// Whether `[updates] ignore` names it, so that the repository takes no
    /// update of it; it is reported whole all the same, since the pin
    /// alone decides what is new.
    pub ignored: bool,
    #[serde(flatten)]
    pub status: Status,
    pub declarations: Vec<Declaration>,
    pub pin: PinReport,
    pub lookups: Vec<LookupReport>,
    pub advisories: AdvisoriesReport,
    /// Every release newer than the pin: null where the pin is unknown or
    /// no lookup that knows it answered, never an empty list then, so an
    /// unknown pin never reads as having nothing newer.
    pub newer: Option<Vec<ReleaseReport>>,
    /// Releases whose order against the pin is undecided, given beside the
    /// newer ones and never left out.
    pub undecided: Vec<ReleaseReport>,
    /// The release held back, since a version after the pin could not be
    /// read: never among the newer ones, and null where none is.
    pub held_back: Option<HeldBack>,
    /// The newest release listed, given where the pin is unknown.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub newest: Option<ReleaseReport>,
    /// Newer prereleases a report does not hold, since neither the pin
    /// nor the tier asks for them.
    pub prereleases_left_out: usize,
    /// The releases its acknowledgements leave out of the report.
    pub left_out_by_acknowledgements: usize,
    /// Every acknowledgement given of its releases, oldest first, whether
    /// or not its release is still in any report (24).
    pub acknowledgements: Vec<AcknowledgementReport>,
}

/// A release held back from a dependency, since `lookup` could not read
/// whether each version of `unread` holds a breaking change.
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct HeldBack {
    /// The release, at level undecided whatever its number and whatever
    /// another version breaks: nobody knows yet what it holds.
    pub release: ReleaseReport,
    pub lookup: String,
    /// Each version since the pin that could not be read, oldest first,
    /// with why.
    pub unread: Vec<UnreadVersion>,
    /// When a run of the drive first could not read one of them, in
    /// RFC 3339.
    pub first_unread_at: String,
}

/// One acknowledgement of a release of a dependency, as given.
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct AcknowledgementReport {
    pub version: String,
    pub word: Word,
    pub by: String,
    pub at: String,
}

#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct RangeMark {
    pub declaration: String,
    pub range: String,
    pub inside: bool,
}

#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct NotesReport {
    pub lookup: String,
    pub state: &'static str,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub text: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub bytes: Option<usize>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub sha256: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub whole: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub reason: Option<String>,
}

/// One lookup's account of a release, given as that lookup gave it.
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct Attested {
    pub lookup: String,
    pub tag: String,
    pub date: Option<String>,
    pub link: String,
    pub withdrawn: bool,
}

#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct ReleaseReport {
    /// The release's identity, for ever.
    pub release: String,
    pub version: String,
    pub level: Level,
    pub prerelease: bool,
    pub date: Option<String>,
    pub link: String,
    pub withdrawn: bool,
    pub attested: Vec<Attested>,
    pub ranges: Vec<RangeMark>,
    pub notes: Vec<NotesReport>,
    /// headwater's own facts of the release, for a program to match.
    pub facts: Map<String, Value>,
    /// What upstream states of it, apart, by lookup.
    pub upstream_facts: BTreeMap<String, BTreeMap<String, Value>>,
    /// The steps that a host takes by hand, named by the notes of each
    /// release from the pin up to this one; none for a release that is not
    /// newer than a known pin.
    pub host_steps: Option<HostSteps>,
    /// Each version after the pin and up to this one that holds a breaking
    /// change, oldest first, with the lines of its notes that say what
    /// broke: any makes the level major. None of a release that is not
    /// newer than a known pin.
    pub breaking_changes: Vec<BreakingChange>,
    /// Each file of it that an archive input of the repository would name
    /// and that was not shown to be there when the run asked: none where it
    /// asked for none, and none of a release that is not newer than a known
    /// pin.
    pub missing_files: Vec<MissingFile>,
    /// Whether it was skipped, and is held beside a newer release that is
    /// not withdrawn (21).
    pub skipped: bool,
}

/// The report of `reading` from `answers`, each identity's release
/// lookups' answers, and `advisories`, each identity's advisory lookups'
/// answers by version, with `run`'s account of each tier's scans and of
/// its held state; an identity with no answer of a kind is known to no
/// lookup of that kind.
pub fn derive(
    reading: &Reading,
    answers: &BTreeMap<Identity, Vec<Answered>>,
    advisories: &BTreeMap<Identity, Vec<AdvisoryAnswered>>,
    run: &RunAccount,
    options: &Options,
) -> Report {
    let mut tiers: BTreeMap<String, TierReport> = BTreeMap::new();
    let mut unplaced = Vec::new();
    for dependency in &reading.deps.dependencies {
        let none = Vec::new();
        let answered = Lookups {
            answered: answers.get(&dependency.identity).unwrap_or(&none),
            withheld: run.held_back.get(&dependency.identity),
            missing_files: &run.missing_files,
            released: run
                .release_advisories
                .get(&dependency.identity)
                .map_or(&[], Vec::as_slice),
        };
        let none = Vec::new();
        let advised = advisories.get(&dependency.identity).unwrap_or(&none);
        let advisories = advisories_report(dependency, reading.rules(dependency), advised);
        let identity = dependency.identity.to_string();
        let given: Vec<&Acknowledgement> = run
            .acknowledgements
            .iter()
            .filter(|a| a.identity == identity)
            .collect();
        let decided = |report: &mut DependencyReport| {
            acknowledged(
                report,
                reading.rules(dependency),
                &given,
                options.disregard_acknowledgements,
            );
        };
        match reading.config.place(&dependency.identity) {
            Placed::Tier { name, prereleases } => {
                let mut report = dependency_report(
                    reading,
                    dependency,
                    Some(&name),
                    prereleases,
                    answered,
                    advisories,
                    options,
                );
                decided(&mut report);
                tiers
                    .entry(name.clone())
                    .or_insert_with(|| {
                        let scans = run.tiers.get(&name);
                        TierReport {
                            cadence: reading.config.cadence(&name).to_string(),
                            cadence_seconds: reading
                                .config
                                .cadence_length(&name)
                                .expect("a file that is read holds lengths of time")
                                .whole_seconds(),
                            prereleases,
                            asked: run.asked.contains(&name),
                            newest_scan: scans.and_then(|s| s.newest.clone()),
                            last_complete_scan: scans.and_then(|s| s.last_complete.clone()),
                            due: scans.is_none_or(|s| s.due),
                            due_at: scans.and_then(|s| s.due_at.clone()),
                            name,
                            dependencies: vec![],
                        }
                    })
                    .dependencies
                    .push(report);
            }
            Placed::NamedAlike(names) => {
                let mut report = dependency_report(
                    reading, dependency, None, false, answered, advisories, options,
                );
                decided(&mut report);
                report.status = Status::Unread {
                    reason: named_alike(&names),
                };
                unplaced.push(report);
            }
        }
    }
    let lookups: Vec<&Answered> = answers.values().flatten().collect();
    let mut release_lookups: Vec<String> = lookups.iter().map(|a| a.lookup.clone()).collect();
    release_lookups.sort();
    release_lookups.dedup();
    let mut notes_lookups: Vec<String> = lookups
        .iter()
        .filter_map(|a| a.notes_lookup.clone())
        .collect();
    notes_lookups.sort();
    notes_lookups.dedup();
    let mut advisory_lookups: Vec<String> = advisories
        .values()
        .flatten()
        .map(|a| a.lookup.clone())
        .collect();
    advisory_lookups.sort();
    advisory_lookups.dedup();
    Report {
        answer: "scan",
        headwater: options.headwater.clone(),
        repository: reading.state.clone(),
        asked_at: options.asked_at.clone(),
        held: run.held.clone(),
        binding: BindingReport {
            dependency_descriptions: reading.descriptions.clone(),
            release_lookups,
            notes_lookups,
            advisory_lookups,
        },
        unread_declarations: reading.deps.unread.clone(),
        unplaced,
        tiers: tiers.into_values().collect(),
    }
}

/// Why a dependency two tiers name alike is unread.
pub(crate) fn named_alike(names: &[String]) -> String {
    format!("named alike by the tiers {} (57)", names.join(" and "))
}

/// A release as every lookup that lists it gave it, merged by version:
/// one release carrying each lookup's account, never one chosen.
struct Merged<'a> {
    version: String,
    accounts: Vec<(&'a Answered, &'a Listed)>,
}

/// What the release lookups gave of one dependency: each one's answer, the
/// release that the run held back, the run's missing files, and what the
/// advisory lookups answered of its releases.
#[derive(Clone, Copy)]
struct Lookups<'a> {
    answered: &'a [Answered],
    withheld: Option<&'a Withheld>,
    missing_files: &'a BTreeMap<(Identity, String), Vec<MissingFile>>,
    released: &'a [AdvisoryAnswered],
}

fn dependency_report(
    reading: &Reading,
    dependency: &Dependency,
    tier: Option<&str>,
    tier_prereleases: bool,
    Lookups {
        answered,
        withheld,
        missing_files,
        released,
    }: Lookups<'_>,
    advisories: AdvisoriesReport,
    options: &Options,
) -> DependencyReport {
    let pin = reading.pin(dependency);
    let labels = dependency.labels();
    let lookups: Vec<LookupReport> = answered
        .iter()
        .map(|a| {
            let (answer, releases, reason) = match &a.listing {
                Listing::Listed(releases) => ("listed", Some(releases.len()), None),
                Listing::Unreached(reason) => ("unreached", None, Some(reason.clone())),
            };
            LookupReport {
                lookup: a.lookup.clone(),
                answer,
                releases,
                reason,
                asked_at: a.asked_at.clone(),
                held: a.held.as_ref().map(|h| HeldListing {
                    asked_at: h.asked_at.clone(),
                    releases: h.releases.len(),
                }),
            }
        })
        .collect();
    // Unread where any lookup asked, release or advisory, was not reached,
    // naming each; known to no lookup where no release lookup was asked.
    let mut unreached: Vec<String> = answered
        .iter()
        .filter_map(|a| match &a.listing {
            Listing::Unreached(reason) => Some(format!("{}: {reason}", a.lookup)),
            Listing::Listed(_) => None,
        })
        .collect();
    if let AdvisoriesStatus::Unread { reason } = &advisories.status {
        unreached.push(reason.clone());
    }
    for answered in released {
        if let Advisories::Unreached(why) = &answered.answer {
            let reason = format!("{}: {why}", answered.lookup);
            if !unreached.contains(&reason) {
                unreached.push(reason);
            }
        }
    }
    let status = if !unreached.is_empty() {
        Status::Unread {
            reason: unreached.join("; "),
        }
    } else if answered.is_empty() {
        Status::KnownToNoLookup
    } else {
        Status::Read
    };
    // Each lookup's releases: those it listed in this answer, else those of
    // its last listing held beside a failure, so a failure never hides
    // what the lookup listed before.
    let listings: Vec<(&Answered, &Vec<Listed>)> = answered
        .iter()
        .filter_map(|a| match &a.listing {
            Listing::Listed(releases) => Some((a, releases)),
            Listing::Unreached(_) => a.held.as_ref().map(|h| (a, &h.releases)),
        })
        .collect();
    let any_listed = !listings.is_empty();

    let mut merged: Vec<Merged> = Vec::new();
    for (a, releases) in listings {
        for listed in releases {
            match merged.iter_mut().find(|m| m.version == listed.version) {
                Some(m) => m.accounts.push((a, listed)),
                None => merged.push(Merged {
                    version: listed.version.clone(),
                    accounts: vec![(a, listed)],
                }),
            }
        }
    }

    let rules = reading.rules(dependency);
    let context = Context {
        rules,
        dependency,
        labels: &labels,
        tier,
        pin: pin.version(),
        advisories: &advisories,
        released,
        options,
    };
    let mut newer = Vec::new();
    let mut undecided = Vec::new();
    let mut prereleases_left_out = 0;
    let mut held_back = None;
    if let Pin::Known(pin_version) = &pin {
        let pin_is_prerelease = rules.marks_prerelease(pin_version);
        // A release's place against the pin: on a branch, which orders no
        // two commits, each listed release that is not the pin is newer,
        // as the branch lookup lists the head alone; otherwise by the
        // dependency's version rules.
        let on_branch = reading.on_branch(dependency);
        let order = |version: &str| match (on_branch, version == pin_version.as_str()) {
            (true, true) => Order::Same,
            (true, false) => Order::Newer,
            (false, _) => rules.order(version, pin_version),
        };
        // Each listed release newer than the pin, held or not, oldest first,
        // with the steps its notes name, read once from the notes whole.
        let mut since_pin: Vec<ReleaseSteps> = merged
            .iter()
            .filter(|m| matches!(order(&m.version), Order::Newer))
            .map(release_steps)
            .collect();
        since_pin.sort_by(|a, b| oldest_first(rules, a.version, b.version));
        for m in &merged {
            let release = context.release(m);
            match order(&m.version) {
                Order::Newer if release.prerelease && !(pin_is_prerelease || tier_prereleases) => {
                    prereleases_left_out += 1
                }
                Order::Newer => newer.push(ReleaseReport {
                    host_steps: Some(host_steps(rules, &since_pin, &m.version)),
                    missing_files: missing_files
                        .get(&(dependency.identity.clone(), m.version.clone()))
                        .cloned()
                        .unwrap_or_default(),
                    ..release
                }),
                Order::Undecided => undecided.push(release),
                Order::Same | Order::Older => {}
            }
        }
        // None where the last answer gives the release, so that it stands
        // among those above, or is left out of them by its own rule.
        let given = |w: &&Withheld| {
            merged.iter().any(|m| {
                m.version == w.release.version
                    || rules.order(&m.version, &w.release.version) == Order::Same
            })
        };
        if let Some(withheld) = withheld.filter(|w| !given(w)) {
            let one = context.held_back(withheld);
            if one.release.prerelease && !(pin_is_prerelease || tier_prereleases) {
                prereleases_left_out += 1;
            } else {
                held_back = Some(one);
            }
        }
    }
    newer.sort_by(|a, b| newest_first(rules, &a.version, &b.version));
    undecided.sort_by(|a, b| a.version.cmp(&b.version));
    let newest = match &pin {
        Pin::Unknown(_) => merged
            .iter()
            .filter(|m| rules.reads(&m.version))
            .max_by(|a, b| newest_first(rules, &b.version, &a.version))
            .map(|m| context.release(m)),
        Pin::Known(_) => None,
    };
    DependencyReport {
        identity: dependency.identity.clone(),
        labels,
        tier: tier.map(str::to_string),
        ignored: reading.config.ignores(&dependency.identity),
        status,
        declarations: dependency.declarations.clone(),
        pin: match &pin {
            Pin::Known(version) => PinReport {
                version: Some(version.clone()),
                unknown: None,
            },
            Pin::Unknown(why) => PinReport {
                version: None,
                unknown: Some(why.clone()),
            },
        },
        lookups,
        advisories,
        newer: (matches!(pin, Pin::Known(_)) && any_listed).then_some(newer),
        undecided,
        held_back,
        newest,
        prereleases_left_out,
        left_out_by_acknowledgements: 0,
        acknowledgements: vec![],
    }
}

/// `report` with the acknowledgements `given` of its dependency applied,
/// each release decided by its latest acknowledgement, by when it was
/// given and of two at one time by its content: a dismissed release left
/// out; a skipped one left out until a release newer than it, listed and
/// not withdrawn, is held, and then held marked skipped; and the count of
/// those left out. A withdrawal leaves its release as though no
/// acknowledgement had been given. Every acknowledgement is given, oldest
/// first; with `disregard`, none leaves a release out (23). No
/// acknowledgement touches a pin, a version's order or an advisory (22).
fn acknowledged(
    report: &mut DependencyReport,
    rules: Rules,
    given: &[&Acknowledgement],
    disregard: bool,
) {
    let mut oldest_first = given.to_vec();
    oldest_first.sort_by(|a, b| Acknowledgement::oldest_first(a, b));
    report.acknowledgements = oldest_first
        .iter()
        .map(|a| AcknowledgementReport {
            version: a.version.clone(),
            word: a.word,
            by: a.by.clone(),
            at: a.at.clone(),
        })
        .collect();
    if disregard {
        return;
    }
    let same = |a: &str, b: &str| a == b || rules.order(a, b) == Order::Same;
    // The deciding word of a version: its latest acknowledgement's, none
    // where that is a withdrawal.
    let word = |version: &str| -> Option<Word> {
        oldest_first
            .iter()
            .filter(|a| same(&a.version, version))
            .max_by(|a, b| {
                time_of(&a.at)
                    .cmp(&time_of(&b.at))
                    .then_with(|| a.content().cmp(&b.content()))
            })
            .map(|a| a.word)
            .filter(|word| *word != Word::Withdrawn)
    };
    let listed: Vec<(String, bool)> = report
        .newer
        .iter()
        .flatten()
        .chain(&report.undecided)
        .map(|r| (r.version.clone(), r.withdrawn))
        .collect();
    let newer_listed = |version: &str| {
        listed
            .iter()
            .any(|(other, withdrawn)| !withdrawn && rules.order(other, version) == Order::Newer)
    };
    let mut left_out = 0;
    // Whether a report holds the release, by the word given of it.
    let mut holds = |release: &mut ReleaseReport| match word(&release.version) {
        Some(Word::Dismissed) => {
            left_out += 1;
            false
        }
        Some(Word::Skipped) if newer_listed(&release.version) => {
            release.skipped = true;
            true
        }
        Some(Word::Skipped) => {
            left_out += 1;
            false
        }
        Some(Word::Withdrawn) | None => true,
    };
    if let Some(newer) = &mut report.newer {
        newer.retain_mut(&mut holds);
    }
    report.undecided.retain_mut(&mut holds);
    report.held_back = report
        .held_back
        .take()
        .and_then(|mut held| holds(&mut held.release).then_some(held));
    report.left_out_by_acknowledgements = left_out;
}

/// One release's own steps by hand and unread notes, from each account's
/// notes whole, before any portion is cut.
struct ReleaseSteps<'a> {
    version: &'a str,
    named: Vec<NamedStep>,
    unread: Vec<UnreadNotes>,
}

/// The steps that `merged`'s notes name, each step once, by the first
/// lookup in the accounts' order that names it, and each notes lookup that
/// could not read them. Notes upstream wrote nothing in, and an account
/// with no notes, name none.
fn release_steps<'a>(merged: &'a Merged) -> ReleaseSteps<'a> {
    let version = merged.version.as_str();
    let mut named: Vec<NamedStep> = Vec::new();
    let mut unread = Vec::new();
    for (lookup, answer) in merged.accounts.iter().filter_map(|(_, l)| l.notes.as_ref()) {
        match answer {
            NotesAnswer::Text(text) => {
                for step in steps_named(text) {
                    if !named.iter().any(|n| n.step == step) {
                        named.push(NamedStep {
                            version: version.to_string(),
                            lookup: lookup.clone(),
                            step,
                        });
                    }
                }
            }
            NotesAnswer::WroteNothing => {}
            NotesAnswer::Unread(reason) => unread.push(UnreadNotes {
                version: version.to_string(),
                lookup: lookup.clone(),
                reason: reason.clone(),
            }),
        }
    }
    ReleaseSteps {
        version,
        named,
        unread,
    }
}

/// The steps by hand from the pin up to `version`: those of each release in
/// `since_pin`, oldest first, that is older than `version` or the same. A
/// release whose order against `version` is undecided is not in the span.
fn host_steps(rules: Rules, since_pin: &[ReleaseSteps], version: &str) -> HostSteps {
    let span: Vec<&ReleaseSteps> = since_pin
        .iter()
        .filter(|r| matches!(rules.order(r.version, version), Order::Older | Order::Same))
        .collect();
    HostSteps {
        releases: span.iter().map(|r| r.version.to_string()).collect(),
        named: span.iter().flat_map(|r| r.named.iter().cloned()).collect(),
        unread: span.iter().flat_map(|r| r.unread.iter().cloned()).collect(),
    }
}

/// A dependency's advisories from what its advisory lookups answered of
/// each version asked: of unknown pin where no declaration gives a known
/// pin; known to no lookup where none answered; unread, naming
/// each reason, where a lookup was not reached or not asked about a known
/// pin; and read otherwise, affected where an advisory not withdrawn names
/// a pin.
pub(crate) fn advisories_report(
    dependency: &Dependency,
    rules: Rules,
    answered: &[AdvisoryAnswered],
) -> AdvisoriesReport {
    let mut pins: Vec<String> = Vec::new();
    for declaration in &dependency.declarations {
        if let Pin::Known(version) = &declaration.pin {
            if !pins.contains(version) {
                pins.push(version.clone());
            }
        }
    }
    let mut by_lookup: BTreeMap<&str, Vec<&AdvisoryAnswered>> = BTreeMap::new();
    for a in answered {
        by_lookup.entry(a.lookup.as_str()).or_default().push(a);
    }
    let mut lookups = Vec::new();
    let mut reasons: Vec<String> = Vec::new();
    let mut named: BTreeMap<(String, String), NamedAdvisory> = BTreeMap::new();
    for (lookup, answers) in &by_lookup {
        let mut versions: Vec<String> = answers.iter().map(|a| a.version.clone()).collect();
        versions.sort_by(|a, b| oldest_first(rules, a, b));
        versions.dedup();
        let mut unreached: Vec<String> = Vec::new();
        for a in answers {
            match &a.answer {
                Advisories::Unreached(why) => {
                    if !unreached.contains(why) {
                        unreached.push(why.clone());
                    }
                }
                Advisories::Read(read) => {
                    for advisory in read {
                        let entry = named
                            .entry((advisory.id.clone(), lookup.to_string()))
                            .or_insert_with(|| NamedAdvisory {
                                advisory: advisory.id.clone(),
                                aliases: advisory.aliases.clone(),
                                summary: advisory.summary.clone(),
                                severity: advisory.severity.clone(),
                                database_severity: advisory.database_severity.clone(),
                                withdrawn: advisory.withdrawn.clone(),
                                link: advisory.link.clone(),
                                lookup: lookup.to_string(),
                                pins: vec![],
                            });
                        if !entry.pins.contains(&a.version) {
                            entry.pins.push(a.version.clone());
                        }
                    }
                }
            }
        }
        for pin in &pins {
            if !versions.contains(pin) {
                unreached.push(format!("not asked about {pin}"));
            }
        }
        for why in &unreached {
            let reason = format!("{lookup}: {why}");
            if !reasons.contains(&reason) {
                reasons.push(reason);
            }
        }
        lookups.push(AdvisoryLookupReport {
            lookup: lookup.to_string(),
            answer: if unreached.is_empty() {
                "read"
            } else {
                "unreached"
            },
            versions,
            reason: (!unreached.is_empty()).then(|| unreached.join("; ")),
        });
    }
    let mut named: Vec<NamedAdvisory> = named.into_values().collect();
    for advisory in &mut named {
        advisory.pins.sort_by(|a, b| oldest_first(rules, a, b));
    }
    let status = if pins.is_empty() {
        AdvisoriesStatus::PinUnknown
    } else if answered.is_empty() {
        AdvisoriesStatus::KnownToNoLookup
    } else if !reasons.is_empty() {
        AdvisoriesStatus::Unread {
            reason: reasons.join("; "),
        }
    } else {
        // A withdrawn advisory no longer names a version as unsafe: it is
        // given, and affects nothing.
        AdvisoriesStatus::Read {
            affected: named.iter().any(|a| a.withdrawn.is_none()),
        }
    };
    AdvisoriesReport {
        status,
        lookups,
        named,
    }
}

/// Oldest first by the dependency's version rules, then by spelling.
pub(crate) fn oldest_first(rules: Rules, a: &str, b: &str) -> Ordering {
    match rules.order(a, b) {
        Order::Older => Ordering::Less,
        Order::Newer => Ordering::Greater,
        Order::Same | Order::Undecided => a.cmp(b),
    }
}

/// Newest first by the dependency's version rules, then by spelling.
fn newest_first(rules: Rules, a: &str, b: &str) -> Ordering {
    match rules.order(a, b) {
        Order::Newer => Ordering::Less,
        Order::Older => Ordering::Greater,
        Order::Same | Order::Undecided => a.cmp(b),
    }
}

struct Context<'a> {
    rules: Rules,
    dependency: &'a Dependency,
    labels: &'a [String],
    tier: Option<&'a str>,
    pin: Option<&'a str>,
    /// The dependency's advisories, and what their lookups answered of its
    /// releases, which give each release's `advisories` fact.
    advisories: &'a AdvisoriesReport,
    released: &'a [AdvisoryAnswered],
    options: &'a Options,
}

impl Context<'_> {
    fn release(&self, merged: &Merged) -> ReleaseReport {
        let version = merged.version.clone();
        let marks: Vec<bool> = merged
            .accounts
            .iter()
            .filter_map(|(_, l)| l.prerelease)
            .collect();
        // The lookup's own mark, and the version's grammar where no lookup
        // gives one.
        let prerelease = if marks.is_empty() {
            self.rules.marks_prerelease(&version)
        } else {
            marks.iter().any(|m| *m)
        };
        let breaking: Vec<BreakingVersion> = merged
            .accounts
            .iter()
            .flat_map(|(_, l)| l.breaking.iter().cloned())
            .collect();
        let level = self.pin.map_or(Level::Undecided, |pin| {
            breaking_changes::level(self.rules, pin, &version, prerelease, &breaking)
        });
        let (_, first) = merged.accounts[0];
        let date = merged.accounts.iter().find_map(|(_, l)| l.date.clone());
        let withdrawn = merged.accounts.iter().any(|(_, l)| l.withdrawn);
        let attested: Vec<Attested> = merged
            .accounts
            .iter()
            .map(|(a, l)| Attested {
                lookup: a.lookup.clone(),
                tag: l.tag.clone(),
                date: l.date.clone(),
                link: l.link.clone(),
                withdrawn: l.withdrawn,
            })
            .collect();
        let ranges: Vec<RangeMark> = self
            .dependency
            .declarations
            .iter()
            .filter_map(|d| {
                let range = d.range.as_ref()?;
                let inside = self.rules.inside(&d.description, range, &version)?;
                Some(RangeMark {
                    declaration: d.location.clone(),
                    range: range.clone(),
                    inside,
                })
            })
            .collect();
        let notes: Vec<NotesReport> = merged
            .accounts
            .iter()
            .filter_map(|(_, l)| l.notes.as_ref())
            .map(|(lookup, answer)| notes_report(lookup, answer, self.options.notes_bytes))
            .collect();
        let upstream_facts: BTreeMap<String, BTreeMap<String, Value>> = merged
            .accounts
            .iter()
            .filter(|(_, l)| !l.upstream_facts.is_empty())
            .map(|(a, l)| (a.lookup.clone(), l.upstream_facts.clone()))
            .collect();
        let lookups: Vec<String> = merged
            .accounts
            .iter()
            .map(|(a, _)| a.lookup.clone())
            .collect();
        let mut facts = Map::new();
        facts.insert(
            "identity".into(),
            json!(self.dependency.identity.to_string()),
        );
        if !self.labels.is_empty() {
            facts.insert("label".into(), json!(self.labels));
        }
        if let Some(tier) = self.tier {
            facts.insert("tier".into(), json!(tier));
        }
        if let Some(pin) = self.pin {
            facts.insert("pin".into(), json!(pin));
        }
        facts.insert("version".into(), json!(version));
        facts.insert("level".into(), json!(level.as_str()));
        if let Some(day) = date.as_deref().and_then(|d| d.get(..10)) {
            facts.insert("date".into(), json!(day));
        }
        facts.insert(
            "advisories".into(),
            self.advisories.fact(&version, self.rules, self.released),
        );
        facts.insert("lookup".into(), json!(lookups));
        ReleaseReport {
            release: self.dependency.identity.release(&version),
            version,
            level,
            prerelease,
            date,
            link: first.link.clone(),
            withdrawn,
            attested,
            ranges,
            notes,
            facts,
            upstream_facts,
            host_steps: None,
            breaking_changes: self.breaking_changes(merged),
            missing_files: vec![],
            skipped: false,
        }
    }
}

impl Context<'_> {
    /// `withheld` as a report gives it: its release as any other's is
    /// built, with the steps by hand of each release that its lookup lists
    /// since the pin and up to it, and its level undecided.
    fn held_back(&self, withheld: &Withheld) -> HeldBack {
        let answered = &withheld.answered;
        fn merged<'a>(answered: &'a Answered, listed: &'a Listed) -> Merged<'a> {
            Merged {
                version: listed.version.clone(),
                accounts: vec![(answered, listed)],
            }
        }
        let listed: Vec<Merged> = match &answered.listing {
            Listing::Listed(listed) => listed
                .iter()
                .filter(|l| {
                    self.pin
                        .is_some_and(|pin| self.rules.order(&l.version, pin) == Order::Newer)
                })
                .map(|l| merged(answered, l))
                .collect(),
            Listing::Unreached(_) => vec![],
        };
        let mut since_pin: Vec<ReleaseSteps> = listed.iter().map(release_steps).collect();
        since_pin.sort_by(|a, b| oldest_first(self.rules, a.version, b.version));
        let mut release = self.release(&merged(answered, &withheld.release));
        release.host_steps = Some(host_steps(self.rules, &since_pin, &release.version));
        release.level = Level::Undecided;
        release
            .facts
            .insert("level".into(), json!(Level::Undecided.as_str()));
        HeldBack {
            release,
            lookup: answered.lookup.clone(),
            unread: withheld.unread.clone(),
            first_unread_at: withheld.first_unread_at.clone(),
        }
    }

    /// The breaking changes of `merged` since the pin, each version once, by
    /// the first account that names it, oldest first.
    fn breaking_changes(&self, merged: &Merged) -> Vec<BreakingChange> {
        let Some(pin) = self.pin else {
            return vec![];
        };
        let mut changes: Vec<BreakingChange> = Vec::new();
        for (answered, listed) in &merged.accounts {
            let lookup = answered.notes_lookup.as_ref().unwrap_or(&answered.lookup);
            for one in breaking_changes::since(self.rules, pin, &merged.version, &listed.breaking) {
                if !changes.iter().any(|c| c.version == one.version) {
                    changes.push(BreakingChange::of(one, lookup));
                }
            }
        }
        changes.sort_by(|a, b| oldest_first(self.rules, &a.version, &b.version));
        changes
    }
}

/// The notes as a report gives them: whole, or the leading portion asked
/// for, cut at the end of a line, with the whole's size and digest.
pub fn notes_report(lookup: &str, answer: &NotesAnswer, part: Option<usize>) -> NotesReport {
    let base = NotesReport {
        lookup: lookup.to_string(),
        state: "",
        text: None,
        bytes: None,
        sha256: None,
        whole: None,
        reason: None,
    };
    match answer {
        NotesAnswer::Text(text) => {
            let given = part.map_or(text.as_str(), |n| cut(text, n));
            NotesReport {
                state: "text",
                text: Some(given.to_string()),
                bytes: Some(text.len()),
                sha256: Some(hex(&Sha256::digest(text.as_bytes()))),
                whole: Some(given.len() == text.len()),
                ..base
            }
        }
        NotesAnswer::WroteNothing => NotesReport {
            state: "wrote_nothing",
            ..base
        },
        NotesAnswer::Unread(reason) => NotesReport {
            state: "unread",
            reason: Some(reason.clone()),
            ..base
        },
    }
}

/// The leading portion of `text` within `n` bytes, cut back to the end of
/// its last whole line; the whole where it fits.
pub fn cut(text: &str, n: usize) -> &str {
    if text.len() <= n {
        return text;
    }
    let mut end = n;
    while !text.is_char_boundary(end) {
        end -= 1;
    }
    match text[..end].rfind('\n') {
        Some(at) => &text[..=at],
        None => "",
    }
}

fn hex(bytes: &[u8]) -> String {
    bytes.iter().map(|b| format!("{b:02x}")).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn twelve_a_portion_is_cut_at_a_line_end() {
        let text = "one\ntwo\nthree\n";
        assert_eq!(cut(text, 100), text);
        assert_eq!(cut(text, 9), "one\ntwo\n");
        assert_eq!(cut(text, 2), "");
        assert_eq!(cut("é\nb", 1), "");
    }
}
