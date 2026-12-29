//! The report for a person: a projection of the JSON form, holding
//! nothing it does not. Its head names the drive, the store and the
//! repository the held state is kept for, and where it was not read or not
//! written, why; each tier's line says whether this run asked
//! it, when its newest scan began, and that it is due or when it falls
//! due. A dependency's line says where the repository takes no update of
//! it, its releases given all the same. Under each dependency, a lookup that failed beside a listing held
//! says whose releases are given; under a release, each version since the
//! pin that holds a breaking change, with each line that says what broke, or
//! why there is none; each release's notes are given in the
//! leading portion asked for, cut at a line's end, with their whole size,
//! a skipped release marked so, and how many releases its
//! acknowledgements leave out, with each one that leaves one out;
//! and after its releases, each advisory not withdrawn naming its pins, or
//! that its advisories are unread and why, never that the dependency is
//! not affected.

use std::fmt::Write;

use headwater_core::held::Word;
use headwater_core::report::{
    AcknowledgementReport, AdvisoriesStatus, DependencyReport, ReleaseReport, Status, TierReport,
};
use headwater_core::Report;

/// The report as text.
pub fn text(report: &Report) -> String {
    let mut out = String::new();
    let commit = report.repository.commit.as_deref().unwrap_or("no commit");
    let changes = if report.repository.changes {
        ", with uncommitted changes"
    } else {
        ""
    };
    let _ = writeln!(
        out,
        "{} at {}{changes}, asked {}",
        report.repository.path.display(),
        short(commit),
        report.asked_at
    );
    let held = &report.held;
    let _ = writeln!(
        out,
        "held state: drive {}, store {}, {}",
        held.drive.as_deref().unwrap_or("none"),
        held.store.as_deref().unwrap_or("none"),
        held.repository.as_deref().map_or_else(
            || "no repository".to_string(),
            |repository| format!("repository {repository}")
        )
    );
    let reason = held.reason.as_deref().unwrap_or("no reason given");
    if !held.read {
        let _ = writeln!(out, "held state not read: {reason}");
    } else if !held.written {
        let _ = writeln!(out, "held state not written: {reason}");
    }
    for unread in &report.unread_declarations {
        let _ = writeln!(out, "unread  {}: {}", unread.location, unread.reason);
    }
    for dependency in &report.unplaced {
        dependency_text(&mut out, dependency);
    }
    for tier in &report.tiers {
        let _ = writeln!(out, "\n{}", tier_line(tier));
        for dependency in &tier.dependencies {
            dependency_text(&mut out, dependency);
        }
    }
    out
}

/// A tier's line: its name and cadence, whether this run asked it, when its
/// newest scan began, and that it is due or when it falls due.
fn tier_line(tier: &TierReport) -> String {
    let asked = if tier.asked { "asked" } else { "not asked" };
    let newest = tier.newest_scan.as_deref().map_or_else(
        || "never scanned".to_string(),
        |at| format!("newest scan {at}"),
    );
    let due = match (&tier.due_at, tier.due) {
        (Some(at), false) => format!("due at {at}"),
        _ => "due".to_string(),
    };
    format!(
        "tier {} (cadence {}): {asked}, {newest}, {due}",
        tier.name, tier.cadence
    )
}

fn short(commit: &str) -> &str {
    commit.get(..12).unwrap_or(commit)
}

fn dependency_text(out: &mut String, dependency: &DependencyReport) {
    let label = dependency.labels.join(", ");
    let pin = match (&dependency.pin.version, &dependency.pin.unknown) {
        (Some(version), _) => format!("pins {version}"),
        (None, Some(why)) => format!("pin unknown ({why})"),
        (None, None) => "pin unknown".to_string(),
    };
    let state = match (&dependency.status, &dependency.newer) {
        (Status::KnownToNoLookup, _) => "known to no lookup".to_string(),
        (Status::Unread { reason }, _) => format!("unread: {reason}"),
        (Status::Read, Some(newer)) if newer.is_empty() => "nothing newer".to_string(),
        (Status::Read, Some(newer)) => format!("{} newer", newer.len()),
        (Status::Read, None) => "no newer releases can be told".to_string(),
    };
    let ignored = if dependency.ignored {
        "  takes no update ([updates] ignore)"
    } else {
        ""
    };
    let _ = writeln!(
        out,
        "\n  {label}  {}  {pin}  {state}{ignored}",
        dependency.identity
    );
    for lookup in &dependency.lookups {
        if let (Some(reason), Some(held)) = (&lookup.reason, &lookup.held) {
            let _ = writeln!(
                out,
                "    {} unreached: {reason}; its releases are {}'s answer of {}",
                lookup.lookup, lookup.lookup, held.asked_at
            );
        }
    }
    for release in dependency.newer.iter().flatten() {
        release_text(out, release);
    }
    for release in &dependency.undecided {
        let _ = write!(out, "    (order undecided) ");
        release_text(out, release);
    }
    if let Some(newest) = &dependency.newest {
        let _ = writeln!(out, "    newest listed: {} {}", newest.version, newest.link);
    }
    acknowledgements_text(out, dependency);
    if dependency.prereleases_left_out > 0 {
        let _ = writeln!(
            out,
            "    {} newer prereleases left out: neither the pin nor the tier asks for them",
            dependency.prereleases_left_out
        );
    }
    advisories_text(out, dependency);
}

/// How many releases the dependency's acknowledgements leave out, and
/// each acknowledgement that leaves one out, with its word, who gave it
/// and when: the latest of its release, a dismissal, or a skip whose
/// release the report does not hold.
fn acknowledgements_text(out: &mut String, dependency: &DependencyReport) {
    if dependency.left_out_by_acknowledgements == 0 {
        return;
    }
    let count = dependency.left_out_by_acknowledgements;
    let releases = if count == 1 { "release" } else { "releases" };
    let _ = writeln!(out, "    {count} {releases} left out by acknowledgements");
    let held: Vec<&str> = dependency
        .newer
        .iter()
        .flatten()
        .chain(&dependency.undecided)
        .map(|r| r.version.as_str())
        .collect();
    // The acknowledgements are oldest first, so the last of each release
    // is its latest, which decides it.
    let mut latest: Vec<&AcknowledgementReport> = Vec::new();
    for given in &dependency.acknowledgements {
        latest.retain(|a| a.version != given.version);
        latest.push(given);
    }
    for given in latest {
        let leaves_out = matches!(given.word, Word::Dismissed | Word::Skipped)
            && !held.contains(&given.version.as_str());
        if leaves_out {
            let _ = writeln!(
                out,
                "    {} {} by {} at {}",
                given.version,
                given.word.as_str(),
                given.by,
                given.at
            );
        }
    }
}

/// Each advisory not withdrawn naming the dependency's pins, with its
/// summary on the next line; and where its advisories are unread, why.
/// Nothing where they were read and name no pin, or could not be asked,
/// as the text says nothing else of a dependency's lookups but its state.
fn advisories_text(out: &mut String, dependency: &DependencyReport) {
    for advisory in dependency
        .advisories
        .named
        .iter()
        .filter(|a| a.withdrawn.is_none())
    {
        let mut line = format!("    advisory {}", advisory.advisory);
        if !advisory.aliases.is_empty() {
            let _ = write!(line, " ({})", advisory.aliases.join(", "));
        }
        if let Some(severity) = &advisory.database_severity {
            let _ = write!(line, " {severity}");
        }
        let _ = writeln!(
            out,
            "{line} names {} {}",
            advisory.pins.join(", "),
            advisory.link
        );
        if let Some(summary) = &advisory.summary {
            let _ = writeln!(out, "      {summary}");
        }
    }
    if let AdvisoriesStatus::Unread { reason } = &dependency.advisories.status {
        let _ = writeln!(out, "    advisories unread: {reason}");
    }
}

fn release_text(out: &mut String, release: &ReleaseReport) {
    let date = release
        .date
        .as_deref()
        .and_then(|d| d.get(..10))
        .unwrap_or("undated");
    let skipped = if release.skipped { "  (skipped)" } else { "" };
    let _ = writeln!(
        out,
        "    {:<14} {:<10} {date}  {}{skipped}",
        release.version,
        release.level.as_str(),
        release.link
    );
    for change in &release.breaking_changes {
        for line in change.lines_or(str::to_string) {
            let _ = writeln!(out, "      breaking change in {}: {line}", change.version);
        }
    }
    for file in &release.missing_files {
        let _ = writeln!(
            out,
            "      not there yet: {} ({})",
            file.address, file.reason
        );
    }
    for notes in &release.notes {
        match (notes.state, &notes.text) {
            ("text", Some(text)) => {
                for line in text.lines() {
                    let _ = writeln!(out, "      | {line}");
                }
                if notes.whole == Some(false) {
                    let _ = writeln!(
                        out,
                        "      | ... ({} bytes in all; --notes-bytes 0 gives them whole)",
                        notes.bytes.unwrap_or_default()
                    );
                }
            }
            ("wrote_nothing", _) => {
                let _ = writeln!(out, "      | (upstream wrote no notes)");
            }
            (_, _) => {
                let _ = writeln!(
                    out,
                    "      | (notes unread: {})",
                    notes.reason.as_deref().unwrap_or("no reason given")
                );
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_tiers_line_gives_its_cadence_as_written() {
        let tier = TierReport {
            name: "favorites".into(),
            cadence: "90m".into(),
            cadence_seconds: 5400,
            prereleases: false,
            asked: true,
            newest_scan: None,
            last_complete_scan: None,
            due: true,
            due_at: None,
            dependencies: vec![],
        };
        assert_eq!(
            tier_line(&tier),
            "tier favorites (cadence 90m): asked, never scanned, due"
        );
    }
}
