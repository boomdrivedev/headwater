//! A scan (model section 5): one reading of the repository state, each
//! dependency asked of the lookups the binding gives it, and the report
//! derived from their answers. Every tier is scanned whether due or not:
//! this version keeps no held state, so every scan reaches its lookups.

use std::collections::BTreeMap;
use std::path::Path;

use headwater_core::config::Config;
use headwater_core::report::Answered;
use headwater_core::seams::{Query, ReleaseLookup};
use headwater_core::{
    derive, mise, read_repository, Dependency, Identity, Options, Reading, Report,
};
use headwater_lookups::cargo_index::{self, CargoIndex};
use headwater_lookups::deps_dev::{self, DepsDev};
use headwater_lookups::golang::{self, Go};
use headwater_lookups::mise::{self as mise_lookup, Mise};
use headwater_lookups::npm::{self, Npm};
use headwater_lookups::python_index::{self, PythonIndex};
use headwater_lookups::seams::{HostHttp, HostRun, Http, Run};
use headwater_lookups::timber::Bound;
use headwater_lookups::{github, timber, GhCli, GitHubReleases, HostServer, Timber};

/// The lookups a scan asks: any GitHub GraphQL endpoint, any timber status
/// source, any runner of a package manager and any HTTP client, real or
/// recorded, and the Python index the asker's environment names.
pub struct Lookups<G: github::GraphQl, S: timber::StatusSource, R: Run, H: Http> {
    pub github: G,
    pub timber: S,
    pub run: R,
    pub http: H,
    pub python_index: Option<String>,
}

impl Default for Lookups<GhCli, HostServer, HostRun, HostHttp> {
    fn default() -> Self {
        Lookups {
            github: GhCli,
            timber: HostServer::default(),
            run: HostRun,
            http: HostHttp::default(),
            python_index: PythonIndex::<HostHttp>::environment_index(),
        }
    }
}

/// Which package managers are found on the asker's path, each probed once
/// a scan, and only where a dependency of its ecosystem asks for it (C.3).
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

/// The lookups that answer for `dependency` under the binding (51, 68;
/// C.3): timber alone where the binding names it for timber; else the
/// package-manager lookup of its type, and `mise` where a mise declaration
/// names it, each where bound and running; else `deps-dev` for a type it
/// holds, while bound; and `github-releases` beside them for a `pkg:github`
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
pub fn scan<G: github::GraphQl, S: timber::StatusSource, R: Run, H: Http>(
    repo: &Path,
    lookups: Lookups<G, S, R, H>,
    options: &Options,
) -> Report {
    let reading = read_repository(repo);
    let answers = ask(&reading, lookups);
    derive(&reading, &answers, options)
}

/// Whether `lookup` is bound and a dependency it would be asked about
/// needs its probe: one of its type, or one a mise declaration names.
fn wanted(reading: &Reading, lookup: &str) -> bool {
    let config = &reading.config;
    config.binds_release_lookup(lookup)
        && reading.deps.dependencies.iter().any(|d| {
            config.timber_for(&d.identity).is_none()
                && if lookup == mise_lookup::LOOKUP {
                    mise_names(d)
                } else {
                    package_manager(d.identity.kind()) == Some(lookup)
                }
        })
}

/// Every dependency of the reading asked of its lookups, batched by lookup.
pub fn ask<G: github::GraphQl, S: timber::StatusSource, R: Run, H: Http>(
    reading: &Reading,
    lookups: Lookups<G, S, R, H>,
) -> BTreeMap<Identity, Vec<Answered>> {
    let checkout = reading.state.path.clone();
    let npm = Npm::new(&lookups.run, checkout.clone());
    let go = Go::new(&lookups.run, checkout.clone());
    let mise = Mise::new(&lookups.run, checkout);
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
            });
        }
    };
    record(&npm, None);
    record(&go, None);
    record(&mise, None);
    record(
        &PythonIndex {
            http: &lookups.http,
            environment: lookups.python_index.clone(),
        },
        None,
    );
    record(
        &CargoIndex {
            http: &lookups.http,
        },
        None,
    );
    record(
        &DepsDev {
            http: &lookups.http,
        },
        None,
    );
    record(&GitHubReleases::new(lookups.github), Some(github::NOTES));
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
            source: lookups.timber,
            bound,
        },
        Some(timber::NOTES),
    );
    answers
}
