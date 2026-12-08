//! A scan: one reading of the repository state, each dependency asked of
//! the release lookups the binding gives it, each known pin asked of every
//! advisory lookup the binding binds that knows its identity, and the
//! report derived from their answers. Every tier is scanned whether due or
//! not: this version keeps no held state, so every scan reaches its
//! lookups.

use std::collections::BTreeMap;
use std::path::Path;

use headwater_core::config::{Config, Placed};
use headwater_core::declaration::Pin;
use headwater_core::report::{AdvisoryAnswered, Answered};
use headwater_core::seams::{AdvisoryLookup, AdvisoryQuery, Query, ReleaseLookup};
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

/// The report of the checkout at `repo`.
pub fn scan<G: github::GraphQl, S: timber::StatusSource, R: Run, H: Http, O: osv::OsvApi>(
    repo: &Path,
    lookups: Lookups<G, S, R, H, O>,
    options: &Options,
) -> Report {
    report(&read_repository(repo), lookups, options)
}

/// The report of `reading`: its release lookups' answers and its advisory
/// lookups', derived together.
pub fn report<G: github::GraphQl, S: timber::StatusSource, R: Run, H: Http, O: osv::OsvApi>(
    reading: &Reading,
    lookups: Lookups<G, S, R, H, O>,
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
    let advisories = ask_advisories(reading, &[&Osv::new(osv)]);
    let answers = ask(
        reading,
        github,
        timber,
        &run,
        &http,
        python_index,
        &options.asked_at,
    );
    // Every tier is asked on each run until the held state is read.
    let asked = reading
        .deps
        .dependencies
        .iter()
        .filter_map(|d| match reading.config.place(&d.identity) {
            Placed::Tier { name, .. } => Some(name),
            Placed::NamedAlike(_) => None,
        })
        .collect();
    let run = RunAccount {
        asked,
        ..RunAccount::default()
    };
    derive(reading, &answers, &advisories, &run, options)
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
    answers
}
