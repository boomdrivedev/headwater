//! A scan: one reading of the repository state; the repository's held
//! state read from the drive's store and the tiers due found by it; each
//! dependency of a due tier, each one two tiers name alike and each one on
//! a timber channel asked of the release lookups the binding gives it; each known pin asked of every
//! advisory lookup the binding binds that knows its identity, and, where an
//! advisory names one, each newer release beside them; the notes
//! the lookups read kept on the host; the run's findings recorded as one
//! event; and the report derived from the answers held, so a tier not due
//! is reported from its lookups' last answers, each release's notes as
//! this host keeps them. In the first hour after a timber channel moved to a
//! version, it asks whether each file that a move there would name is there
//! yet.

use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;

use headwater_core::breaking_changes::hold_back;
use headwater_core::config::{Config, DependencyChannel, Placed};
use headwater_core::declaration::{Deps, Pin};
use headwater_core::held::{self, Findings, Held, Recorded};
use headwater_core::notes::{Notes, NONE_KEPT};
use headwater_core::release_files::{self, MissingFile};
use headwater_core::report::{
    AdvisoriesStatus, AdvisoryAnswered, Answered, DependencyReport, HeldReport,
};
use headwater_core::seams::{
    AdvisoryLookup, AdvisoryQuery, Listed, Listing, NotesAnswer, Query, ReleaseLookup,
};
use headwater_core::store::{Store, Version, WriteError};
use headwater_core::{
    derive, mise, read_repository, Dependency, Identity, Options, Order, Reading, Report,
    RunAccount,
};
use headwater_lookups::cargo_index::{self, CargoIndex};
use headwater_lookups::deps_dev::{self, DepsDev};
use headwater_lookups::git::{self, BranchReleases, Branches};
use headwater_lookups::golang::{self, Go};
use headwater_lookups::mise::{self as mise_lookup, Mise};
use headwater_lookups::npm::{self, Npm};
use headwater_lookups::python_index::{self, PythonIndex};
use headwater_lookups::release_files::ask as ask_files;
use headwater_lookups::seams::{HostHttp, HostRun, Http, Run};
use headwater_lookups::timber::Bound;
use headwater_lookups::{
    github, osv, timber, GhCli, GitHubReleases, HostTimber, Osv, OsvHttps, Timber,
};
use headwater_store::open::command_timber_drive;

/// How a run takes the drive that timber is asked about, from the
/// repository its checkout names, where it names one. It is called only
/// where a package on a timber channel is to be asked about.
pub type TimberDrive = Box<dyn Fn(Option<&str>) -> Result<String, String>>;

/// The drive a command that names `named` asks timber about, as the host's
/// files give it.
pub fn host_drive(named: Option<String>) -> TimberDrive {
    Box::new(move |repository| command_timber_drive(named.as_deref(), repository))
}

/// The lookups a scan asks: any GitHub GraphQL endpoint, any source of
/// timber's versions and the drive it is asked about, any runner of a package manager, any HTTP client and any
/// transport to OSV's API, real or recorded, and the Python index the
/// asker's environment names.
pub struct Lookups<G: github::GraphQl, S: timber::VersionsSource, R: Run, H: Http, O: osv::OsvApi> {
    pub github: G,
    pub timber: S,
    pub drive: TimberDrive,
    pub run: R,
    pub http: H,
    pub python_index: Option<String>,
    pub osv: O,
}

impl Lookups<GhCli, HostTimber, HostRun, HostHttp, OsvHttps> {
    /// The host's own, for a command that names the drive `named`.
    pub fn of_host(named: Option<String>) -> Self {
        Lookups::with_timber(named, HostTimber::default())
    }
}

impl<S: timber::VersionsSource> Lookups<GhCli, S, HostRun, HostHttp, OsvHttps> {
    /// The host's own, for a command that names the drive `named`, with
    /// `timber` as the source of timber's answers.
    pub fn with_timber(named: Option<String>, timber: S) -> Self {
        Lookups {
            github: GhCli,
            timber,
            drive: host_drive(named),
            run: HostRun,
            http: HostHttp::default(),
            python_index: PythonIndex::<HostHttp>::environment_index(),
            osv: OsvHttps::default(),
        }
    }
}

/// Which package managers are found on the asker's path, each probed once
/// a scan, and only where a dependency of its ecosystem asks for it.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Running {
    pub npm: bool,
    pub go: bool,
    pub mise: bool,
}

/// The package-manager lookup of an identity's type, where it has one.
fn package_manager(kind: &str) -> Option<&'static str> {
    Some(match kind {
        "npm" => npm::LOOKUP,
        "golang" => golang::LOOKUP,
        "pypi" => python_index::LOOKUP,
        "cargo" => cargo_index::LOOKUP,
        _ => return None,
    })
}

/// Whether a mise declaration names the dependency.
fn mise_names(dependency: &Dependency) -> bool {
    dependency
        .declarations
        .iter()
        .any(|d| d.description == mise::PROFILE)
}

/// The release lookups in the order a run asks them, the order a
/// dependency's answers are reported in, whether asked in this run or held.
const ORDER: [&str; 9] = [
    npm::LOOKUP,
    golang::LOOKUP,
    mise_lookup::LOOKUP,
    python_index::LOOKUP,
    cargo_index::LOOKUP,
    deps_dev::LOOKUP,
    github::LOOKUP,
    timber::LOOKUP,
    git::LOOKUP,
];

/// A dependency's answers put in the order a run asks their lookups.
fn in_order(answers: &mut [Answered]) {
    answers.sort_by_key(|a| ORDER.iter().position(|l| *l == a.lookup));
}

/// The lookups that answer for `dependency` under the binding: `branch`
/// alone where its dependency channel is a branch and the binding binds
/// it, and none where it does not, since headwater moves its pin only to
/// the branch's head and no other release lookup lists it; timber alone
/// where its dependency channel is a timber channel and the binding binds
/// timber; else the
/// package-manager lookup of its type, and `mise` where a mise declaration
/// names it, each where bound and running; else `deps-dev` for a type it
/// holds, while bound, so deps.dev and a package manager never both answer
/// for one identity; and `github-releases` beside them for a `pkg:github`
/// identity or a stated upstream on GitHub, while bound.
pub fn lookups_for(
    config: &Config,
    dependency: &Dependency,
    running: Running,
) -> Vec<&'static str> {
    let identity = &dependency.identity;
    match config.dependency_channel(identity) {
        Some(DependencyChannel::Git { .. }) => {
            return if config.binds_release_lookup(git::LOOKUP) {
                vec![git::LOOKUP]
            } else {
                vec![]
            };
        }
        Some(DependencyChannel::Timber { .. }) if config.binds_release_lookup(timber::LOOKUP) => {
            return vec![timber::LOOKUP];
        }
        _ => {}
    }
    let runs = |lookup: &str| match lookup {
        npm::LOOKUP => running.npm,
        golang::LOOKUP => running.go,
        mise_lookup::LOOKUP => running.mise,
        _ => true,
    };
    let mut lookups: Vec<&'static str> = package_manager(identity.kind())
        .into_iter()
        .chain(mise_names(dependency).then_some(mise_lookup::LOOKUP))
        .filter(|lookup| config.binds_release_lookup(lookup) && runs(lookup))
        .collect();
    if lookups.is_empty()
        && deps_dev::system(identity.kind()).is_some()
        && config.binds_release_lookup(deps_dev::LOOKUP)
    {
        lookups.push(deps_dev::LOOKUP);
    }
    let on_github = identity.kind() == "github"
        || dependency
            .declarations
            .iter()
            .any(|d| d.upstream.as_ref().is_some_and(|u| u.kind() == "github"));
    if on_github && config.binds_release_lookup(github::LOOKUP) {
        lookups.push(github::LOOKUP);
    }
    lookups
}

/// The report of the checkout at `repo`, the repository `repository` of
/// the drive or why it names none, its held state kept in `store` and the
/// notes its lookups read in `notes`.
pub fn scan<G: github::GraphQl, S: timber::VersionsSource, R: Run, H: Http, O: osv::OsvApi>(
    repo: &Path,
    repository: Result<&str, &str>,
    lookups: Lookups<G, S, R, H, O>,
    store: &dyn Store,
    notes: &dyn Notes,
    options: &Options,
) -> Report {
    report(
        &read_repository(repo),
        repository,
        lookups,
        store,
        notes,
        options,
    )
}

/// How many times a run reads and records its findings before it gives up
/// on a held state that keeps moving.
const TRIES: usize = 8;

/// Why a run that scanned no tier recorded nothing.
const NO_TIER_DUE: &str = "no tier was due, so this run recorded nothing";

/// Why a run that asked timber alone recorded nothing.
const TIMBER_AS_HELD: &str =
    "no tier was due by its cadence and timber answered as held, so this run recorded nothing";

/// The report of `reading`, the repository `repository` of the drive or
/// why it names none, its held state kept in `store` and the notes its
/// lookups read in `notes`: the held state read, the tiers due at the time
/// asked found by it, the release lookups of their dependencies, of those
/// two tiers name alike and of those on a timber channel asked, a release
/// held back where a lookup could not read whether a version since the pin
/// holds a breaking change, with when a run of the drive first could not,
/// every known pin asked of the advisory
/// lookups, and each release the report holds of a dependency that an
/// advisory names, the notes the lookups read kept, the run's findings recorded
/// as one event where a tier was scanned by its cadence or timber answered
/// otherwise than is held, and the report derived from the answers held
/// with this run's. A held state that cannot be read leaves every tier due,
/// and nothing is written over it.
pub fn report<G: github::GraphQl, S: timber::VersionsSource, R: Run, H: Http, O: osv::OsvApi>(
    reading: &Reading,
    repository: Result<&str, &str>,
    lookups: Lookups<G, S, R, H, O>,
    store: &dyn Store,
    notes: &dyn Notes,
    options: &Options,
) -> Report {
    let Lookups {
        github,
        timber,
        drive,
        run,
        http,
        python_index,
        osv,
    } = lookups;
    let read = match repository {
        Ok(name) => store.read(name),
        Err(why) => Err(why.to_string()),
    };
    let before = match &read {
        Ok((held, _)) => held::tiers(reading, held, &options.asked_at),
        Err(_) => held::tiers(reading, &Held::default(), &options.asked_at),
    };
    let asked: BTreeSet<String> = before
        .iter()
        .filter(|(_, scans)| scans.due)
        .map(|(name, _)| name.clone())
        .collect();
    let due = Reading {
        deps: Deps {
            dependencies: reading
                .deps
                .dependencies
                .iter()
                .filter(|d| match reading.config.place(&d.identity) {
                    Placed::Tier { name, .. } => asked.contains(&name) || reading.asked_each_run(d),
                    Placed::NamedAlike(_) => true,
                })
                .cloned()
                .collect(),
            unread: vec![],
        },
        ..reading.clone()
    };
    let osv = Osv::new(osv);
    let advisory_lookups: [&dyn AdvisoryLookup; 1] = [&osv];
    let advisories = ask_advisories(reading, &advisory_lookups);
    let mut answers = ask(
        &due,
        github,
        (timber, &|| drive(repository.ok())),
        &run,
        &http,
        python_index,
        &options.asked_at,
    );
    let mut held_back = hold_back(&due, &mut answers);
    for dependency in &due.deps.dependencies {
        let Some(withheld) = held_back.get_mut(&dependency.identity) else {
            continue;
        };
        let identity = dependency.identity.to_string();
        // A store that cannot be read leaves the time at this run's own.
        if let Ok(reads) = store.unread_versions(&identity, &withheld.answered.lookup) {
            withheld.first_unread_at = held::since(
                due.rules(dependency),
                &withheld.unread,
                &reads,
                &options.asked_at,
            );
        }
    }
    // A tier asked at every run is not scanned by a cadence, so the event
    // names it no more than it names one that was not asked.
    let scanned: BTreeSet<String> = held::by_cadence(reading)
        .intersection(&asked)
        .cloned()
        .collect();
    let findings = held::findings(
        repository.unwrap_or_default(),
        reading,
        &scanned,
        &answers,
        &advisories,
        &options.asked_at,
        &options.headwater,
    );
    let place = store.place();
    let account = |read: bool, written: bool, reason: Option<String>| HeldReport {
        place: Some(place.store.clone()),
        drive: Some(place.drive.clone()),
        store: Some(place.store.clone()),
        repository: repository.ok().map(str::to_string),
        read,
        written,
        reason,
    };
    let asked_none = findings.dependencies.iter().all(|d| d.scanned.is_none());
    // Why the findings add nothing to a held state, none where they do.
    let adds_nothing = |held: &Held| {
        if !scanned.is_empty() {
            None
        } else if asked_none {
            Some(NO_TIER_DUE)
        } else {
            held.holds_each_run(reading, &findings)
                .then_some(TIMBER_AS_HELD)
        }
    };
    let (held, account) = match (repository, read) {
        (Ok(name), Ok((held, version))) => {
            let (held, written) = write(store, name, held, version, &findings, adds_nothing);
            (held, account(true, written.is_ok(), written.err()))
        }
        // A store is read only for a repository named, so this is unread.
        (Err(why), Ok((held, _))) => (held, account(false, false, Some(why.to_string()))),
        (_, Err(why)) => {
            let mut held = Held::default();
            held.apply(&Recorded::Scanned(findings));
            (held, account(false, false, Some(why)))
        }
    };
    // A dependency asked in this run gives the answers of the lookups it
    // was asked of; one of a tier not asked, those held. The held state
    // keeps them by lookup name, so each is put back in the order asked.
    let mut given = held.answers(reading);
    for answered in given.values_mut() {
        in_order(answered);
    }
    for dependency in &due.deps.dependencies {
        let identity = &dependency.identity;
        let now: BTreeSet<&str> = answers
            .get(identity)
            .into_iter()
            .flatten()
            .map(|a| a.lookup.as_str())
            .collect();
        if let Some(held) = given.get_mut(identity) {
            held.retain(|a| now.contains(a.lookup.as_str()));
            if held.is_empty() {
                given.remove(identity);
            }
        }
    }
    with_notes(&mut given, &answers, notes);
    let mut run = RunAccount {
        tiers: held::tiers(reading, &held, &options.asked_at),
        asked,
        held: account,
        acknowledgements: held.acknowledgements.clone(),
        held_back,
        missing_files: missing_files(reading, &given, &http, &options.asked_at),
        release_advisories: BTreeMap::new(),
    };
    let report = derive(reading, &given, &advisories, &run, options);
    // The releases to ask about are those that the report itself holds, so
    // it is derived again with what they fix, where any was asked about.
    run.release_advisories = ask_release_advisories(reading, &report, &advisory_lookups);
    if run.release_advisories.is_empty() {
        return report;
    }
    derive(reading, &given, &advisories, &run, options)
}

/// The files that are not shown to be there of each version that timber
/// lists in `given` as newer than its dependency's pin, asked of `http` at
/// `now`: the version of its last answer held where it gave none in this
/// run, since the report offers that one.
fn missing_files(
    reading: &Reading,
    given: &BTreeMap<Identity, Vec<Answered>>,
    http: &impl Http,
    now: &str,
) -> BTreeMap<(Identity, String), Vec<MissingFile>> {
    let mut wanted: Vec<((Identity, String), Vec<String>)> = Vec::new();
    for dependency in &reading.deps.dependencies {
        let identity = &dependency.identity;
        let (Some(_), Pin::Known(pin)) =
            (reading.config.timber_for(identity), reading.pin(dependency))
        else {
            continue;
        };
        let rules = reading.rules(dependency);
        let listed = given
            .get(identity)
            .into_iter()
            .flatten()
            .filter(|answered| answered.lookup == timber::LOOKUP)
            .flat_map(|answered| match (&answered.listing, &answered.held) {
                (Listing::Listed(listed), _) => listed.as_slice(),
                (Listing::Unreached(_), Some(held)) => held.releases.as_slice(),
                (Listing::Unreached(_), None) => &[],
            });
        for release in listed.filter(|l| rules.order(&l.version, &pin) == Order::Newer) {
            // timber dates its channel's head by the move that brought it
            // there.
            let files = release_files::to_ask(
                &dependency.declarations,
                &release.version,
                std::slice::from_ref(&release.tag),
                release.date.as_deref(),
                now,
            );
            wanted.push(((identity.clone(), release.version.clone()), files));
        }
    }
    let mut files: Vec<String> = wanted.iter().flat_map(|(_, files)| files.clone()).collect();
    files.sort();
    files.dedup();
    let answers = ask_files(http, &files);
    wanted
        .into_iter()
        .map(|(of, files)| (of, release_files::missing(&files, &answers)))
        .filter(|(_, missing)| !missing.is_empty())
        .collect()
}

/// Each release of `given` with its notes, and each version that it says
/// holds a breaking change with its own: those this run's lookup read, kept
/// on the host as it read them; else those the host keeps; else unread,
/// saying this host keeps none, until its tier's next scan reads them.
fn with_notes(
    given: &mut BTreeMap<Identity, Vec<Answered>>,
    answers: &BTreeMap<Identity, Vec<Answered>>,
    notes: &dyn Notes,
) {
    for (identity, answered) in given.iter_mut() {
        for answer in answered.iter_mut() {
            let Some(lookup) = answer.notes_lookup.clone() else {
                continue;
            };
            let kept = |version: &str| match notes.read(identity, version, &lookup) {
                Ok(Some(kept)) => kept,
                Ok(None) => NotesAnswer::Unread(NONE_KEPT.to_string()),
                Err(why) => NotesAnswer::Unread(why),
            };
            let all_kept = |release: &mut Listed| {
                release.notes = Some((lookup.clone(), kept(&release.version)));
                for breaking in &mut release.breaking {
                    breaking.notes = Some(kept(&breaking.version));
                }
            };
            // This run's listing of the lookup, by version, where it listed.
            let now: Option<BTreeMap<&str, &Listed>> = answers
                .get(identity)
                .into_iter()
                .flatten()
                .find(|a| a.lookup == answer.lookup)
                .and_then(|a| match &a.listing {
                    Listing::Listed(listed) => {
                        Some(listed.iter().map(|l| (l.version.as_str(), l)).collect())
                    }
                    Listing::Unreached(_) => None,
                });
            if let Listing::Listed(releases) = &mut answer.listing {
                for release in releases {
                    let Some(now) = &now else {
                        all_kept(release);
                        continue;
                    };
                    let read = now.get(release.version.as_str());
                    release.notes = read.and_then(|l| l.notes.clone());
                    // Notes the host cannot keep are read again by the
                    // tier's next scan.
                    if let Some((by, answer)) = &release.notes {
                        let _ = notes.keep(identity, &release.version, by, answer);
                    }
                    for breaking in &mut release.breaking {
                        breaking.notes = read
                            .and_then(|l| l.breaking.iter().find(|b| b.version == breaking.version))
                            .and_then(|b| b.notes.clone());
                        if let Some(answer) = &breaking.notes {
                            let _ = notes.keep(identity, &breaking.version, &lookup, answer);
                        }
                    }
                }
            }
            if let Some(held) = &mut answer.held {
                held.releases.iter_mut().for_each(all_kept);
            }
        }
    }
}

/// `findings` recorded as one event for `repository`, whose held state was
/// read as `held` at `version`; where it moved meanwhile, read and recorded
/// again, to [`TRIES`] tries. Nothing is recorded where `adds_nothing`
/// says why the findings add nothing to the held state read. The held
/// state with the findings is given whether or not they were recorded,
/// with why where they were not.
fn write(
    store: &dyn Store,
    repository: &str,
    mut held: Held,
    mut version: Version,
    findings: &Findings,
    adds_nothing: impl Fn(&Held) -> Option<&'static str>,
) -> (Held, Result<(), String>) {
    let event = Recorded::Scanned(findings.clone());
    for _ in 0..TRIES {
        if let Some(why) = adds_nothing(&held) {
            held.apply(&event);
            return (held, Err(why.to_string()));
        }
        match store.record(repository, version, &event) {
            Ok(()) => {
                held.apply(&event);
                return (held, Ok(()));
            }
            Err(WriteError::Failed(why)) => {
                held.apply(&event);
                return (held, Err(why));
            }
            Err(WriteError::Moved) => match store.read(repository) {
                Ok((now, at)) => {
                    held = now;
                    version = at;
                }
                Err(why) => {
                    held.apply(&event);
                    return (held, Err(why));
                }
            },
        }
    }
    held.apply(&event);
    let why = format!("the held state kept moving: {TRIES} writes found it changed");
    (held, Err(why))
}

/// Each advisory lookup of `lookups` the binding binds asked, for every
/// dependency of the reading whose identity it knows, unplaced ones among
/// them, about each distinct known pin of its declarations, and about no
/// unknown pin, whichever tiers the scan covers.
pub fn ask_advisories(
    reading: &Reading,
    lookups: &[&dyn AdvisoryLookup],
) -> BTreeMap<Identity, Vec<AdvisoryAnswered>> {
    let mut answers: BTreeMap<Identity, Vec<AdvisoryAnswered>> = BTreeMap::new();
    for lookup in lookups {
        if !reading.config.binds_advisory_lookup(lookup.name()) {
            continue;
        }
        let mut queries: Vec<AdvisoryQuery> = Vec::new();
        for dependency in &reading.deps.dependencies {
            if !lookup.knows(&dependency.identity) {
                continue;
            }
            for declaration in &dependency.declarations {
                if let Pin::Known(version) = &declaration.pin {
                    let query = AdvisoryQuery {
                        identity: dependency.identity.clone(),
                        version: version.clone(),
                    };
                    if !queries.contains(&query) {
                        queries.push(query);
                    }
                }
            }
        }
        if queries.is_empty() {
            continue;
        }
        read_into(&mut answers, *lookup, &queries);
    }
    answers
}

/// Each advisory lookup of `lookups` the binding binds asked about each
/// release that `report` holds of every affected dependency it knows, so
/// that a release is said to fix an advisory only where the lookup no longer
/// names it; and about no release of any other dependency.
pub fn ask_release_advisories(
    reading: &Reading,
    report: &Report,
    lookups: &[&dyn AdvisoryLookup],
) -> BTreeMap<Identity, Vec<AdvisoryAnswered>> {
    let affected: Vec<&DependencyReport> = report
        .tiers
        .iter()
        .flat_map(|tier| &tier.dependencies)
        .chain(&report.unplaced)
        .filter(|d| d.advisories.status == AdvisoriesStatus::Read { affected: true })
        .collect();
    let mut answers = BTreeMap::new();
    for lookup in lookups {
        if !reading.config.binds_advisory_lookup(lookup.name()) {
            continue;
        }
        let queries: Vec<AdvisoryQuery> = affected
            .iter()
            .filter(|d| lookup.knows(&d.identity))
            .flat_map(|d| {
                let held_back = d.held_back.iter().map(|held| &held.release);
                let releases = d.newer.iter().flatten().chain(&d.undecided);
                releases.chain(held_back).map(|release| AdvisoryQuery {
                    identity: d.identity.clone(),
                    version: release.version.clone(),
                })
            })
            .collect();
        if !queries.is_empty() {
            read_into(&mut answers, *lookup, &queries);
        }
    }
    answers
}

/// What `lookup` answers of `queries`, added to `answers` by identity.
fn read_into(
    answers: &mut BTreeMap<Identity, Vec<AdvisoryAnswered>>,
    lookup: &dyn AdvisoryLookup,
    queries: &[AdvisoryQuery],
) {
    for (query, answer) in lookup.read_advisories(queries) {
        answers
            .entry(query.identity)
            .or_default()
            .push(AdvisoryAnswered {
                lookup: lookup.name().to_string(),
                version: query.version,
                answer,
            });
    }
}

/// Whether a dependency of the reading would be asked of `lookup` were
/// every package manager running, as [`lookups_for`] gives it, so its
/// probe is wanted: one the binding names for timber among them, where
/// timber is not bound and so does not answer for it alone.
fn wanted(reading: &Reading, lookup: &str) -> bool {
    let every = Running {
        npm: true,
        go: true,
        mise: true,
    };
    reading
        .deps
        .dependencies
        .iter()
        .any(|d| lookups_for(&reading.config, d, every).contains(&lookup))
}

/// Every dependency of the reading asked of its release lookups, batched
/// by lookup, each answer marked as asked at `asked_at`. timber's source
/// stands beside what takes the drive it is asked about, which is called
/// only where a dependency on a timber channel is asked.
pub fn ask<G: github::GraphQl, S: timber::VersionsSource, R: Run, H: Http>(
    reading: &Reading,
    graphql: G,
    (versions, drive): (S, &dyn Fn() -> Result<String, String>),
    run: &R,
    http: &H,
    python_index: Option<String>,
    asked_at: &str,
) -> BTreeMap<Identity, Vec<Answered>> {
    let checkout = reading.state.path.clone();
    let npm = Npm::new(run, checkout.clone());
    let go = Go::new(run, checkout.clone());
    let mise = Mise::new(run, checkout.clone());
    // Each package manager is probed once, and only where it is wanted.
    let running = Running {
        npm: wanted(reading, npm::LOOKUP) && npm.runs(),
        go: wanted(reading, golang::LOOKUP) && go.runs(),
        mise: wanted(reading, mise_lookup::LOOKUP) && mise.runs(),
    };
    let mut by_lookup: BTreeMap<&str, Vec<Query>> = BTreeMap::new();
    for dependency in &reading.deps.dependencies {
        for lookup in lookups_for(&reading.config, dependency, running) {
            by_lookup
                .entry(lookup)
                .or_default()
                .push(Query::of(dependency));
        }
    }
    let mut answers: BTreeMap<Identity, Vec<Answered>> = BTreeMap::new();
    let mut record = |lookup: &dyn ReleaseLookup, notes: Option<&str>| {
        let Some(queries) = by_lookup.get(lookup.name()) else {
            return;
        };
        for (identity, listing) in lookup.list_releases(queries) {
            answers.entry(identity).or_default().push(Answered {
                lookup: lookup.name().to_string(),
                notes_lookup: notes.map(str::to_string),
                listing,
                asked_at: asked_at.to_string(),
                held: None,
            });
        }
    };
    record(&npm, None);
    record(&go, None);
    record(&mise, None);
    record(
        &PythonIndex {
            http,
            environment: python_index,
        },
        None,
    );
    record(&CargoIndex { http }, None);
    record(&DepsDev { http }, None);
    record(&GitHubReleases::new(graphql), Some(github::NOTES));
    let bound: Vec<Bound> = by_lookup
        .get(timber::LOOKUP)
        .into_iter()
        .flatten()
        .filter_map(|q| {
            reading.config.timber_for(&q.identity).map(|b| Bound {
                identity: q.identity.clone(),
                channel: b.channel.clone(),
                component: b.component.clone(),
            })
        })
        .collect();
    if !bound.is_empty() {
        record(
            &Timber {
                source: versions,
                drive: drive(),
                bound,
            },
            Some(timber::NOTES),
        );
    }
    let bound = by_lookup
        .get(git::LOOKUP)
        .into_iter()
        .flatten()
        .filter_map(|q| match reading.config.dependency_channel(&q.identity) {
            Some(DependencyChannel::Git { branch }) => Some((q.identity.clone(), branch)),
            _ => None,
        })
        .collect();
    record(
        &BranchReleases {
            branches: Branches::new(run, &checkout),
            bound,
        },
        Some(git::NOTES),
    );
    for answered in answers.values_mut() {
        in_order(answered);
    }
    answers
}
