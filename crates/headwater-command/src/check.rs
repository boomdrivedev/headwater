//! `headwater check`: the checkout and its binding read, refusing a
//! binding it cannot read with nothing asked; each dependency channel of
//! its pins asked once, through the timber lookup or the branch lookup;
//! each pin judged, and each declaration it could not read judged unread,
//! failing the check, where an address it gives names a repository the
//! binding names or it gives none the check can parse, and outside the
//! check's scope otherwise; and the check rendered as text for a person or
//! as one JSON document for a program. It writes nothing: it opens no
//! store, keeps no notes and changes no file, and asks every channel on
//! every run, whatever a scan holds. With `--base`, a pin that the revision
//! named holds at the same version fails nothing; where git cannot read
//! that revision, nothing is asked. With `--onto`, a bolt's channel that the
//! binding names is refused on the default branch.

use std::fmt::Write;
use std::path::Path;

use headwater_core::check::{
    self, BaseCheck, BoltChannels, Check, PinBase, PinCheck, PinState, Scope, SettingsChange,
    UnreadCheck, Verdict,
};
use headwater_core::config::DependencyChannel;
use headwater_core::config::{self, Config};
use headwater_core::reading::repository;
use headwater_core::seams::ChannelAnswers;
use headwater_core::{read_repository, read_with_base, Pin};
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
    binding_reads(repo)?;
    let reading = read_repository(repo);
    let answers = ask(repo, lookups, &check::asks(&reading));
    Ok(check::judge(&reading, &answers))
}

/// The check of the checkout at `repo` against the base that `revision`
/// names, or why its binding refuses it or git cannot read the base, in
/// either of which cases nothing is asked.
pub fn check_with_base<S: VersionsSource, R: Run>(
    repo: &Path,
    revision: &str,
    lookups: Lookups<S, R>,
) -> Result<Check, String> {
    binding_reads(repo)?;
    let (reading, base) = read_with_base(repo, revision)
        .map_err(|why| format!("the base {revision} cannot be read: {why}"))?;
    let answers = ask(repo, lookups, &check::asks(&reading));
    Ok(check::judge_with_base(&reading, &base, &answers))
}

/// Refuses a checkout whose binding cannot be read.
fn binding_reads(repo: &Path) -> Result<(), String> {
    if let Ok(text) = std::fs::read_to_string(repo.join(config::PATH)) {
        Config::parse(&text).map_err(|refused| refused.to_string())?;
    }
    Ok(())
}

/// How a line gives a pin: a version, else the commit its lock records,
/// else unknown.
fn pin_of(pin: &Pin, revision: Option<&String>) -> String {
    match (pin, revision) {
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

/// How a pin's line says that it stands to the base, with the change of the
/// settings that it is judged anew for.
fn stand_of(base: &PinBase, channel: &DependencyChannel) -> String {
    let (state, joined) = match (base.state, &base.from) {
        (PinState::HeldByBase, _) => ("held by the base".to_string(), ","),
        (PinState::Moved, Some(from)) => {
            // A branch is asked about the commit, whatever the pin spells.
            let from = match (channel, &from.revision) {
                (DependencyChannel::Git { .. }, Some(commit)) => format!("commit {commit}"),
                (_, revision) => pin_of(&from.pin, revision.as_ref()),
            };
            (format!("moved from {from}"), ", and")
        }
        (PinState::Moved, None) => ("moved".to_string(), ", and"),
        (PinState::New, _) => ("new".to_string(), ", since"),
    };
    match &base.settings {
        None => state,
        Some(SettingsChange { from, to: Some(to) }) => {
            format!("{state}{joined} the change moves its channel from {from} to {to}")
        }
        Some(SettingsChange { to: None, .. }) => {
            format!(
                "{state}{joined} the change takes it out of {}",
                config::PATH
            )
        }
    }
}

/// The line of each bolt's channel that the settings name: refused on the
/// default branch, named on another, and not judged where the branch was not
/// given.
fn bolt_lines(bolts: &BoltChannels) -> Vec<String> {
    let path = config::PATH;
    bolts
        .named
        .iter()
        .map(|bolt| {
            let named = format!(
                "it names {}, a bolt's channel, for {}",
                bolt.channel,
                bolt.of.join(", ")
            );
            match &bolts.onto {
                None => format!(
                    "{path}: not judged: {named}, which the default branch may not take; give the branch that the change lands on by --onto"
                ),
                Some(onto) if bolts.fails => {
                    let default = &onto.default_branch;
                    format!(
                        "{path}: refused: {named}, and {default}, the default branch, takes none: name a channel that {default} may follow, such as stable, and move each pin to a version that it held"
                    )
                }
                Some(onto) => format!(
                    "{path}: {named}, which {} may take, and {}, the default branch, may not",
                    onto.branch, onto.default_branch
                ),
            }
        })
        .collect()
}

/// The name a pin's lines give its dependency.
fn name_of(pin: &PinCheck) -> String {
    pin.label
        .clone()
        .unwrap_or_else(|| pin.identity.to_string())
}

/// The lines of what the change does to the settings and of what of the
/// base did not parse.
fn base_lines(check: &Check, base: &BaseCheck) -> Vec<String> {
    let path = config::PATH;
    let mut lines = Vec::new();
    for channel in &base.channels {
        let name = check
            .pins
            .iter()
            .find(|pin| pin.identity == channel.identity)
            .map_or_else(|| channel.identity.to_string(), name_of);
        let from = &channel.change.from;
        lines.push(match &channel.change.to {
            Some(to) => format!("{path}: the change moves {name} from {from} to {to}"),
            None => format!("{path}: the change takes {name} out, which the base names for {from}"),
        });
    }
    for description in &base.descriptions {
        lines.push(format!(
            "{path}: the change takes the dependency description {description} out, and the check still reads it"
        ));
    }
    if let Some(why) = &base.settings_unread {
        lines.push(format!(
            "{path} of the base: unread, so every pin counts as new: {why}"
        ));
    }
    for unread in &base.unread {
        lines.push(format!(
            "{} of the base: unread, so a pin it may hold counts as new: {}",
            unread.location, unread.reason
        ));
    }
    lines
}

/// The check for a person: a line for each pin held to a channel, with one
/// under it where its channel's newer version is not offered, a line
/// for each declaration that could not be read with its scope, and a last
/// line of the counts. The pins that fail the check come first, then those
/// refused or unreached that the base holds, then the others. Each bolt's
/// channel that the settings name follows them, and then the base's lines.
pub fn text(check: &Check) -> String {
    let mut out = String::new();
    let mut pins: Vec<&PinCheck> = check.pins.iter().collect();
    pins.sort_by_key(|pin| (!pin.fails(), pin.verdict == Verdict::Held));
    for pin in pins {
        let name = name_of(pin);
        let verdict = match &pin.verdict {
            Verdict::Held => "held".to_string(),
            Verdict::Refused(why) => format!("refused: {why}"),
            Verdict::Unreached(why) => format!("unreached: {why}"),
        };
        let stand = pin.base.as_ref().map_or_else(String::new, |base| {
            format!("{}: ", stand_of(base, &pin.channel))
        });
        let _ = writeln!(
            out,
            "{name} {} at {}, {}: {stand}{verdict}",
            pin_of(&pin.pin, pin.revision.as_ref()),
            pin.location,
            pin.channel
        );
        if let Some(why) = &pin.not_offered {
            let _ = writeln!(out, "  {why}");
        }
    }
    for line in check.bolt_channels.iter().flat_map(bolt_lines) {
        let _ = writeln!(out, "{line}");
    }
    if let Some(base) = &check.base {
        for line in base_lines(check, base) {
            let _ = writeln!(out, "{line}");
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
    let by_base = match counts.held_by_base {
        None => String::new(),
        Some(1) => "; 1 refused or unreached pin is held by the base and fails nothing".to_string(),
        Some(n) => {
            format!("; {n} refused or unreached pins are held by the base and fail nothing")
        }
    };
    let _ = writeln!(
        out,
        "{} held, {} refused, {} unreached, {} unread; {} {} with no dependency channel{by_base}",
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
