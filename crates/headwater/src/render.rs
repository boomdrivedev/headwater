//! The report for a person: a projection of the JSON form, holding
//! nothing it does not. Each release's notes are given in the leading
//! portion asked for, cut at a line's end, with their whole size; and
//! under each dependency, after its releases, each advisory not withdrawn
//! naming its pins, or that its advisories are unread and why, never that
//! the dependency is not affected.

use std::fmt::Write;

use headwater_core::report::{AdvisoriesStatus, DependencyReport, ReleaseReport, Status};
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
    for unread in &report.unread_declarations {
        let _ = writeln!(out, "unread  {}: {}", unread.location, unread.reason);
    }
    for dependency in &report.unplaced {
        dependency_text(&mut out, dependency);
    }
    for tier in &report.tiers {
        let _ = writeln!(out, "\ntier {} (cadence {})", tier.name, tier.cadence);
        for dependency in &tier.dependencies {
            dependency_text(&mut out, dependency);
        }
    }
    out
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
    let _ = writeln!(out, "\n  {label}  {}  {pin}  {state}", dependency.identity);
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
    if dependency.prereleases_left_out > 0 {
        let _ = writeln!(
            out,
            "    {} newer prereleases left out: neither the pin nor the tier asks for them",
            dependency.prereleases_left_out
        );
    }
    advisories_text(out, dependency);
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
    let _ = writeln!(
        out,
        "    {:<14} {:<10} {date}  {}",
        release.version,
        release.level.as_str(),
        release.link
    );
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
