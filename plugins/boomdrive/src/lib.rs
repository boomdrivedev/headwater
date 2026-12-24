//! headwater's Boomdrive plugin: the adapter millpond runs, and beside it
//! the bump, the one script of the plugin's kind `headwater/bump`, in
//! [`bump`]. On each run the adapter prints, in the capture contract the
//! family's shared crates define in weir-capture, one capture for each
//! release newer than the pin of any repository of the drive it read, and
//! millpond lands each one once, by its key.
//!
//! The capture of a release:
//! - its key is `release/<label>/<version>` where a watch list of any
//!   repository read declares its dependency, the key swancloud's release
//!   records use, and `release/<type>/<namespace>/<name>/<version>`, from
//!   its Package URL, otherwise;
//! - its source is `release`, and its event time the release's date;
//! - its raw material holds the notes whole, the release as the report its
//!   facts are stated from gives it, and each repository that uses an older
//!   version of it, with its pin and the release's level, advisories,
//!   steps and moves against that pin;
//! - its facts are the release's own, stated for the repositories it is
//!   offered to, else for every one that uses it, against the oldest of
//!   their pins, with the advisories naming the pin of any of them and each
//!   lookup that lists the release for any of them as `lookup`; with
//!   `offered_to`, each repository it is offered to, where any is; the
//!   move to it that each declaration's ecosystem spells as `move` where
//!   any does; where a version since any of their pins holds a breaking
//!   change, the level `major` and each line that says what broke, as
//!   `breaking-changes`; the steps that a host takes by hand, which the notes of
//!   each release from the pin up to it name, as `host-steps`; and the
//!   facts upstream states apart, each under `upstream-`;
//! - it is its own excerpt: the notes, asserted by the upstream, of kind
//!   `ask`, saying that the release is out and what each of those
//!   repositories pins, then what broke, and arguing with the declarations a move changes,
//!   each place written under its repository.
//!
//! It builds every line from the core's releases of the drive, and
//! computes nothing of a release itself.

pub mod bump;

use std::path::Path;

use headwater_core::drive::{self, DriveRelease, RepositoryReport, Use};
use headwater_core::report::{DependencyReport, ReleaseReport, Status};
use headwater_core::{describe_move, Identity};
use serde_json::{json, Map, Value};
use weir_capture::{Completion, Excerpt, Facts, Failure, Key, Line, Nature, Offer, Soaks};

/// The source every capture names.
pub const SOURCE: &str = "release";

/// A capture and the raw files it names, by their paths from the raw place.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Capture {
    pub offer: Offer,
    pub raw: Vec<(String, Vec<u8>)>,
}

/// What one run offers: a capture per newer release, and each dependency
/// or declaration it could not list, with why.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Run {
    pub captures: Vec<Capture>,
    pub failed: Vec<Failure>,
}

impl Run {
    /// The run's lines, in order: each offer, then the completion.
    pub fn lines(&self) -> Vec<Line> {
        self.captures
            .iter()
            .map(|c| Line::Offer(c.offer.clone()))
            .chain(std::iter::once(Line::Done(Completion {
                listed: (self.captures.len() + self.failed.len()) as u64,
                failed: self.failed.clone(),
            })))
            .collect()
    }

    /// Writes every raw file under `raw_dir`, then the lines to `out`.
    pub fn print(&self, raw_dir: &Path, out: &mut dyn std::io::Write) -> std::io::Result<()> {
        for capture in &self.captures {
            for (path, bytes) in &capture.raw {
                let file = raw_dir.join(path);
                if let Some(parent) = file.parent() {
                    std::fs::create_dir_all(parent)?;
                }
                std::fs::write(file, bytes)?;
            }
        }
        for line in self.lines() {
            writeln!(out, "{}", line.to_json())?;
        }
        Ok(())
    }
}

/// The run the reports of a drive's repositories make: each repository's
/// failures, its `why` naming the repository first, then one capture of
/// each release newer than any repository's pin, whatever its tier.
pub fn run(reports: &[RepositoryReport]) -> Run {
    let mut failed: Vec<Failure> = Vec::new();
    for read in reports {
        let named = |why: &str| format!("{}: {why}", read.repository);
        failed.extend(read.report.unread_declarations.iter().map(|u| Failure {
            what: u.location.clone(),
            why: named(&u.reason),
        }));
        let dependencies = read
            .report
            .tiers
            .iter()
            .flat_map(|t| t.dependencies.iter())
            .chain(read.report.unplaced.iter());
        for dependency in dependencies {
            if let Status::Unread { reason } = &dependency.status {
                failed.push(Failure {
                    what: dependency.identity.to_string(),
                    why: named(reason),
                });
            }
        }
    }
    let mut captures = Vec::new();
    for release in drive::releases(reports) {
        match capture(&release) {
            Ok(capture) => captures.push(capture),
            Err(why) => failed.push(Failure {
                what: release.stated.release.release.clone(),
                why,
            }),
        }
    }
    Run { captures, failed }
}

/// The key of a release, by which millpond keeps it once:
/// `release/<label>/<version>` where `label` is a watch list's label of its
/// dependency, and `release/<type>/<namespace>/<name>/<version>`
/// otherwise.
pub fn key(identity: &Identity, label: Option<&str>, version: &str) -> Result<Key, String> {
    let mut segments = vec!["release"];
    match label {
        Some(label) => segments.push(label),
        None => {
            segments.push(identity.kind());
            segments.extend(identity.namespace());
            segments.push(identity.name());
        }
    }
    segments.push(version);
    let text = segments.join("/");
    Key::parse(&text).map_err(|e| format!("the key {text} breaks the key rule: {e:?}"))
}

fn capture(drive: &DriveRelease<'_>) -> Result<Capture, String> {
    let stated = drive.stated;
    let release = stated.release;
    let key = key(drive.identity, drive.label.as_deref(), drive.version)?;
    let event_at = std::iter::once(&stated)
        .chain(&drive.uses)
        .find_map(|u| u.release.date.clone())
        .ok_or("no lookup dated the release, and a capture's event time is its date")?;
    let label = std::iter::once(&stated)
        .chain(&drive.uses)
        .find_map(|u| u.dependency.labels.first().cloned())
        .or_else(|| drive.label.clone())
        .unwrap_or_else(|| drive.identity.name().to_string());
    let base = key.as_str().to_string();
    let notes = release
        .notes
        .iter()
        .find_map(|n| n.text.clone().filter(|_| n.state == "text"));
    let mut raw = Vec::new();
    if let Some(text) = &notes {
        raw.push((format!("{base}/notes.md"), text.clone().into_bytes()));
    }
    let answered = serde_json::to_vec_pretty(release).expect("a release is JSON");
    raw.push((format!("{base}/release.json"), answered));
    let repositories: Vec<Value> = drive.uses.iter().map(repository_use).collect();
    let repositories =
        serde_json::to_vec_pretty(&repositories).expect("each repository's use is JSON");
    raw.push((format!("{base}/repositories.json"), repositories));
    let upstream = match drive.identity.namespace() {
        Some(namespace) => format!("{namespace}/{}", drive.identity.name()),
        None => drive.identity.name().to_string(),
    };
    let pins: Vec<String> = drive
        .stated_uses()
        .map(|u| {
            let pin = u.dependency.pin.version.as_deref().unwrap_or_default();
            format!("{} pins {pin}", u.repository)
        })
        .collect();
    let mut argues_with: Vec<String> = Vec::new();
    for used in drive.stated_uses() {
        for place in places(used.dependency) {
            let place = format!("{}/{place}", used.repository);
            if !argues_with.contains(&place) {
                argues_with.push(place);
            }
        }
    }
    let broke = match breaking_lines(drive) {
        lines if lines.is_empty() => String::new(),
        lines => format!(" It breaks something: {}", lines.join("; ")),
    };
    let excerpt = notes.map(|text| Excerpt {
        text,
        kind: Nature::Ask,
        asserted_by: upstream,
        assertion: format!(
            "{label} {} is released; {}.{broke}",
            drive.version,
            pins.join(", ")
        ),
        subjects: vec!["release".to_string(), label.clone()],
        argues_with,
        position: "release notes".to_string(),
    });
    Ok(Capture {
        offer: Offer {
            key,
            source: SOURCE.to_string(),
            event_at,
            title: Some(format!("{label} {}", drive.version)),
            url: Some(release.link.clone()),
            raw: raw.iter().map(|(path, _)| path.clone()).collect(),
            excerpt,
            facts: facts(drive)?,
            soaks: Soaks::new(),
            wait: None,
        },
        raw,
    })
}

/// Each line that says what broke in the versions since the pins the facts
/// are stated for, once, oldest version first; and of a version with no
/// such line, that it breaks something, and that its notes do not say what
/// or could not be read.
fn breaking_lines(drive: &DriveRelease<'_>) -> Vec<String> {
    let mut lines: Vec<String> = Vec::new();
    for change in &drive.breaking_changes {
        let of_change = change
            .lines_or(|instead| format!("{} breaks something, and {instead}.", change.version));
        for line in of_change {
            if !lines.contains(&line) {
                lines.push(line);
            }
        }
    }
    lines
}

/// The places of a dependency's declarations in its repository: each
/// declaration's location and claims, each once, in order.
fn places(dependency: &DependencyReport) -> Vec<String> {
    let mut places: Vec<String> = Vec::new();
    for declaration in &dependency.declarations {
        for place in std::iter::once(&declaration.location).chain(declaration.claims.iter()) {
            if !places.contains(place) {
                places.push(place.clone());
            }
        }
    }
    places
}

/// One repository's use of a release, as `repositories.json` gives it:
/// whether the release is offered to it, its pin, and the release's level,
/// breaking changes, advisories, steps by hand and moves against that pin, with the places
/// of its declarations.
fn repository_use(used: &Use<'_>) -> Value {
    json!({
        "repository": used.repository,
        "offered": used.offered,
        "pin": used.dependency.pin.version,
        "level": used.release.level,
        "breaking_changes": used.release.breaking_changes,
        "advisories": used.release.facts.get("advisories"),
        "host_steps": used.release.host_steps.as_ref().map(|s| s.fact()),
        "moves": moves(used.dependency, used.release),
        "places": places(used.dependency),
    })
}

/// The moves to `release` that its dependency's declarations' ecosystems
/// spell, each once, in the declarations' order.
pub fn moves(dependency: &DependencyReport, release: &ReleaseReport) -> Vec<String> {
    let tags: Vec<String> = release.attested.iter().map(|a| a.tag.clone()).collect();
    let mut moves: Vec<String> = Vec::new();
    for declaration in &dependency.declarations {
        let inside = release
            .ranges
            .iter()
            .find(|mark| mark.declaration == declaration.location)
            .map(|mark| mark.inside);
        let spelled = describe_move(
            &dependency.identity,
            declaration,
            &release.version,
            &tags,
            inside,
        );
        if let Some(spelled) = spelled.filter(|m| !moves.contains(m)) {
            moves.push(spelled);
        }
    }
    moves
}

/// The release's facts as the core states them for the repositories it
/// is offered to, `offered_to` where any is, the move to it as text where
/// any declaration of the stated repository spells one, each line that says
/// what broke since the pins where any version did, the steps that a
/// host takes by hand since its pin, and the facts upstream states apart,
/// each name under `upstream-`, stated as the offer's facts through weir,
/// which refuses a fact it cannot state, a list of no values among them.
fn facts(drive: &DriveRelease<'_>) -> Result<Facts, String> {
    let stated = drive.stated;
    let release = stated.release;
    let mut all: Map<String, Value> = drive.facts.clone();
    if !drive.offered_to.is_empty() {
        all.insert("offered_to".to_string(), json!(drive.offered_to));
    }
    let moves = moves(stated.dependency, release);
    if !moves.is_empty() {
        all.insert("move".to_string(), Value::String(moves.join("; ")));
    }
    let broke = breaking_lines(drive);
    if !broke.is_empty() {
        all.insert("breaking-changes".to_string(), json!(broke));
    }
    let steps = release.host_steps.as_ref().ok_or_else(|| {
        format!(
            "the report gave {} no steps by hand since the pin, which each capture's facts name",
            release.release
        )
    })?;
    all.insert("host-steps".to_string(), steps.fact());
    for stated in release.upstream_facts.values() {
        for (name, value) in stated {
            all.insert(format!("upstream-{name}"), value.clone());
        }
    }
    Facts::stated(&Value::Object(all)).map_err(|e| format!("its facts are refused: {e}"))
}
