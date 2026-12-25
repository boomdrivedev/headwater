//! `headwater check`: the checkout and its binding read, refusing a
//! binding it cannot read with nothing asked; each dependency channel of
//! its pins asked once, through the timber lookup or the branch lookup;
//! each pin judged, and each declaration it could not read judged unread,
//! failing the check, where an address it gives names a repository the
//! binding names or it gives none the check can parse, and outside the
//! check's scope otherwise; and the check rendered as text for a person or
//! as one JSON document for a program. It writes nothing: it opens no
//! store, keeps no notes and changes no file, and asks every channel on
//! every run, whatever a scan holds.

use std::fmt::Write;
use std::path::Path;

use headwater_core::check::{self, Check, PinCheck, Scope, UnreadCheck, Verdict};
use headwater_core::config::DependencyChannel;
use headwater_core::config::{self, Config};
use headwater_core::reading::repository;
use headwater_core::seams::ChannelAnswers;
use headwater_core::{read_repository, Pin};
use headwater_lookups::channels::Channels;
use headwater_lookups::git::Branches;
use headwater_lookups::seams::{HostRun, Run};
use headwater_lookups::timber::VersionsSource;
use headwater_lookups::HostTimber;

use crate::scan::{host_drive, TimberDrive};

/// The lookups a dependency channel is asked through, for a check and for
/// a bump: any source of timber's versions and the drive it is asked about,
/// and any runner of `gh`, real or recorded.
pub struct Lookups<S: VersionsSource, R: Run> {
    pub timber: S,
    pub drive: TimberDrive,
    pub run: R,
}

impl Lookups<HostTimber, HostRun> {
    /// The host's own, for a command that names the drive `named`.
    pub fn of_host(named: Option<String>) -> Self {
        Lookups {
            timber: HostTimber::default(),
            drive: host_drive(named),
            run: HostRun,
        }
    }
}

/// Each dependency channel of `asks`, of the checkout at `repo`, asked
/// once. The drive timber is asked about is taken only where one of them is
/// a timber channel.
pub fn ask<S: VersionsSource, R: Run>(
    repo: &Path,
    lookups: Lookups<S, R>,
    asks: &[check::Asked],
) -> ChannelAnswers {
    let on_timber =
        |asked: &check::Asked| matches!(asked.channel, DependencyChannel::Timber { .. });
    let drive = if asks.iter().any(on_timber) {
        (lookups.drive)(repository(repo).ok().as_deref())
    } else {
        Err("no package on a timber channel is asked about".to_string())
    };
    Channels {
        timber: lookups.timber,
        drive,
        branches: Branches::new(lookups.run, repo),
    }
    .ask(asks)
}

/// The check of the checkout at `repo`, or why its binding refuses it,
/// in which case nothing is asked.
pub fn check<S: VersionsSource, R: Run>(
    repo: &Path,
    lookups: Lookups<S, R>,
) -> Result<Check, String> {
    if let Ok(text) = std::fs::read_to_string(repo.join(config::PATH)) {
        Config::parse(&text).map_err(|refused| refused.to_string())?;
    }
    let reading = read_repository(repo);
    let answers = ask(repo, lookups, &check::asks(&reading));
    Ok(check::judge(&reading, &answers))
}

/// How a pin's line gives it: a version, else the commit its lock
/// records, else unknown.
fn pin_of(pin: &PinCheck) -> String {
    match (&pin.pin, &pin.revision) {
        (Pin::Known(version), _) => version.clone(),
        (Pin::Unknown(_), Some(commit)) => format!("commit {commit}"),
        (Pin::Unknown(_), None) => "an unknown pin".to_string(),
    }
}

/// How an unread declaration's line gives its scope: `unread` with the
/// repository its address names, or with its address that cannot be
/// parsed, or alone where it gives no address; or `outside the check's
/// scope` with its type and its address.
fn scope_of(unread: &UnreadCheck) -> String {
    let input = unread
        .input
        .as_ref()
        .map(|input| format!("{} {}", input.kind, input.address));
    match (&unread.scope, input) {
        (Scope::Bound { repository }, Some(input)) => {
            format!("unread: {input} names {repository}")
        }
        (Scope::Bound { repository }, None) => format!("unread: names {repository}"),
        (Scope::Unparsed, Some(input)) => format!("unread: {input} cannot be parsed"),
        (Scope::Unparsed, None) => "unread".to_string(),
        (Scope::Outside, Some(input)) => {
            format!("outside the check's scope: {input} names no repository the binding names")
        }
        (Scope::Outside, None) => "outside the check's scope".to_string(),
    }
}

/// The check for a person: a line for each pin held to a channel, with one
/// under it where its channel's newer version is not offered, a line
/// for each declaration that could not be read with its scope, and a last
/// line of the counts.
pub fn text(check: &Check) -> String {
    let mut out = String::new();
    for pin in &check.pins {
        let name = pin
            .label
            .clone()
            .unwrap_or_else(|| pin.identity.to_string());
        let verdict = match &pin.verdict {
            Verdict::Held => "held".to_string(),
            Verdict::Refused(why) => format!("refused: {why}"),
            Verdict::Unreached(why) => format!("unreached: {why}"),
        };
        let _ = writeln!(
            out,
            "{name} {} at {}, {}: {verdict}",
            pin_of(pin),
            pin.location,
            pin.channel
        );
        if let Some(why) = &pin.not_offered {
            let _ = writeln!(out, "  {why}");
        }
    }
    for unread in &check.unread {
        let _ = writeln!(
            out,
            "{} ({}): {}: {}",
            unread.location,
            unread.description,
            scope_of(unread),
            unread.reason
        );
    }
    let counts = check.counts;
    let _ = writeln!(
        out,
        "{} held, {} refused, {} unreached, {} unread; {} {} with no dependency channel",
        counts.held,
        counts.refused,
        counts.unreached,
        counts.unread,
        counts.no_channel,
        if counts.no_channel == 1 {
            "dependency"
        } else {
            "dependencies"
        }
    );
    out
}

/// The check for a program: one JSON document holding all the text gives.
pub fn json(check: &Check) -> String {
    serde_json::to_string_pretty(check).expect("a check serializes") + "\n"
}
