//! A scan: one reading of the repository state; the held state read and
//! the tiers due found by it; each dependency of a due tier, and each one
//! two tiers name alike, asked of the release lookups the binding gives
//! it; each known pin asked of every advisory lookup the binding binds
//! that knows its identity; what the run learned recorded and written to
//! the held state; and the report derived from the answers held, so a
//! tier not due is reported from its lookups' last answers.

use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;

use headwater_core::config::{Config, Placed};
use headwater_core::declaration::{Deps, Pin};
use headwater_core::held::{self, Asked, Held, Scan, Scanned};
use headwater_core::report::{AdvisoryAnswered, Answered, HeldReport};
use headwater_core::seams::{
    Advisories, AdvisoryLookup, AdvisoryQuery, Listing, Query, ReleaseLookup,
};
use headwater_core::store::{Store, Version, WriteError};
use headwater_core::{
    derive, mise, read_repository, Dependency, Identity, Options, Reading, Report, RunAccount,
};
use headwater_lookups::cargo_index::{self, CargoIndex};
use headwater_lookups::deps_dev::{self, DepsDev};
use headwater_lookups::golang::{self, Go};
use headwater_lookups::mise::{self as mise_lookup, Mise};
use headwater_lookups::npm::{self, Npm};
use headwater_lookups::python_index::{self, PythonIndex};
use headwater_lookups::seams::{HostHttp, HostRun, Http, Run};
use headwater_lookups::timber::Bound;
use headwater_lookups::{
    github, osv, timber, GhCli, GitHubReleases, HostServer, Osv, OsvHttps, Timber,
};

/// The lookups a scan asks: any GitHub GraphQL endpoint, any timber status
/// source, any runner of a package manager, any HTTP client and any
/// transport to OSV's API, real or recorded, and the Python index the
/// asker's environment names.
pub struct Lookups<G: github::GraphQl, S: timber::StatusSource, R: Run, H: Http, O: osv::OsvApi> {
    pub github: G,
    pub timber: S,
    pub run: R,
    pub http: H,
    pub python_index: Option<String>,
    pub osv: O,
}

impl Default for Lookups<GhCli, HostServer, HostRun, HostHttp, OsvHttps> {
    fn default() -> Self {
        Lookups {
            github: GhCli,
            timber: HostServer::default(),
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
const ORDER: [&str; 8] = [
    npm::LOOKUP,
    golang::LOOKUP,
    mise_lookup::LOOKUP,
    python_index::LOOKUP,
    cargo_index::LOOKUP,
    deps_dev::LOOKUP,
    github::LOOKUP,
    timber::LOOKUP,
];

/// A dependency's answers put in the order a run asks their lookups.
fn in_order(answers: &mut [Answered]) {
    answers.sort_by_key(|a| ORDER.iter().position(|l| *l == a.lookup));
}

/// The lookups that answer for `dependency` under the binding: timber
/// alone where the binding names it for timber and binds timber; else the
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
    if config.timber_for(identity).is_some() && config.binds_release_lookup(timber::LOOKUP) {
        return vec![timber::LOOKUP];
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

/// The report of the checkout at `repo`, its held state kept in `store`.
pub fn scan<G: github::GraphQl, S: timber::StatusSource, R: Run, H: Http, O: osv::OsvApi>(
    repo: &Path,
    lookups: Lookups<G, S, R, H, O>,
    store: &dyn Store,
    options: &Options,
) -> Report {
    report(&read_repository(repo), lookups, store, options)
}

/// How many times a run reads, records and writes the held state before
/// it gives up on a held state that keeps moving.
const TRIES: usize = 8;

/// The report of `reading`, its held state kept in `store`: the held state
/// read, the tiers due at the time asked found by it, the release lookups
/// of their dependencies and of those two tiers name alike asked, every
/// known pin asked of the advisory lookups, what the run learned recorded
/// and written, and the report derived from the answers held. A held
/// state that cannot be read leaves every tier due, and nothing is
/// written over it.
pub fn report<G: github::GraphQl, S: timber::StatusSource, R: Run, H: Http, O: osv::OsvApi>(
    reading: &Reading,
    lookups: Lookups<G, S, R, H, O>,
    store: &dyn Store,
    options: &Options,
) -> Report {
    let Lookups {
        github,
        timber,
        run,
        http,
        python_index,
        osv,
    } = lookups;
    let read = store.read();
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
                    Placed::Tier { name, .. } => asked.contains(&name),
                    Placed::NamedAlike(_) => true,
                })
                .cloned()
                .collect(),
            unread: vec![],
        },
        ..reading.clone()
    };
    let advisories = ask_advisories(reading, &[&Osv::new(osv)]);
    let answers = ask(
        &due,
        github,
        timber,
        &run,
        &http,
        python_index,
        &options.asked_at,
    );
    let scan = scanned(&due, &answers, &advisories, &options.asked_at);
    let (held, account) = match read {
        Ok((held, version)) => write(store, held, version, &scan),
        Err(why) => {
            let mut held = Held::default();
            held.record(&scan);
            let account = HeldReport {
                place: store.place(),
                read: false,
                written: false,
                reason: Some(why),
            };
            (held, account)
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
    let run = RunAccount {
        tiers: held::tiers(reading, &held, &options.asked_at),
        asked,
        held: account,
    };
    derive(reading, &given, &advisories, &run, options)
}

/// What a run learned of each dependency of `due`: each release lookup's
/// answer, and whether every release and advisory lookup asked about it
/// answered. A dependency asked of no lookup is scanned, and complete.
fn scanned(
    due: &Reading,
    answers: &BTreeMap<Identity, Vec<Answered>>,
    advisories: &BTreeMap<Identity, Vec<AdvisoryAnswered>>,
    began: &str,
) -> Scan {
    let identities = due
        .deps
        .dependencies
        .iter()
        .map(|dependency| {
            let identity = &dependency.identity;
            let answered = answers.get(identity).map_or(&[][..], Vec::as_slice);
            let advised = advisories.get(identity).map_or(&[][..], Vec::as_slice);
            let complete = answered
                .iter()
                .all(|a| matches!(a.listing, Listing::Listed(_)))
                && advised
                    .iter()
                    .all(|a| matches!(a.answer, Advisories::Read(_)));
            let lookups = answered
                .iter()
                .map(|a| {
                    (
                        a.lookup.clone(),
                        Asked {
                            notes_lookup: a.notes_lookup.clone(),
                            listing: a.listing.clone(),
                        },
                    )
                })
                .collect();
            (identity.to_string(), Scanned { lookups, complete })
        })
        .collect();
    Scan {
        began: began.to_string(),
        identities,
    }
}

/// `scan` recorded into `held`, read at `version`, and written at it; where
/// the held state moved meanwhile, read and recorded again, to [`TRIES`]
/// tries. The held state recorded is given whether or not it was written,
/// with the store's account of it.
fn write(
    store: &dyn Store,
    mut held: Held,
    mut version: Version,
    scan: &Scan,
) -> (Held, HeldReport) {
    held.record(scan);
    let account = |written: bool, reason: Option<String>| HeldReport {
        place: store.place(),
        read: true,
        written,
        reason,
    };
    for _ in 0..TRIES {
        match store.write(version, &held) {
            Ok(()) => return (held, account(true, None)),
            Err(WriteError::Failed(why)) => return (held, account(false, Some(why))),
            Err(WriteError::Moved) => match store.read() {
                Ok((now, at)) => {
                    held = now;
                    held.record(scan);
                    version = at;
                }
                Err(why) => return (held, account(false, Some(why))),
            },
        }
    }
    let why = format!("the held state kept moving: {TRIES} writes found it changed");
    (held, account(false, Some(why)))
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
        for (query, answer) in lookup.read_advisories(&queries) {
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
    answers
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
/// by lookup, each answer marked as asked at `asked_at`.
pub fn ask<G: github::GraphQl, S: timber::StatusSource, R: Run, H: Http>(
    reading: &Reading,
    graphql: G,
    status: S,
    run: &R,
    http: &H,
    python_index: Option<String>,
    asked_at: &str,
) -> BTreeMap<Identity, Vec<Answered>> {
    let checkout = reading.state.path.clone();
    let npm = Npm::new(run, checkout.clone());
    let go = Go::new(run, checkout.clone());
    let mise = Mise::new(run, checkout);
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
    let bound = by_lookup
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
    record(
        &Timber {
            source: status,
            bound,
        },
        Some(timber::NOTES),
    );
    for answered in answers.values_mut() {
        in_order(answered);
    }
    answers
}
