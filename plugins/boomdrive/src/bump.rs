//! The bump, `headwater bump <params>`: the one script of the kind
//! `headwater/bump`. It reads the releases a launch's parameters name,
//! spells each dependency's move from the place's checkout, runs it there,
//! commits each dependency that reached its release, and says by its exit
//! whether the place may land with no agent
//! (`an-update-lands-with-no-agent-only-where-no-release-asks-a-step-by-hand`).
//!
//! A dependency that has a dependency channel moves only to that
//! channel's head, which the bump asks before it plans a move
//! (`dependency-channels-are-named-in-headwater-and-checked-in-the-merge-gate`).
//! On a timber channel the parameters name only the dependency: the bump
//! moves it to the head as it is now, with the steps by hand that timber's
//! notes name since the pin, and never back
//! (`no-pin-goes-back-with-a-channel-and-a-fix-goes-out-as-a-new-version`).
//! On a branch, a release that is not the head is named not moved.
//!
//! It runs no text the parameters carry: their `move` is read as nothing,
//! and a version holds only characters a shell reads as text, so each
//! move it runs is headwater's own words
//! (`headwaters-plugin-carries-the-whole-update-path-as-one-package`).

use std::cmp::Ordering;
use std::fmt;
use std::io::Write;
use std::path::Path;
use std::process::{Command, Stdio};

use headwater_core::check::Asked;
use headwater_core::config::{CommitType, DependencyChannel};
use headwater_core::host_steps::steps_named;
use headwater_core::seams::{ComponentNotes, NotesAnswer};
use headwater_core::{
    describe_move, read_repository, Dependency, Identity, Order, Pin, Reading, Rules, TagScheme,
};
use serde_json::Value;

/// What the notes of the releases since a dependency's pin say a host
/// does by hand: nothing, unknown, or each step.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Steps {
    /// No release since the pin names a step by hand.
    None,
    /// The notes of a release since the pin could not be read, or the
    /// capture said nothing of them.
    Unread,
    /// Each step by hand that a release since the pin names.
    Named(Vec<String>),
}

/// One release a launch names: its dependency, its version and the steps
/// by hand since the pin.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Release {
    pub identity: Identity,
    pub version: String,
    pub steps: Steps,
}

/// The releases of a launch's parameters, in their order.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Params {
    pub releases: Vec<Release>,
}

/// Parameters out of their form: the field, by its place in the list, and
/// why.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Refusal {
    pub field: String,
    pub why: String,
}

impl fmt::Display for Refusal {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}: {}", self.field, self.why)
    }
}

fn refuse(field: impl Into<String>, why: impl Into<String>) -> Refusal {
    Refusal {
        field: field.into(),
        why: why.into(),
    }
}

/// Whether a version's character is one a shell reads as text alone.
fn version_char(c: char) -> bool {
    c.is_ascii_alphanumeric() || matches!(c, '.' | '+' | '-' | '_' | '~')
}

/// Why `version` is of no form that a move may carry; none where a shell
/// reads all of it as text.
fn unfit(version: &str) -> Option<String> {
    let c = version.chars().find(|c| !version_char(*c))?;
    Some(format!(
        "holds {c:?}, and a version holds only ASCII letters, digits and . + - _ ~"
    ))
}

impl Params {
    /// The parameters `text` spells: a JSON list of at least one fact
    /// object per release, each naming its `identity` and `version`, and
    /// its `host-steps` where the capture gives them. Every other fact is
    /// read as nothing.
    pub fn read(text: &str) -> Result<Params, Refusal> {
        let json: Value =
            serde_json::from_str(text).map_err(|e| refuse("params", format!("not JSON: {e}")))?;
        let Value::Array(list) = json else {
            return Err(refuse(
                "params",
                "not a list of fact objects, one for each release",
            ));
        };
        if list.is_empty() {
            return Err(refuse("params", "a list of no releases"));
        }
        let releases = list
            .iter()
            .enumerate()
            .map(|(n, given)| release(n, given))
            .collect::<Result<Vec<_>, _>>()?;
        Ok(Params { releases })
    }
}

fn release(n: usize, given: &Value) -> Result<Release, Refusal> {
    let at = format!("params[{n}]");
    let Value::Object(facts) = given else {
        return Err(refuse(&at, "not a fact object"));
    };
    let text = |name: &str| -> Result<&str, Refusal> {
        match facts.get(name) {
            None => Err(refuse(format!("{at}.{name}"), "absent")),
            Some(Value::String(text)) => Ok(text),
            Some(_) => Err(refuse(format!("{at}.{name}"), "not text")),
        }
    };
    let identity = text("identity")?;
    let identity = Identity::parse(identity).ok_or_else(|| {
        refuse(
            format!("{at}.identity"),
            format!("{identity} is no Package URL headwater reads"),
        )
    })?;
    let version = text("version")?;
    if version.is_empty() {
        return Err(refuse(format!("{at}.version"), "empty"));
    }
    if let Some(why) = unfit(version) {
        return Err(refuse(format!("{at}.version"), format!("{version} {why}")));
    }
    let steps = steps(&format!("{at}.host-steps"), facts.get("host-steps"))?;
    Ok(Release {
        identity,
        version: version.to_string(),
        steps,
    })
}

/// `host-steps` as a capture states it: `none`, `unread`, one step, or a
/// list of steps. weir spells a fact of one value as the value, so one
/// step comes as its text; an absent fact is notes unread.
fn steps(field: &str, given: Option<&Value>) -> Result<Steps, Refusal> {
    match given {
        None => Ok(Steps::Unread),
        Some(Value::String(text)) => Ok(match text.as_str() {
            "none" => Steps::None,
            "unread" => Steps::Unread,
            step => Steps::Named(vec![step.to_string()]),
        }),
        Some(Value::Array(list)) if list.is_empty() => Err(refuse(
            field,
            "a list of no steps, where none says there is none",
        )),
        Some(Value::Array(list)) => list
            .iter()
            .enumerate()
            .map(|(n, step)| match step {
                Value::String(step) => Ok(step.clone()),
                _ => Err(refuse(format!("{field}[{n}]"), "not text")),
            })
            .collect::<Result<Vec<_>, _>>()
            .map(Steps::Named),
        Some(_) => Err(refuse(
            field,
            "neither none, unread, a step nor a list of steps",
        )),
    }
}

/// What the bump does for one dependency.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Verdict {
    /// Run each move, in order, in the checkout.
    Move(Vec<String>),
    /// Nothing: the checkout pins the release or newer.
    Met,
    /// Nothing, and why the bump cannot move it.
    Cannot(String),
}

/// One dependency the bump takes: its identity and name, its pin in the
/// checkout where known, the release it moves to, which on a timber channel
/// that answered is its head, the version rules it is ordered by, the
/// steps by hand to that release, what it does, and the type
/// of the commit its move makes.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Planned {
    pub identity: Identity,
    pub name: String,
    pub pin: Option<String>,
    pub version: String,
    pub rules: Rules,
    pub steps: Steps,
    pub verdict: Verdict,
    pub commit: CommitType,
}

/// Each dependency the parameters name, once, in the order of its first
/// release.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Plan {
    pub planned: Vec<Planned>,
}

/// Each dependency `params` name, in the order of its first release: its
/// identity, its declarations in the checkout `reading` gives where it has
/// any, its version rules, and the newest of its releases by them, the
/// later in the list of two they cannot order.
fn named<'a>(
    params: &'a Params,
    reading: &'a Reading,
) -> Vec<(&'a Identity, Option<&'a Dependency>, Rules, &'a Release)> {
    let mut identities: Vec<&Identity> = Vec::new();
    for release in &params.releases {
        if !identities.contains(&&release.identity) {
            identities.push(&release.identity);
        }
    }
    identities
        .into_iter()
        .map(|identity| {
            let dependency = reading
                .deps
                .dependencies
                .iter()
                .find(|d| &d.identity == identity);
            let rules = dependency.map_or_else(
                || Rules::of(identity, &TagScheme::default()),
                |dependency| reading.rules(dependency),
            );
            let release = params
                .releases
                .iter()
                .filter(|r| &r.identity == identity)
                .reduce(
                    |held, next| match rules.order(&next.version, &held.version) {
                        Order::Older => held,
                        Order::Newer | Order::Same | Order::Undecided => next,
                    },
                )
                .expect("each identity is listed from a release of it");
            (identity, dependency, rules, release)
        })
        .collect()
}

/// What to ask before the bump plans its moves: the head of the dependency
/// channel of each dependency `params` name whose pin the checkout gives. A
/// timber channel is asked whichever release they name, since its head may
/// be newer still; a branch only where the pin is not the commit named.
pub fn asks(params: &Params, reading: &Reading) -> Vec<Asked> {
    named(params, reading)
        .into_iter()
        .filter_map(|(identity, dependency, _, release)| {
            let Pin::Known(pin) = reading.pin(dependency?) else {
                return None;
            };
            let channel = reading.config.dependency_channel(identity)?;
            let asked = match channel {
                DependencyChannel::Timber { .. } => true,
                DependencyChannel::Git { .. } => release.version != pin,
            };
            asked.then(|| Asked {
                identity: identity.clone(),
                channel,
                commit: None,
            })
        })
        .collect()
}

/// The head of a dependency's channel, as its channel answered: a timber
/// channel's version, none where it is empty, or a branch's commit; or why
/// the channel was not reached. Beside a timber channel's, the notes of
/// each version that any channel of its component held.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Head {
    pub identity: Identity,
    pub channel: DependencyChannel,
    pub head: Result<Option<String>, String>,
    pub notes: ComponentNotes,
}

/// The plan of `params` over the checkout `reading` gives, with the heads
/// that the channels of [`asks`] answered, with no process and no file
/// read. A dependency on a timber channel moves to the channel's head where
/// that is newer than its pin, whichever release the parameters name, at
/// the tag its tag scheme spells for the head; one on a branch moves to the
/// commit named, where that is the branch's head; and any other moves to
/// the newest of its releases. Its moves are spelled from the checkout's
/// declarations, as its capture spelled them. A dependency's pin and rules
/// are the reading's: one on a branch is at the commit its locks record,
/// under no rules.
pub fn plan(params: &Params, reading: &Reading, heads: &[Head]) -> Plan {
    let planned = named(params, reading)
        .into_iter()
        .map(|(identity, dependency, rules, release)| {
            let head = heads.iter().find(|h| &h.identity == identity);
            planned(identity, dependency, release, rules, reading, head)
        })
        .collect();
    Plan { planned }
}

/// Where the bump takes one dependency: the release it moves to or is met
/// at, the steps by hand to it, and what the bump does.
struct Settled {
    version: String,
    steps: Steps,
    verdict: Verdict,
}

fn planned(
    identity: &Identity,
    dependency: Option<&Dependency>,
    release: &Release,
    rules: Rules,
    reading: &Reading,
    head: Option<&Head>,
) -> Planned {
    let name = dependency
        .and_then(|d| d.labels().into_iter().next())
        .unwrap_or_else(|| identity.name().to_string());
    let pin = dependency.map(|dependency| reading.pin(dependency));
    let as_named = |verdict: Verdict| Settled {
        version: release.version.clone(),
        steps: release.steps.clone(),
        verdict,
    };
    let settled = match (dependency, &pin) {
        (None, _) | (_, None) => as_named(Verdict::Cannot(
            "declared nowhere in the checkout".to_string(),
        )),
        (_, Some(Pin::Unknown(why))) => {
            as_named(Verdict::Cannot(format!("its pin is unknown: {why}")))
        }
        (Some(dependency), Some(Pin::Known(pin))) => {
            match reading.config.dependency_channel(identity) {
                None => as_named(to_release(dependency, pin, &release.version, rules)),
                Some(channel @ DependencyChannel::Git { .. }) => {
                    as_named(to_commit(dependency, pin, &release.version, &channel, head))
                }
                Some(channel @ DependencyChannel::Timber { .. }) => {
                    to_head(dependency, pin, &release.version, rules, &channel, head)
                }
            }
        }
    };
    Planned {
        identity: identity.clone(),
        name,
        pin: pin.and_then(|p| p.version().map(str::to_string)),
        version: settled.version,
        rules,
        steps: settled.steps,
        verdict: settled.verdict,
        commit: reading.config.commit_type(identity),
    }
}

/// What the bump does for `dependency`, on no channel and pinned at `pin`,
/// to reach `version` by `rules`. It asks no lookup of it, so a flake or
/// devenv input pinned at a tag, which nothing then attests, spells no move
/// here.
fn to_release(dependency: &Dependency, pin: &str, version: &str, rules: Rules) -> Verdict {
    match rules.order(version, pin) {
        Order::Older | Order::Same => Verdict::Met,
        Order::Undecided => Verdict::Cannot(unordered(pin)),
        Order::Newer => spelled(dependency, version, rules, &[]),
    }
}

/// What the bump does for `dependency`, on the branch `channel` and pinned
/// at `pin`, to reach the commit `version`: it meets one whose commit is
/// the release, and otherwise moves it to that commit, with no order asked,
/// where that is the branch's head.
fn to_commit(
    dependency: &Dependency,
    pin: &str,
    version: &str,
    channel: &DependencyChannel,
    head: Option<&Head>,
) -> Verdict {
    if version == pin {
        return Verdict::Met;
    }
    match answered(channel, head) {
        Err(why) => Verdict::Cannot(why),
        Ok(at) if version == at || (version.len() >= 7 && at.starts_with(version)) => {
            spelled(dependency, version, Rules::None, &[])
        }
        Ok(at) => Verdict::Cannot(format!(
            "its dependency channel, {channel}, has its head at {at}, not {version}"
        )),
    }
}

/// Where the bump takes `dependency`, on the timber channel `channel` and
/// pinned at `pin`: to the channel's head where that is newer than the pin,
/// and nowhere where it is the pin or older, so no pin goes back. Where the
/// channel gives no head, a pin at `named`, the release the parameters
/// name, or newer is met.
fn to_head(
    dependency: &Dependency,
    pin: &str,
    named: &str,
    rules: Rules,
    channel: &DependencyChannel,
    head: Option<&Head>,
) -> Settled {
    let stays = |version: &str, verdict: Verdict| Settled {
        version: version.to_string(),
        steps: Steps::None,
        verdict,
    };
    let at = match answered(channel, head) {
        Ok(at) => at,
        Err(why) => {
            let verdict = match rules.order(named, pin) {
                Order::Older | Order::Same => Verdict::Met,
                Order::Newer | Order::Undecided => Verdict::Cannot(why),
            };
            return stays(named, verdict);
        }
    };
    // The head comes from outside, and a move is text that a shell reads.
    if let Some(why) = unfit(at) {
        let why = format!("its dependency channel, {channel}, has its head at {at:?}, which {why}");
        return stays(named, Verdict::Cannot(why));
    }
    match rules.order(at, pin) {
        Order::Older | Order::Same => stays(at, Verdict::Met),
        Order::Undecided => stays(at, Verdict::Cannot(unordered(pin))),
        // The channel attests its head at the tag the dependency's tag
        // scheme spells for it.
        Order::Newer => Settled {
            version: at.to_string(),
            steps: head.map_or(Steps::Unread, |head| {
                steps_between(rules, pin, at, &head.notes)
            }),
            verdict: spelled(dependency, at, rules, &[dependency.tag_scheme().tag_of(at)]),
        },
    }
}

/// The head that `channel` answered, or why there is none, in words that
/// name the channel.
fn answered<'a>(channel: &DependencyChannel, head: Option<&'a Head>) -> Result<&'a str, String> {
    match head.map(|head| &head.head) {
        None => Err(format!("its dependency channel, {channel}, was not asked")),
        Some(Err(why)) => Err(format!(
            "its dependency channel, {channel}, was not reached: {why}"
        )),
        Some(Ok(None)) => Err(format!(
            "its dependency channel, {channel}, holds no version"
        )),
        Some(Ok(Some(at))) => Ok(at),
    }
}

fn unordered(pin: &str) -> String {
    format!("not ordered against its pin {pin}")
}

/// The steps by hand from `pin` to `head`: those that the notes of each
/// version newer than the pin and no newer than the head name, oldest
/// version first and each step once. They are unread where any of those
/// notes are, where a channel of the component was refused, since the
/// versions it held are then unknown, or where the head has no notes given.
/// A version with no order against the pin or the head may lie between, so
/// its notes are read too, last.
fn steps_between(rules: Rules, pin: &str, head: &str, notes: &ComponentNotes) -> Steps {
    let has_head = notes
        .versions
        .iter()
        .any(|(version, _)| rules.order(version, head) == Order::Same);
    if !notes.refused.is_empty() || !has_head {
        return Steps::Unread;
    }
    let mut ordered = Vec::new();
    let mut unordered = Vec::new();
    for (version, notes) in &notes.versions {
        match (rules.order(version, pin), rules.order(version, head)) {
            (Order::Older | Order::Same, _) | (_, Order::Newer) => {}
            (Order::Newer, Order::Older | Order::Same) => ordered.push((version, notes)),
            (Order::Undecided, _) | (_, Order::Undecided) => unordered.push((version, notes)),
        }
    }
    ordered.sort_by(|(a, _), (b, _)| match rules.order(a, b) {
        Order::Older => Ordering::Less,
        Order::Newer => Ordering::Greater,
        Order::Same | Order::Undecided => Ordering::Equal,
    });
    let mut steps: Vec<String> = Vec::new();
    for (_, notes) in ordered.into_iter().chain(unordered) {
        match notes {
            NotesAnswer::Unread(_) => return Steps::Unread,
            NotesAnswer::WroteNothing => {}
            NotesAnswer::Text(text) => {
                for step in steps_named(text) {
                    if !steps.contains(&step) {
                        steps.push(step);
                    }
                }
            }
        }
    }
    if steps.is_empty() {
        Steps::None
    } else {
        Steps::Named(steps)
    }
}

/// Each move of `dependency`'s declarations to `version`, at one of the
/// attested `tags` where a declaration is pinned at a tag, or that one of
/// them spells none.
fn spelled(dependency: &Dependency, version: &str, rules: Rules, tags: &[String]) -> Verdict {
    let mut moves: Vec<String> = Vec::new();
    for declaration in &dependency.declarations {
        let inside = declaration
            .range
            .as_ref()
            .and_then(|range| rules.inside(&declaration.description, range, version));
        match describe_move(&dependency.identity, declaration, version, tags, inside) {
            None => {
                return Verdict::Cannot(format!(
                    "its declaration {} spells no move",
                    declaration.location
                ))
            }
            Some(spelled) if !moves.contains(&spelled) => moves.push(spelled),
            Some(_) => {}
        }
    }
    Verdict::Move(moves)
}

/// How the bump ended for one dependency.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum End {
    /// Moved from its pin to its release by these moves, and committed.
    Moved(Vec<String>),
    /// The checkout pins its release or newer.
    Met,
    /// Not moved, and why.
    NotMoved(String),
}

/// One planned dependency and how the bump ended for it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Outcome {
    pub planned: Planned,
    pub end: End,
}

/// The end of a bump: refused with its words, running nothing, or each
/// planned dependency's outcome, in the plan's order.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Ended {
    Refused(String),
    Ran(Vec<Outcome>),
}

impl Ended {
    fn outcomes(&self) -> &[Outcome] {
        match self {
            Ended::Refused(_) => &[],
            Ended::Ran(outcomes) => outcomes,
        }
    }

    fn moved(&self) -> impl Iterator<Item = &Outcome> {
        self.outcomes()
            .iter()
            .filter(|o| matches!(o.end, End::Moved(_)))
    }

    /// The bump's report: a line for each dependency, then each step by
    /// hand of each moved one and each whose notes are unread, then the
    /// count.
    pub fn lines(&self) -> Vec<String> {
        let mut lines = Vec::new();
        if let Ended::Refused(words) = self {
            lines.push(format!("refused {words}"));
        }
        for Outcome { planned, end } in self.outcomes() {
            let Planned {
                identity,
                pin,
                version,
                ..
            } = planned;
            let pin = pin.as_deref().unwrap_or("unknown");
            lines.push(match end {
                End::Moved(moves) => {
                    format!(
                        "moved {identity} from {pin} to {version}: {}",
                        moves.join("; ")
                    )
                }
                End::Met => format!("met {identity}: the checkout pins {pin}"),
                End::NotMoved(why) => format!("not moved {identity} {version}: {why}"),
            });
        }
        for Outcome { planned, .. } in self.moved() {
            if let Steps::Named(steps) = &planned.steps {
                for step in steps {
                    lines.push(format!(
                        "step by hand for {} {}: {step}",
                        planned.identity, planned.version
                    ));
                }
            }
        }
        for Outcome { planned, .. } in self.moved() {
            if planned.steps == Steps::Unread {
                lines.push(format!(
                    "notes unread for {} {}: a release since the pin may name a step by hand",
                    planned.identity, planned.version
                ));
            }
        }
        let count = |f: fn(&End) -> bool| self.outcomes().iter().filter(|o| f(&o.end)).count();
        lines.push(format!(
            "headwater bump: {} moved, {} met, {} not moved, {} with a step by hand",
            count(|e| matches!(e, End::Moved(_))),
            count(|e| matches!(e, End::Met)),
            count(|e| matches!(e, End::NotMoved(_))),
            self.moved()
                .filter(|o| o.planned.steps != Steps::None)
                .count(),
        ));
        lines
    }

    /// The bump's exit: 2 refused; else 1 where a dependency was not
    /// moved; else 3 where a moved one's steps are not none; else 4 where
    /// none moved, every one met; else 0.
    pub fn exit(&self) -> u8 {
        if matches!(self, Ended::Refused(_)) {
            return 2;
        }
        let outcomes = self.outcomes();
        if outcomes.iter().any(|o| matches!(o.end, End::NotMoved(_))) {
            1
        } else if self.moved().any(|o| o.planned.steps != Steps::None) {
            3
        } else if self.moved().next().is_none() {
            4
        } else {
            0
        }
    }
}

/// Runs `plan` in the checkout at `checkout`, each move's output passed to
/// `out`. A checkout whose tracked files hold changes is refused, so each
/// commit holds its own dependency's move alone. Each dependency that
/// reaches its release is one commit of the tracked files its moves
/// changed; one that does not has those files restored to the last
/// commit.
pub fn run(plan: &Plan, checkout: &Path, out: &mut dyn Write) -> Ended {
    match changed(checkout) {
        Err(why) => return Ended::Refused(format!("the checkout: {why}")),
        Ok(paths) if !paths.is_empty() => {
            return Ended::Refused(format!(
                "the checkout: its tracked files hold changes its commit does not: {}",
                paths.join(", ")
            ))
        }
        Ok(_) => {}
    }
    // Where a restore fails, the tracked files hold a change no later
    // commit may take in, so no later dependency is moved.
    let mut unrestored: Option<String> = None;
    let outcomes = plan
        .planned
        .iter()
        .map(|planned| {
            let end = match (&planned.verdict, &unrestored) {
                (Verdict::Met, _) => End::Met,
                (Verdict::Cannot(why), _) => End::NotMoved(why.clone()),
                (Verdict::Move(_), Some(why)) => End::NotMoved(format!(
                    "the tracked files were not restored after an earlier move: {why}"
                )),
                (Verdict::Move(moves), None) => match carry(planned, moves, checkout, out) {
                    Ok(()) => End::Moved(moves.clone()),
                    Err(why) => match git(checkout, &["checkout", "HEAD", "--", "."]) {
                        Ok(_) => End::NotMoved(why),
                        Err(failed) => {
                            unrestored = Some(failed.clone());
                            End::NotMoved(format!("{why}; restoring its tracked files: {failed}"))
                        }
                    },
                },
            };
            Outcome {
                planned: planned.clone(),
                end,
            }
        })
        .collect();
    Ended::Ran(outcomes)
}

/// Runs each move, holds the dependency's pin, read through the reading of
/// the checkout after the moves, to be its release or newer, and commits
/// the tracked files the moves changed; or says why not. A dependency on a
/// branch stands only where its locks record the release itself.
fn carry(
    planned: &Planned,
    moves: &[String],
    checkout: &Path,
    out: &mut dyn Write,
) -> Result<(), String> {
    for spelled in moves {
        let _ = writeln!(out, "$ {spelled}");
        let ran = Command::new("/bin/sh")
            .arg("-c")
            .arg(spelled)
            .current_dir(checkout)
            .stdin(Stdio::null())
            .output()
            .map_err(|e| format!("{spelled} did not start: {e}"))?;
        let _ = out.write_all(&ran.stdout);
        let _ = out.write_all(&ran.stderr);
        if !ran.status.success() {
            return Err(match ran.status.code() {
                Some(code) => format!("{spelled} exited {code}"),
                None => format!("{spelled} was ended by a signal"),
            });
        }
    }
    if changed(checkout)?.is_empty() {
        return Err("its moves changed no tracked file".to_string());
    }
    let reading = read_repository(checkout);
    let dependency = reading
        .deps
        .dependencies
        .iter()
        .find(|d| d.identity == planned.identity)
        .ok_or("its moves left it declared nowhere in the checkout")?;
    match reading.pin(dependency) {
        Pin::Unknown(why) => return Err(format!("its pin is unknown after its moves: {why}")),
        Pin::Known(now) => match reading.rules(dependency).order(&now, &planned.version) {
            Order::Newer | Order::Same => {}
            Order::Older | Order::Undecided if reading.on_branch(dependency) => {
                return Err(format!("its locks record {now}, not {}", planned.version))
            }
            Order::Older | Order::Undecided => {
                return Err(format!("its pin {now} is short of {}", planned.version))
            }
        },
    }
    git(checkout, &["add", "--update"])?;
    let subject = format!(
        "{}(deps): bump {} from {} to {}",
        planned.commit,
        planned.name,
        planned.pin.as_deref().unwrap_or("unknown"),
        planned.version
    );
    git(
        checkout,
        &["commit", "--quiet", "-m", &subject, "-m", &moves.join("\n")],
    )
    .map_err(|why| format!("its commit failed: {why}"))?;
    Ok(())
}

/// The tracked files of the checkout that hold changes its commit does
/// not, as git names them.
fn changed(checkout: &Path) -> Result<Vec<String>, String> {
    let status = git(checkout, &["status", "--porcelain", "--untracked-files=no"])?;
    Ok(status
        .lines()
        .filter(|line| line.len() > 3)
        .map(|line| line[3..].to_string())
        .collect())
}

fn git(checkout: &Path, args: &[&str]) -> Result<String, String> {
    let ran = Command::new("git")
        .arg("-C")
        .arg(checkout)
        .args(args)
        .stdin(Stdio::null())
        .output()
        .map_err(|e| format!("git {} did not start: {e}", args.join(" ")))?;
    if ran.status.success() {
        Ok(String::from_utf8_lossy(&ran.stdout).into_owned())
    } else {
        Err(format!(
            "git {} failed: {}",
            args[0],
            String::from_utf8_lossy(&ran.stderr).trim()
        ))
    }
}
