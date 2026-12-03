//! A scan (model section 5): one reading of the repository state, each
//! dependency asked of the release lookup the binding gives it, each known
//! pin asked of every advisory lookup the binding binds that knows its
//! identity, and the report derived from their answers. Every tier is
//! scanned whether due or not: this version keeps no held state, so every
//! scan reaches its lookups.

use std::collections::BTreeMap;
use std::path::Path;

use headwater_core::config::Config;
use headwater_core::declaration::Pin;
use headwater_core::report::{AdvisoryAnswered, Answered};
use headwater_core::seams::{AdvisoryLookup, AdvisoryQuery, Query, ReleaseLookup};
use headwater_core::{derive, read_repository, Identity, Options, Reading, Report};
use headwater_lookups::timber::Bound;
use headwater_lookups::{
    github, osv, timber, GhCli, GitHubReleases, HostServer, Osv, OsvHttps, Timber,
};

/// The lookups a scan asks: any GitHub GraphQL endpoint, any timber
/// status source and any transport to OSV's API, real or recorded.
pub struct Lookups<G: github::GraphQl, S: timber::StatusSource, O: osv::OsvApi> {
    pub github: G,
    pub timber: S,
    pub osv: O,
}

impl Default for Lookups<GhCli, HostServer, OsvHttps> {
    fn default() -> Self {
        Lookups {
            github: GhCli,
            timber: HostServer::default(),
            osv: OsvHttps::default(),
        }
    }
}

/// Which lookup answers for `identity` under the binding (51; C.3): the
/// timber lookup where the binding names it, and then no other; GitHub
/// releases for every other `pkg:github` identity; none otherwise.
fn lookup_for(config: &Config, identity: &Identity) -> Option<&'static str> {
    if config.timber_for(identity).is_some() && config.binds_release_lookup(timber::LOOKUP) {
        return Some(timber::LOOKUP);
    }
    if identity.kind() == "github" && config.binds_release_lookup(github::LOOKUP) {
        return Some(github::LOOKUP);
    }
    None
}

/// The report of the checkout at `repo`.
pub fn scan<G: github::GraphQl, S: timber::StatusSource, O: osv::OsvApi>(
    repo: &Path,
    lookups: Lookups<G, S, O>,
    options: &Options,
) -> Report {
    report(&read_repository(repo), lookups, options)
}

/// The report of `reading`: its release lookups' answers and its advisory
/// lookups', derived together (D9).
pub fn report<G: github::GraphQl, S: timber::StatusSource, O: osv::OsvApi>(
    reading: &Reading,
    lookups: Lookups<G, S, O>,
    options: &Options,
) -> Report {
    let advisories = ask_advisories(reading, &[&Osv::new(lookups.osv)]);
    let answers = ask(reading, lookups.github, lookups.timber);
    derive(reading, &answers, &advisories, options)
}

/// Each advisory lookup of `lookups` the binding binds asked, for every
/// dependency of the reading whose identity it knows, unplaced ones among
/// them, about each distinct known pin of its declarations, and about no
/// unknown pin (18, 51, 59).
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

/// Every dependency of the reading asked of its release lookup, batched
/// by lookup.
pub fn ask<G: github::GraphQl, S: timber::StatusSource>(
    reading: &Reading,
    graphql: G,
    status: S,
) -> BTreeMap<Identity, Vec<Answered>> {
    let mut by_lookup: BTreeMap<&str, Vec<Query>> = BTreeMap::new();
    for dependency in &reading.deps.dependencies {
        if let Some(lookup) = lookup_for(&reading.config, &dependency.identity) {
            by_lookup.entry(lookup).or_default().push(Query {
                identity: dependency.identity.clone(),
                tag_scheme: dependency.tag_scheme(),
            });
        }
    }
    let mut answers: BTreeMap<Identity, Vec<Answered>> = BTreeMap::new();
    let mut record = |lookup: &dyn ReleaseLookup, notes: &str, queries: &[Query]| {
        for (identity, listing) in lookup.list_releases(queries) {
            answers.entry(identity).or_default().push(Answered {
                lookup: lookup.name().to_string(),
                notes_lookup: Some(notes.to_string()),
                listing,
            });
        }
    };
    if let Some(queries) = by_lookup.get(github::LOOKUP) {
        record(&GitHubReleases::new(graphql), github::NOTES, queries);
    }
    if let Some(queries) = by_lookup.get(timber::LOOKUP) {
        let bound = queries
            .iter()
            .filter_map(|q| {
                reading.config.timber_for(&q.identity).map(|b| Bound {
                    identity: q.identity.clone(),
                    channel: b.channel.clone(),
                    component: b.component.clone(),
                })
            })
            .collect();
        let lookup = Timber {
            source: status,
            bound,
        };
        record(&lookup, timber::NOTES, queries);
    }
    answers
}
