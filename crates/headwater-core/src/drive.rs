//! The releases of a drive's repositories: each release that the report of
//! any repository a run read holds as newer than its pin, given once, with
//! each repository that uses an older version of it, the repositories it
//! is offered to, and the facts its capture states.
//!
//! A release is offered to each repository whose report holds it as newer
//! and whose `[updates] ignore` does not name its identity, in the order
//! the run read them. Its facts are stated for the repositories it is
//! offered to, else for every one that uses it: the facts of the one whose
//! pin is oldest, which gives the greatest level and every step by hand
//! since any of their pins, with the advisories naming the pin of any of
//! them and each lookup that lists the release for any of them, so a
//! version that one of them takes from its timber channel says so whichever
//! pin is oldest. So it is with the breaking changes since the pin of any of
//! them, any of which makes the level major.

use serde_json::{json, Map, Value};

use crate::breaking_changes::BreakingChange;
use crate::declaration::Dependency;
use crate::identity::Identity;
use crate::report::{oldest_first, DependencyReport, ReleaseReport, Report};
use crate::version::{Level, Order, Rules};
use crate::watch;

/// One repository of the drive, named by its clone's `origin`, with the
/// report of its checkout.
#[derive(Clone, Debug, PartialEq)]
pub struct RepositoryReport {
    pub repository: String,
    pub report: Report,
}

/// One repository's use of a release: its dependency and the release as
/// its report gives them, and whether the release is offered to it.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Use<'a> {
    pub repository: &'a str,
    /// Whether the release is offered to it: `[updates] ignore` does not
    /// name its dependency.
    pub offered: bool,
    pub dependency: &'a DependencyReport,
    pub release: &'a ReleaseReport,
}

/// One release of the drive's repositories, given once.
#[derive(Clone, Debug, PartialEq)]
pub struct DriveRelease<'a> {
    pub identity: &'a Identity,
    /// The release as the first report that holds it spells its version.
    pub version: &'a str,
    /// Each repository whose report holds the release as newer than its
    /// pin, in the order read.
    pub uses: Vec<Use<'a>>,
    /// The repositories the release is offered to, each once, in order.
    pub offered_to: Vec<String>,
    /// The repositories its facts are stated for: those it is offered to,
    /// else every one that uses it, in order.
    pub stated_for: Vec<String>,
    /// The use of the one of them whose pin is oldest, the first read
    /// where two are alike or undecided.
    pub stated: Use<'a>,
    /// Each breaking change since the pin of any repository its facts are
    /// stated for, each version once, oldest first.
    pub breaking_changes: Vec<BreakingChange>,
    /// The stated release's facts, with `level` major where there is any
    /// such change, `advisories` those naming the pin of any repository they
    /// are stated for, and `lookup` each release lookup that lists the
    /// release for any of them.
    pub facts: Map<String, Value>,
    /// The first label a watch-list declaration of the identity gives in
    /// any report read, whether or not its repository uses an older
    /// version, so the release's key does not move as repositories fall
    /// behind.
    pub label: Option<String>,
}

impl<'a> DriveRelease<'a> {
    /// The uses of the repositories its facts are stated for, in order.
    pub fn stated_uses(&self) -> impl Iterator<Item = &Use<'a>> {
        self.uses
            .iter()
            .filter(|u| self.stated_for.iter().any(|r| r == u.repository))
    }
}

/// Every release any of `reports` holds as newer than its pin, once, in the
/// order it first appears: by the reports' order, each report's tiers and
/// then its unplaced dependencies, and each dependency's releases newest
/// first, as its report holds them.
pub fn releases(reports: &[RepositoryReport]) -> Vec<DriveRelease<'_>> {
    let mut grouped: Vec<(Rules, Vec<Use<'_>>)> = Vec::new();
    for read in reports {
        for dependency in dependencies(&read.report) {
            let rules = rules_of(dependency);
            for release in dependency.newer.iter().flatten() {
                let used = Use {
                    repository: &read.repository,
                    offered: !dependency.ignored,
                    dependency,
                    release,
                };
                let same = grouped.iter_mut().find(|(rules, uses)| {
                    let first = uses[0];
                    first.dependency.identity == dependency.identity
                        && (first.release.version == release.version
                            || rules.order(&first.release.version, &release.version) == Order::Same)
                });
                match same {
                    Some((_, uses)) => {
                        if !uses.iter().any(|u| u.repository == used.repository) {
                            uses.push(used);
                        }
                    }
                    None => grouped.push((rules, vec![used])),
                }
            }
        }
    }
    grouped
        .into_iter()
        .map(|(rules, uses)| drive_release(reports, rules, uses))
        .collect()
}

fn drive_release<'a>(
    reports: &'a [RepositoryReport],
    rules: Rules,
    uses: Vec<Use<'a>>,
) -> DriveRelease<'a> {
    let first = uses[0];
    let offered_to: Vec<String> = uses
        .iter()
        .filter(|u| u.offered)
        .map(|u| u.repository.to_string())
        .collect();
    let stated_for: Vec<String> = if offered_to.is_empty() {
        uses.iter().map(|u| u.repository.to_string()).collect()
    } else {
        offered_to.clone()
    };
    let stated_uses: Vec<Use<'a>> = uses
        .iter()
        .filter(|u| stated_for.iter().any(|r| r == u.repository))
        .copied()
        .collect();
    let stated = oldest_pin(rules, &stated_uses);
    let mut facts = stated.release.facts.clone();
    if let Some(advisories) = advisories(stated, &stated_uses) {
        facts.insert("advisories".to_string(), advisories);
    }
    facts.insert("lookup".to_string(), json!(lookups(&stated_uses)));
    let breaking_changes = breaking_changes(rules, &stated_uses);
    if !breaking_changes.is_empty() {
        facts.insert("level".to_string(), json!(Level::Major.as_str()));
    }
    DriveRelease {
        identity: &first.dependency.identity,
        version: &first.release.version,
        label: label(reports, &first.dependency.identity),
        uses,
        offered_to,
        stated_for,
        stated,
        breaking_changes,
        facts,
    }
}

/// Each dependency a report holds, its tiers' and then its unplaced.
fn dependencies(report: &Report) -> impl Iterator<Item = &DependencyReport> {
    report
        .tiers
        .iter()
        .flat_map(|t| t.dependencies.iter())
        .chain(report.unplaced.iter())
}

/// The dependency's version rules, by its identity and the tag scheme its
/// declarations state, as `Dependency::rules` gives them.
fn rules_of(dependency: &DependencyReport) -> Rules {
    Dependency {
        identity: dependency.identity.clone(),
        declarations: dependency.declarations.clone(),
    }
    .rules()
}

/// The use whose pin is oldest by `rules`; the first of `uses` where two
/// are alike or undecided. `uses` is never empty, as a release is given
/// only where a report holds it.
fn oldest_pin<'a>(rules: Rules, uses: &[Use<'a>]) -> Use<'a> {
    let pin = |u: &Use<'_>| u.dependency.pin.version.clone().unwrap_or_default();
    let mut oldest = uses[0];
    for candidate in &uses[1..] {
        if rules.order(&pin(candidate), &pin(&oldest)) == Order::Older {
            oldest = *candidate;
        }
    }
    oldest
}

/// The `advisories` fact of the repositories the facts are stated for: the
/// advisories any of their facts names, each once, sorted; else `unread`
/// where any of theirs is; else the word of the oldest pin.
fn advisories(stated: Use<'_>, uses: &[Use<'_>]) -> Option<Value> {
    let words: Vec<&Value> = uses
        .iter()
        .filter_map(|u| u.release.facts.get("advisories"))
        .collect();
    let mut named: Vec<&str> = words
        .iter()
        .filter_map(|w| w.as_array())
        .flatten()
        .filter_map(Value::as_str)
        .collect();
    named.sort_unstable();
    named.dedup();
    if !named.is_empty() {
        return Some(json!(named));
    }
    if words.iter().any(|w| w.as_str() == Some("unread")) {
        return Some(json!("unread"));
    }
    stated.release.facts.get("advisories").cloned()
}

/// The `lookup` fact of the repositories the facts are stated for: each
/// release lookup that lists the release for any of them, each once, in the
/// order read.
fn lookups<'a>(uses: &[Use<'a>]) -> Vec<&'a str> {
    let mut lookups: Vec<&str> = Vec::new();
    for attested in uses.iter().flat_map(|u| &u.release.attested) {
        if !lookups.contains(&attested.lookup.as_str()) {
            lookups.push(&attested.lookup);
        }
    }
    lookups
}

/// The breaking changes that the release has against the pin of any of
/// `uses`, each version once, oldest first: as the first use that has lines
/// of it gives it, else as the first that names it.
fn breaking_changes(rules: Rules, uses: &[Use<'_>]) -> Vec<BreakingChange> {
    let mut changes: Vec<BreakingChange> = Vec::new();
    for change in uses.iter().flat_map(|u| &u.release.breaking_changes) {
        match changes.iter_mut().find(|c| c.version == change.version) {
            None => changes.push(change.clone()),
            Some(given) if given.lines.is_empty() && !change.lines.is_empty() => {
                *given = change.clone();
            }
            Some(_) => {}
        }
    }
    changes.sort_by(|a, b| oldest_first(rules, &a.version, &b.version));
    changes
}

/// The first label a watch-list declaration of `identity` gives in any of
/// `reports`, in the order read.
fn label(reports: &[RepositoryReport], identity: &Identity) -> Option<String> {
    reports
        .iter()
        .flat_map(|r| dependencies(&r.report))
        .filter(|d| d.identity == *identity)
        .flat_map(|d| d.declarations.iter())
        .filter(|d| d.description == watch::PROFILE)
        .find_map(|d| d.label.clone())
}
