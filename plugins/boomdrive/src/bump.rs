//! The bump, `headwater bump <params>`: the one script of the kind
//! `headwater/bump`. It reads the releases a launch's parameters name,
//! spells each dependency's move from the place's checkout, runs it there,
//! commits each dependency that reached its release, and says by its exit
//! whether the place may land with no agent
//! (`an-update-lands-with-no-agent-only-where-no-release-asks-a-step-by-hand`).
//!
//! A dependency moves to the newest version that its launch names, and never
//! past it: a newer one was judged by no rule, and has a launch of its own
//! (`a-bump-holds-one-version-and-its-script-makes-it-again-on-a-conflict`).
//! Its dependency channel, which the bump asks before it plans a move, can
//! only take a version away
//! (`dependency-channels-are-named-in-headwater-and-checked-in-the-merge-gate`).
//! On a timber channel, the bump leaves out each version named that the
//! channel does not hold, moved back from or never held, and takes the
//! steps by hand from timber's notes of each version since the pin. No pin
//! goes back
//! (`no-pin-goes-back-with-a-channel-and-a-fix-goes-out-as-a-new-version`).
//! On a branch, a release that is not the head is named not moved.
//!
//! A dependency has nothing left to do where the checkout pins its version
//! or a newer one, where its channel moved back from the version, where its
//! branch is at another commit, or where a file that its move would name is
//! not there yet ([`Planned::nothing_left`]). Such a one
//! holds back no other, and a bump of such ones alone exits 4. A version
//! named that the pin has not reached and its timber channel never held is
//! work for someone: where nothing moves, its dependency is named not moved.
//!
//! A timber channel moves to a version a few minutes before the version's
//! files are there. In the first hour the plan names each file that a move
//! would name ([`Plan::files`]), its caller asks for them, and a move with
//! one that is not there does not run ([`Plan::with_files`]). A file that
//! could not be asked for holds back nothing, since the lock is the better
//! judge of it.
//!
//! Where the merge queue found the place in conflict with a revision of its
//! base, the bump first merges that revision, with the base's copy of each
//! file that its own moves changed, and then moves each dependency again
//! ([`take_in`]). A conflict in anything else is left as it was, for an
//! agent, at exit 5. It never rebases.
//!
//! The binding names the channel that a dependency follows. Where it cannot
//! be read, the bump is refused whole ([`read`]), since it would move a pin
//! past its channel. Where another declaration is unread that may be one of a
//! dependency's, that dependency alone is not moved, since one of its pins
//! would be left behind; the bump names each other unread declaration that
//! its dependencies' types allow ([`unread_beside`]).
//!
//! It runs no text the parameters carry: their `move` is read as nothing,
//! and a version holds only characters a shell reads as text, so each
//! move it runs is headwater's own words
//! (`headwaters-plugin-carries-the-whole-update-path-as-one-package`).

use std::cmp::Ordering;
use std::collections::{BTreeMap, BTreeSet};
use std::fmt;
use std::io::{ErrorKind, Write};
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

use headwater_core::check::Asked;
use headwater_core::config::{self, CommitType, Config, DependencyChannel};
use headwater_core::host_steps::steps_named;
use headwater_core::release_files::{self, FileAnswer, FileAnswers};
use headwater_core::seams::{ComponentNotes, NotesAnswer};
use headwater_core::{
    actions, cargo, container, describe_moves, devenv, flake, golang, npm, python, read_repository,
    Dependency, Identity, Order, Pin, Reading, Rules, TagScheme, Unread,
};
use serde_json::Value;

/// The reading of the checkout at `checkout` that a bump goes by, or why it
/// has none: the binding is refused, or something stands at its path that
/// gives no text, so no channel is known. The words name the file, and the
/// table and the key of one refused for its text.
pub fn read(checkout: &Path) -> Result<Reading, String> {
    let unreadable = |why: String| Err(format!("{}: cannot be read: {why}", config::PATH));
    match std::fs::read_to_string(checkout.join(config::PATH)) {
        Ok(text) => {
            Config::parse(&text).map_err(|refused| refused.to_string())?;
        }
        Err(error) if error.kind() == ErrorKind::NotFound => {
            if let Some(link) = link_to_nothing(checkout, config::PATH) {
                return unreadable(format!("{link} is a link to nothing"));
            }
        }
        Err(error) => return unreadable(error.to_string()),
    }
    Ok(read_repository(checkout))
}

/// The first part of `path` in `checkout`, a folder or the file, that is a
/// link to nothing; none where nothing stands at `path`.
fn link_to_nothing<'a>(checkout: &Path, path: &'a str) -> Option<&'a str> {
    path.match_indices('/')
        .map(|(at, _)| &path[..at])
        .chain([path])
        .find(|part| {
            let part = checkout.join(part);
            part.is_symlink()
                && std::fs::metadata(part).is_err_and(|error| error.kind() == ErrorKind::NotFound)
        })
}

/// `unread`'s place, as the bump's words name it.
fn place(unread: &Unread) -> String {
    format!("{} ({})", unread.location, unread.description)
}

/// A line for each declaration that `reading` gives as unread, that
/// [`may_declare`] finds for no dependency `params` name, and that can declare
/// the type of one: it may hold one of them under another name.
pub fn unread_beside(params: &Params, reading: &Reading) -> Vec<String> {
    let named = named(params, reading);
    let mut lines = Vec::new();
    for one in &reading.deps.unread {
        let of_a_type = named
            .iter()
            .any(|n| declares_type(&one.description, n.identity.kind()));
        if of_a_type && !named.iter().any(|n| n.unread.contains(&one)) {
            let line = format!("unread {}: {}", place(one), one.reason);
            if !lines.contains(&line) {
                lines.push(line);
            }
        }
    }
    lines
}

/// Each declaration of `after`, the reading after a move, that is unread and
/// was read in `before`. An entry or a file is known by its name. A move can
/// shift a line, and a lock can name a node anew, so of those a file may hold
/// no more of one reason than before.
fn newly_unread<'a>(before: &[Unread], after: &'a [Unread]) -> Vec<&'a Unread> {
    let mut known: Vec<_> = before.iter().map(known_by).collect();
    let mut new: Vec<&Unread> = after.iter().collect();
    new.retain(|one| {
        let at = known.iter().position(|held| *held == known_by(one));
        at.map(|at| known.swap_remove(at)).is_none()
    });
    new
}

/// What [`newly_unread`] knows `unread` by: its description and its location,
/// or, for a line or a lock's node, its file and its reason.
fn known_by(unread: &Unread) -> (&str, &str, Option<&str>) {
    let location = unread.location.as_str();
    if on_a_line(location) || is_a_node(location) {
        (&unread.description, file_of(location), Some(&unread.reason))
    } else {
        (&unread.description, location, None)
    }
}

/// Whether `unread` may be a declaration of `identity`, whose readable ones
/// are `dependency`'s: a whole file of a description that declares its type;
/// a declaration whose address names its repository; or one whose address
/// names no repository, or that gives none, at an entry of its name.
fn may_declare(unread: &Unread, identity: &Identity, dependency: Option<&Dependency>) -> bool {
    let Some(entry) = entry_of(&unread.location) else {
        return declares_type(&unread.description, identity.kind());
    };
    let repositories = unread.input.as_ref().and_then(|input| input.repositories());
    if let Some(named) = repositories.filter(|named| !named.is_empty()) {
        return named
            .iter()
            .any(|(owner, repo)| &Identity::github(owner, repo) == identity);
    }
    if !declares_type(&unread.description, identity.kind()) {
        return false;
    }
    // A Package URL spells npm's scope `%40acme`.
    let scope = identity
        .namespace()
        .and_then(|namespace| namespace.strip_prefix("%40"));
    let name = match scope {
        Some(scope) => format!("@{scope}/{}", identity.name()),
        None => identity.name().to_string(),
    };
    let labels = dependency.map(Dependency::labels).unwrap_or_default();
    std::iter::once(name).chain(labels).any(|name| {
        // An entry's name ends its location, and follows a table or, for an
        // npm package of another scope, that scope.
        let spelling = if identity.kind() == "pypi" {
            python::normalise
        } else {
            spelling
        };
        let (entry, name) = (spelling(entry), spelling(&name));
        entry.strip_suffix(&name).is_some_and(|before| {
            before.ends_with('/')
                && !before[..before.len() - 1]
                    .rsplit('/')
                    .next()
                    .is_some_and(|segment| segment.starts_with('@'))
        })
    })
}

/// What `location` names inside its file, an entry, as `/tools/node`, or a
/// line; none where it is the file.
fn entry_of(location: &str) -> Option<&str> {
    if let Some((_, entry)) = location.split_once('#') {
        return Some(entry);
    }
    line_of(location).map(|(_, line)| line)
}

/// The file and the line of `location`, where it names a line.
fn line_of(location: &str) -> Option<(&str, &str)> {
    if location.contains('#') {
        return None;
    }
    location
        .rsplit_once(':')
        .filter(|(_, line)| !line.is_empty() && line.bytes().all(|b| b.is_ascii_digit()))
}

fn on_a_line(location: &str) -> bool {
    line_of(location).is_some()
}

/// Whether `location` is a node of a lock file.
fn is_a_node(location: &str) -> bool {
    location
        .split_once('#')
        .is_some_and(|(_, entry)| entry.starts_with("/nodes/"))
}

/// The file that `location` is in.
fn file_of(location: &str) -> &str {
    match (location.split_once('#'), line_of(location)) {
        (Some((file, _)), _) | (None, Some((file, _))) => file,
        (None, None) => location,
    }
}

/// `name` as the ecosystems but Python's compare it, in one case and with one
/// separator.
fn spelling(name: &str) -> String {
    name.to_lowercase().replace(['_', '.'], "-")
}

/// Whether the dependency description `description` can declare a dependency
/// of the Package URL type `kind`: a `mise.toml` and the watch list declare
/// any, and a workflow an action or an image.
fn declares_type(description: &str, kind: &str) -> bool {
    match description {
        flake::PROFILE | devenv::PROFILE => kind == "github",
        npm::PROFILE => matches!(kind, "npm" | "github"),
        python::PROFILE => matches!(kind, "pypi" | "github"),
        cargo::PROFILE => matches!(kind, "cargo" | "github"),
        golang::PROFILE => kind == "golang",
        actions::PROFILE => matches!(kind, "github" | "docker"),
        container::PROFILE => kind == "docker",
        _ => true,
    }
}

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

/// The releases of a launch's parameters, in their order, and the one folder
/// of the checkout that they are for; none where they are for the checkout.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Params {
    pub releases: Vec<Release>,
    pub folder: Option<String>,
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
    /// object per release, each naming its `identity` and `version`, its
    /// `host-steps` where the capture gives them, and the `folder` that the
    /// bump is for, where it is for one. Every other fact is read as nothing.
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
        let mut releases = Vec::with_capacity(list.len());
        let mut folder = None;
        for (n, given) in list.iter().enumerate() {
            releases.push(release(n, given)?);
            let named = folder_named(n, given)?;
            if n == 0 {
                folder = named;
            } else if named != folder {
                let quoted = |folder: Option<String>, none: &str| {
                    folder.map_or(none.to_string(), |folder| format!("{folder:?}"))
                };
                return Err(refuse(
                    format!("params[{n}].folder"),
                    format!(
                        "{}, and params[0] names {}: a bump is for one folder",
                        quoted(named, "absent"),
                        quoted(folder, "none")
                    ),
                ));
            }
        }
        Ok(Params { releases, folder })
    }
}

/// The folder that the release `given` names, a path that stays inside the
/// checkout by its text alone; none where it names none.
fn folder_named(n: usize, given: &Value) -> Result<Option<String>, Refusal> {
    let at = format!("params[{n}].folder");
    match given.get("folder") {
        None => Ok(None),
        Some(Value::String(folder)) => {
            let leaves = folder
                .split('/')
                .any(|part| matches!(part, "" | "." | ".."));
            if leaves || folder.contains(char::is_control) {
                return Err(refuse(
                    at,
                    format!("{folder:?} is no path of a folder inside the checkout, such as playgrounds/next"),
                ));
            }
            Ok(Some(folder.clone()))
        }
        Some(_) => Err(refuse(at, "not text")),
    }
}

/// The checkout that the bump of `params` moves: the one at `checkout`, or
/// the folder of it that they name. A folder that git tracks no file under is
/// refused, and git lists none under a file, a submodule or a link, so the
/// bump never follows a link out of the checkout.
pub fn folder(checkout: &Path, params: &Params) -> Result<PathBuf, Refusal> {
    let Some(folder) = &params.folder else {
        return Ok(checkout.to_path_buf());
    };
    let field = "params[0].folder";
    let literal = format!(":(literal){folder}");
    let tracked =
        git(checkout, &["ls-files", "-z", "--", &literal]).map_err(|why| refuse(field, why))?;
    let under = format!("{folder}/");
    if paths(&tracked).iter().any(|path| path.starts_with(&under)) {
        Ok(checkout.join(folder))
    } else {
        Err(refuse(
            field,
            format!("{folder:?} is no folder of the checkout that holds a file git tracks"),
        ))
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
    /// Nothing: its timber channel `channel` moved to `version`, the newest
    /// that the launch names, and then back to the older `to`, and has not
    /// taken `version` again; its head is `head`.
    MovedBack {
        channel: DependencyChannel,
        version: String,
        to: String,
        head: String,
    },
    /// Nothing: the head of its branch `channel` is the commit `head`, which
    /// the launch does not name.
    MovedOn {
        channel: DependencyChannel,
        head: String,
    },
    /// Nothing: each of these files, which its move would name, is not there
    /// yet.
    NotYet { files: Vec<String> },
    /// Nothing, and why the bump cannot move it.
    Cannot(String),
}

/// One dependency the bump takes: its identity and name, its pin in the
/// checkout where known, the release it moves to, one that the parameters
/// name, the version rules it is ordered by, the steps by hand to that
/// release, what it does, the files to ask for before it does, and the type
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
    /// The address of each file that its move would name, where its timber
    /// channel moved to the version less than an hour ago.
    pub files: Vec<String>,
    pub commit: CommitType,
}

impl Planned {
    /// Why nothing is left to do for this dependency, in words for a
    /// person; none where something is.
    pub fn nothing_left(&self) -> Option<String> {
        match &self.verdict {
            Verdict::Met => Some(pinned(self)),
            Verdict::MovedBack {
                channel,
                version,
                to,
                head,
            } => {
                let since = if head == to {
                    String::new()
                } else {
                    format!(", and its head is {head}")
                };
                Some(format!(
                    "its dependency channel, {channel}, moved back from {version} to {to}{since}"
                ))
            }
            Verdict::MovedOn { channel, head } => Some(format!(
                "its dependency channel, {channel}, has its head at {head} now"
            )),
            Verdict::NotYet { files } => {
                let are = if files.len() == 1 { "is" } else { "are" };
                Some(format!("{} {are} not there yet", files.join(" and ")))
            }
            Verdict::Move(_) | Verdict::Cannot(_) => None,
        }
    }
}

/// The version that the checkout pins `planned` at, in words.
fn pinned(planned: &Planned) -> String {
    format!(
        "the checkout pins {}",
        planned.pin.as_deref().unwrap_or("unknown")
    )
}

/// Each dependency the parameters name, once, in the order of its first
/// release.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Plan {
    pub planned: Vec<Planned>,
}

impl Plan {
    /// Whether nothing is left to do for any dependency.
    pub fn nothing_left(&self) -> bool {
        self.planned.iter().all(|p| p.nothing_left().is_some())
    }

    /// Each file to ask for before the plan is run, once, in order.
    pub fn files(&self) -> Vec<String> {
        let mut files: Vec<String> = Vec::new();
        for file in self.planned.iter().flat_map(|p| &p.files) {
            if !files.contains(file) {
                files.push(file.clone());
            }
        }
        files
    }

    /// The plan where `answers` are what was said of its files: a dependency
    /// of which one is not there does not move.
    pub fn with_files(mut self, answers: &FileAnswers) -> Plan {
        for planned in &mut self.planned {
            let not_there =
                |file: &&String| matches!(answers.get(*file), Some(FileAnswer::NotThere(_)));
            let files: Vec<String> = planned.files.iter().filter(not_there).cloned().collect();
            if matches!(planned.verdict, Verdict::Move(_)) && !files.is_empty() {
                planned.verdict = Verdict::NotYet { files };
            }
        }
        self
    }
}

/// One dependency that the parameters name: its declarations in the checkout
/// where it has any, each unread one that may be its own, its version rules,
/// its releases in the parameters' order, and the newest of them by those
/// rules, the later in the list of two they cannot order.
struct Named<'a> {
    identity: &'a Identity,
    dependency: Option<&'a Dependency>,
    unread: Vec<&'a Unread>,
    rules: Rules,
    releases: Vec<&'a Release>,
    newest: &'a Release,
}

/// The newest of `releases` by `rules`, the later of two they cannot order;
/// none of none.
fn newest<'a>(rules: Rules, releases: impl Iterator<Item = &'a Release>) -> Option<&'a Release> {
    releases.reduce(
        |held, next| match rules.order(&next.version, &held.version) {
            Order::Older => held,
            Order::Newer | Order::Same | Order::Undecided => next,
        },
    )
}

/// Each dependency `params` name, in the order of its first release, over
/// the checkout `reading` gives.
fn named<'a>(params: &'a Params, reading: &'a Reading) -> Vec<Named<'a>> {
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
            let releases: Vec<&Release> = params
                .releases
                .iter()
                .filter(|r| &r.identity == identity)
                .collect();
            let newest = newest(rules, releases.iter().copied())
                .expect("each identity is listed from a release of it");
            let unread = reading.deps.unread.iter();
            Named {
                identity,
                dependency,
                unread: unread
                    .filter(|one| may_declare(one, identity, dependency))
                    .collect(),
                rules,
                releases,
                newest,
            }
        })
        .collect()
}

/// What to ask before the bump plans its moves: the dependency channel of
/// each dependency `params` name whose pin the checkout gives. A timber
/// channel is asked only where the pin is older than the newest version
/// named, or has no order against it, since nothing else can move; a branch
/// only where the pin is not the commit named. None is asked for a dependency
/// that an unread declaration keeps where it is.
pub fn asks(params: &Params, reading: &Reading) -> Vec<Asked> {
    named(params, reading)
        .into_iter()
        .filter(|named| named.unread.is_empty())
        .filter_map(|named| {
            let Pin::Known(pin) = reading.pin(named.dependency?) else {
                return None;
            };
            let channel = reading.config.dependency_channel(named.identity)?;
            let asked = match channel {
                DependencyChannel::Timber { .. } => !reached(named.rules, &pin, named.newest),
                DependencyChannel::Git { .. } => named.newest.version != pin,
            };
            asked.then(|| Asked {
                identity: named.identity.clone(),
                channel,
                commit: None,
            })
        })
        .collect()
}

/// Whether `pin` is `release` or newer.
fn reached(rules: Rules, pin: &str, release: &Release) -> bool {
    matches!(
        rules.order(&release.version, pin),
        Order::Older | Order::Same
    )
}

/// The head of a dependency's channel, as its channel answered: a timber
/// channel's version or a branch's commit; or why the channel was not
/// reached. Beside a timber channel's, the version that each of its moves
/// brought it to, oldest move first, when it last moved to each, in
/// RFC 3339, and the notes of each version of its component.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Head {
    pub identity: Identity,
    pub channel: DependencyChannel,
    pub head: Result<Option<String>, String>,
    pub moves: Vec<String>,
    pub moved_at: BTreeMap<String, String>,
    pub notes: ComponentNotes,
}

/// The plan of `params` over the checkout `reading` gives, with what the
/// channels of [`asks`] answered, with no process and no file read. A
/// dependency on a timber channel moves to the newest of its releases that
/// the channel holds, at the tag its tag scheme spells for it; one on a
/// branch moves to the commit named, where that is the branch's head; and
/// any other moves to the newest of its releases. One that an unread
/// declaration may declare does not move, whatever its other pins and its
/// channel say. Its moves are spelled from the checkout's declarations, as its
/// capture spelled them. A dependency's pin and rules are the reading's: one
/// on a branch is at the commit its locks record, under no rules. `now`, in
/// RFC 3339, decides whether the files of a move are to be asked for.
pub fn plan(params: &Params, reading: &Reading, heads: &[Head], now: &str) -> Plan {
    let planned = named(params, reading)
        .into_iter()
        .map(|named| {
            let head = heads.iter().find(|h| &h.identity == named.identity);
            planned(&named, reading, head, now)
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

fn planned(named: &Named, reading: &Reading, head: Option<&Head>, now: &str) -> Planned {
    let Named {
        identity,
        dependency,
        rules,
        newest,
        ref unread,
        ..
    } = *named;
    let name = dependency
        .and_then(|d| d.labels().into_iter().next())
        .unwrap_or_else(|| identity.name().to_string());
    let pin = dependency.map(|dependency| reading.pin(dependency));
    let as_named = |verdict: Verdict| Settled {
        version: newest.version.clone(),
        steps: newest.steps.clone(),
        verdict,
    };
    let settled = match (dependency, &pin) {
        _ if !unread.is_empty() => {
            let each: Vec<String> = unread
                .iter()
                .map(|one| {
                    format!(
                        "{} may declare it and is unread: {}",
                        place(one),
                        one.reason
                    )
                })
                .collect();
            as_named(Verdict::Cannot(each.join("; ")))
        }
        (None, _) | (_, None) => as_named(Verdict::Cannot(
            "declared nowhere in the checkout".to_string(),
        )),
        (_, Some(Pin::Unknown(why))) => {
            as_named(Verdict::Cannot(format!("its pin is unknown: {why}")))
        }
        (Some(dependency), Some(Pin::Known(pin))) => {
            match reading.config.dependency_channel(identity) {
                None => as_named(to_release(dependency, pin, &newest.version, rules)),
                Some(channel @ DependencyChannel::Git { .. }) => {
                    as_named(to_commit(named, dependency, pin, &channel, head))
                }
                Some(channel @ DependencyChannel::Timber { .. }) => {
                    to_held(named, dependency, pin, &channel, head)
                }
            }
        }
    };
    let files = match (&settled.verdict, dependency, head) {
        (Verdict::Move(_), Some(dependency), Some(head)) => {
            files(dependency, &settled.version, rules, head, now)
        }
        _ => vec![],
    };
    Planned {
        identity: identity.clone(),
        name,
        pin: pin.and_then(|p| p.version().map(str::to_string)),
        version: settled.version,
        rules,
        steps: settled.steps,
        verdict: settled.verdict,
        files,
        commit: reading.config.commit_type(identity),
    }
}

/// The files to ask for before `dependency` moves to `version`, which the
/// channel of `head` holds: none of a branch, whose head gives no moment.
fn files(
    dependency: &Dependency,
    version: &str,
    rules: Rules,
    head: &Head,
    now: &str,
) -> Vec<String> {
    // The channel may spell the version otherwise than the parameters.
    let moved_at = head
        .moved_at
        .iter()
        .filter(|(held, _)| rules.order(held, version) == Order::Same)
        .map(|(_, at)| at.as_str())
        .max();
    let tags = [dependency.tag_scheme().tag_of(version)];
    release_files::to_ask(&dependency.declarations, version, &tags, moved_at, now)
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
/// at `pin`, to reach the commit named: it meets one whose commit is the
/// release, and otherwise moves it to that commit, with no order asked,
/// where that is the branch's head. A head that the launch does not name has
/// a capture of its own, so nothing is left to do here; one that it names
/// before another commit has none, so someone looks.
fn to_commit(
    named: &Named,
    dependency: &Dependency,
    pin: &str,
    channel: &DependencyChannel,
    head: Option<&Head>,
) -> Verdict {
    let version = &named.newest.version;
    if version == pin {
        return Verdict::Met;
    }
    let at = match answered(channel, head) {
        Err(why) => return Verdict::Cannot(why),
        Ok((_, at)) => at,
    };
    let is_head = |commit: &str| commit == at || (commit.len() >= 7 && at.starts_with(commit));
    if is_head(version) {
        spelled(dependency, version, Rules::None, &[])
    } else if named.releases.iter().any(|r| is_head(&r.version)) {
        Verdict::Cannot(format!(
            "its dependency channel, {channel}, has its head at {at}, not {version}"
        ))
    } else {
        Verdict::MovedOn {
            channel: channel.clone(),
            head: at.to_string(),
        }
    }
}

/// Where the bump takes `dependency`, on the timber channel `channel` and
/// pinned at `pin`. The channel can only take a version away: the bump goes
/// to the newest version named that the channel holds, and nowhere where
/// the pin is there or past it, so no pin goes back. A pin at the newest
/// version named is met whatever the channel says, or where it was not
/// asked.
///
/// Where nothing moves, a version named that the pin has not reached and the
/// channel never held is named, and someone looks: no capture offers it, so
/// its launch or its channel's name is wrong. One that the rules cannot
/// order against the pin is one the pin has not reached. Only where there is
/// none is a pin at or past the held version met, or did a channel that
/// holds none of the versions named move back from them.
fn to_held(
    named: &Named,
    dependency: &Dependency,
    pin: &str,
    channel: &DependencyChannel,
    head: Option<&Head>,
) -> Settled {
    let rules = named.rules;
    let stays = |release: &Release, verdict: Verdict| Settled {
        version: release.version.clone(),
        steps: Steps::None,
        verdict,
    };
    if reached(rules, pin, named.newest) {
        return stays(named.newest, Verdict::Met);
    }
    let (asked, at) = match answered(channel, head) {
        Ok(answered) => answered,
        Err(why) => return stays(named.newest, Verdict::Cannot(why)),
    };
    let held = |version: &str| holding(rules, version, &asked.moves);
    let releases = || named.releases.iter().copied();
    let never = newest(
        rules,
        releases().filter(|r| !reached(rules, pin, r) && held(&r.version) == Holding::Never),
    );
    let never_held = |release: &Release| {
        let why = format!(
            "its dependency channel, {channel}, never held {}; its head is {at}",
            release.version
        );
        stays(named.newest, Verdict::Cannot(why))
    };
    let Some(target) = newest(
        rules,
        releases().filter(|r| held(&r.version) == Holding::Holds),
    ) else {
        let version = &named.newest.version;
        return match (never, held(version)) {
            (None, Holding::LeftFor(to)) => stays(
                named.newest,
                Verdict::MovedBack {
                    channel: channel.clone(),
                    version: version.clone(),
                    to: to.to_string(),
                    head: at.to_string(),
                },
            ),
            (never, _) => never_held(never.unwrap_or(named.newest)),
        };
    };
    // The version is spelled as the parameters spell it, whose form was
    // checked before anything runs, so no text of timber's reaches a shell.
    let version = &target.version;
    match (rules.order(version, pin), never) {
        (Order::Older | Order::Same | Order::Undecided, Some(never)) => never_held(never),
        (Order::Older | Order::Same, None) => stays(target, Verdict::Met),
        (Order::Undecided, None) => stays(target, Verdict::Cannot(unordered(pin))),
        // The channel attests a version it holds at the tag that the
        // dependency's tag scheme spells for it.
        (Order::Newer, _) => Settled {
            version: version.clone(),
            steps: steps_between(rules, pin, version, &asked.notes),
            verdict: spelled(
                dependency,
                version,
                rules,
                &[dependency.tag_scheme().tag_of(version)],
            ),
        },
    }
}

/// Whether a timber channel holds a version.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Holding<'a> {
    /// It moved to it, and to no older one since.
    Holds,
    /// It moved to it, and then to this older one, the first since, and has
    /// not taken it again.
    LeftFor(&'a str),
    /// No move brought it there.
    Never,
}

/// Whether the channel whose moves are `moves`, oldest first, holds
/// `version` by `rules`. A move since to a version that the rules cannot
/// order against it counts as one to an older version, since nothing says
/// that it is not.
fn holding<'a>(rules: Rules, version: &str, moves: &'a [String]) -> Holding<'a> {
    let is = |moved: &String, orders: &[Order]| orders.contains(&rules.order(moved, version));
    let Some(last) = moves.iter().rposition(|m| is(m, &[Order::Same])) else {
        return Holding::Never;
    };
    moves[last + 1..]
        .iter()
        .find(|m| is(m, &[Order::Older, Order::Undecided]))
        .map_or(Holding::Holds, |older| Holding::LeftFor(older))
}

/// What `channel` answered and the head it named, or why there is none, in
/// words that name the channel.
fn answered<'a>(
    channel: &DependencyChannel,
    head: Option<&'a Head>,
) -> Result<(&'a Head, &'a str), String> {
    let asked = head.ok_or_else(|| format!("its dependency channel, {channel}, was not asked"))?;
    match &asked.head {
        Err(why) => Err(format!(
            "its dependency channel, {channel}, was not reached: {why}"
        )),
        Ok(None) => Err(format!(
            "its dependency channel, {channel}, holds no version"
        )),
        Ok(Some(at)) => Ok((asked, at)),
    }
}

fn unordered(pin: &str) -> String {
    format!("not ordered against its pin {pin}")
}

/// The steps by hand from `pin` to `target`: those that the notes of each
/// version newer than the pin and no newer than the target name, whether or
/// not a channel held it, oldest version first and each step once. They are
/// unread where any of those notes are, where a channel of the component
/// was refused, since a version that it alone names is then unknown, or
/// where the target has no notes given. A version with no order against the
/// pin or the target may lie between, so its notes are read too, last.
fn steps_between(rules: Rules, pin: &str, target: &str, notes: &ComponentNotes) -> Steps {
    let has_target = notes
        .versions
        .iter()
        .any(|(version, _)| rules.order(version, target) == Order::Same);
    if !notes.refused.is_empty() || !has_target {
        return Steps::Unread;
    }
    let mut ordered = Vec::new();
    let mut unordered = Vec::new();
    for (version, notes) in &notes.versions {
        match (rules.order(version, pin), rules.order(version, target)) {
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
    let moves = describe_moves(
        &dependency.identity,
        &dependency.declarations,
        version,
        tags,
        |declaration| {
            let range = declaration.range.as_ref()?;
            rules.inside(&declaration.description, range, version)
        },
    );
    match moves.unspelled {
        Some(location) => Verdict::Cannot(format!("its declaration {location} spells no move")),
        None => Verdict::Move(moves.spelled),
    }
}

/// How the bump ended for one dependency.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum End {
    /// Moved from its pin to its release by these moves, and committed;
    /// and where the commit, or the checkout after it, is not what the
    /// moves made, what a git hook of the repository changed.
    Moved {
        moves: Vec<String>,
        hook: Option<String>,
    },
    /// The checkout pins its release or newer.
    Met,
    /// Left where it is, since its channel has left its release or a file of
    /// it is not there yet, in the words of [`Planned::nothing_left`]:
    /// nothing is left to do for it.
    Out(String),
    /// Not moved, and why.
    NotMoved(String),
}

/// One planned dependency and how the bump ended for it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Outcome {
    pub planned: Planned,
    pub end: End,
}

/// The end of a bump: refused with its words, running nothing; a conflict
/// left to an agent, with why, planning nothing; or each planned
/// dependency's outcome, in the plan's order.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Ended {
    Refused(String),
    Contested(String),
    Ran(Vec<Outcome>),
}

/// The exit of a bump that has nothing left to do for any dependency, which
/// the kind `headwater/bump` reads.
const NOTHING_LEFT: u8 = 4;

/// The exit of a bump that leaves a conflict to an agent, which the kind
/// `headwater/bump` reads.
const CONTESTED: u8 = 5;

impl Ended {
    fn outcomes(&self) -> &[Outcome] {
        match self {
            Ended::Refused(_) | Ended::Contested(_) => &[],
            Ended::Ran(outcomes) => outcomes,
        }
    }

    fn moved(&self) -> impl Iterator<Item = &Outcome> {
        self.outcomes()
            .iter()
            .filter(|o| matches!(o.end, End::Moved { .. }))
    }

    /// The bump's report: a line for each dependency, and one more for each
    /// moved one whose commit is not what its moves made, then each step by
    /// hand of each moved one and each whose notes are unread, then, at exit
    /// 4, that nothing is left to do, then the count.
    pub fn lines(&self) -> Vec<String> {
        let mut lines = Vec::new();
        match self {
            Ended::Refused(words) => lines.push(format!("refused {words}")),
            Ended::Contested(why) => lines.push(format!("left to an agent: {why}")),
            Ended::Ran(_) => {}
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
                End::Moved { moves, .. } => {
                    format!(
                        "moved {identity} from {pin} to {version}: {}",
                        moves.join("; ")
                    )
                }
                End::Met => format!("met {identity}: {}", pinned(planned)),
                End::Out(why) => {
                    let so = match planned.verdict {
                        Verdict::NotYet { .. } => "its pin stays, and a later bump moves it",
                        _ => "nothing is left to do for it",
                    };
                    format!("not moved {identity} {version}: {why}, so {so}")
                }
                End::NotMoved(why) => format!("not moved {identity} {version}: {why}"),
            });
            if let End::Moved {
                hook: Some(hook), ..
            } = end
            {
                lines.push(format!("not as moved {identity} {version}: {hook}"));
            }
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
        if self.exit() == NOTHING_LEFT {
            lines.push(
                "nothing left to do: each version named is in the checkout already, its channel has left it, or a file of it is not there yet"
                    .to_string(),
            );
        }
        let count = |f: fn(&End) -> bool| self.outcomes().iter().filter(|o| f(&o.end)).count();
        lines.push(format!(
            "headwater bump: {} moved, {} met, {} not moved, {} with a step by hand",
            count(|e| matches!(e, End::Moved { .. })),
            count(|e| matches!(e, End::Met)),
            count(|e| matches!(e, End::NotMoved(_) | End::Out(_))),
            self.moved()
                .filter(|o| o.planned.steps != Steps::None)
                .count(),
        ));
        lines
    }

    /// The bump's exit: 2 refused; 5 where it left a conflict to an agent;
    /// else 1 where a dependency that still has
    /// something to do was not moved; else 3 where a moved one's steps are
    /// not none; else 4 where none moved, nothing being left to do for any;
    /// else 0.
    pub fn exit(&self) -> u8 {
        match self {
            Ended::Refused(_) => return 2,
            Ended::Contested(_) => return CONTESTED,
            Ended::Ran(_) => {}
        }
        let outcomes = self.outcomes();
        if outcomes.iter().any(|o| matches!(o.end, End::NotMoved(_))) {
            1
        } else if self.moved().any(|o| o.planned.steps != Steps::None) {
            3
        } else if self.moved().next().is_none() {
            NOTHING_LEFT
        } else {
            0
        }
    }
}

/// The variable in which Flume gives a command of a place whose submission
/// is in conflict the base's revision that the merge queue tested against.
pub const CONFLICT_REVISION: &str = "FLUME_CONFLICT_REVISION";

/// Why the bump took no revision in, and so plans nothing.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Stopped {
    /// The revision or the checkout is refused, with these words.
    Refused(String),
    /// The conflict is not the bump's own, and why. The branch and the
    /// tracked files are as they were.
    Contested(String),
}

impl From<Stopped> for Ended {
    fn from(stopped: Stopped) -> Ended {
        match stopped {
            Stopped::Refused(words) => Ended::Refused(words),
            Stopped::Contested(why) => Ended::Contested(why),
        }
    }
}

/// Merges `revision`, the base's that the bump's change conflicts with, into
/// the branch of the checkout at `checkout`, and commits the merge; nothing
/// where the branch holds it already. The merge holds the base's copy of
/// each file that a move's commit on the branch changed, in conflict or not,
/// since a file merged cleanly can hold a move's claim without its pin. Each
/// move is then to run again, from the base's pins. It says to `out` what it
/// did.
///
/// It stops, for an agent, where that would lose or cannot settle something:
/// another file is in conflict, a moved file holds a change that no move
/// made, or the revision holds no such file.
pub fn take_in(checkout: &Path, revision: &str, out: &mut dyn Write) -> Result<(), Stopped> {
    let full = matches!(revision.len(), 40 | 64) && revision.chars().all(|c| c.is_ascii_hexdigit());
    if !full {
        return Err(Stopped::Refused(format!(
            "{CONFLICT_REVISION}: {revision:?} is no full commit id"
        )));
    }
    unchanged(checkout).map_err(Stopped::Refused)?;
    // The bump ends no merge that it did not begin.
    if merging(checkout) {
        return Err(Stopped::Refused(
            "the checkout: a merge is under way in it".to_string(),
        ));
    }
    let short = &revision[..12];
    let contested = |why: String| Stopped::Contested(format!("the conflict with {short}: {why}"));

    git(checkout, &["rev-list", "-1", revision]).map_err(contested)?;
    let base = git(checkout, &["merge-base", "HEAD", revision])
        .map_err(|_| contested("the branch shares no commit with it".to_string()))?;
    let base = base.trim();
    if base.eq_ignore_ascii_case(revision) {
        let _ = writeln!(out, "took in nothing: the branch holds {short} already");
        return Ok(());
    }
    let files = moved_files(checkout, base, revision).map_err(contested)?;
    let merged = merge(checkout, revision, &files)
        .and_then(|()| {
            let mut body = "The base's copy of each file that the bump moved:\n".to_string();
            for file in &files {
                body.push('\n');
                body.push_str(file);
            }
            let subject = format!("chore(deps): take in {short} after a conflict");
            commit(checkout, "the merge", &subject, &body)
                .map_err(|why| format!("its merge's commit failed: {why}"))
        })
        .map_err(|why| {
            if !merging(checkout) {
                return contested(why);
            }
            contested(match git(checkout, &["merge", "--abort"]) {
                Ok(_) => why,
                Err(failed) => format!("{why}; ending the merge: {failed}"),
            })
        })?;
    let files: Vec<&str> = files.iter().map(String::as_str).collect();
    let _ = writeln!(
        out,
        "took in {short}: the base's copy of {}",
        if files.is_empty() {
            "no file, since no move is on the branch".to_string()
        } else {
            files.join(", ")
        }
    );
    if let Some(hook) = merged {
        let _ = writeln!(out, "not as merged {short}: {hook}");
    }
    Ok(())
}

/// Each file that a move's commit changed, of the moves since `base`, the
/// base's revision that the branch last took in; or why the base's copy at
/// `revision` cannot take the place of one. A move's commit holds whatever
/// the copy that it began from held, so that copy must be an earlier move's,
/// or the one of `base`. The head's copy must be the one that the last move
/// left, or the one of `base`.
fn moved_files(checkout: &Path, base: &str, revision: &str) -> Result<BTreeSet<String>, String> {
    let since = format!("{base}..HEAD");
    // A move made before `base` came in is no descendant of it, and began
    // from an older base's copy.
    let log = git(
        checkout,
        &[
            "log",
            "--no-merges",
            "--ancestry-path",
            "--topo-order",
            "--reverse",
            "--no-show-signature",
            "--format=%H %s",
            &since,
        ],
    )?;
    let moves = log
        .lines()
        .filter_map(|line| line.split_once(' '))
        .filter(|(_, subject)| is_move_subject(subject));
    // Of each file, the copy of `base`, then the one that each move left,
    // the oldest first.
    let mut copies: BTreeMap<String, Vec<String>> = BTreeMap::new();
    let mut changed_between = BTreeSet::new();
    for (commit, _) in moves {
        let changed = git(
            checkout,
            &[
                "diff-tree",
                "--no-commit-id",
                "--name-only",
                "--no-renames",
                "-r",
                "-z",
                commit,
            ],
        )?;
        for file in paths(&changed) {
            let began = copy_at(checkout, &format!("{commit}^"), &file)?;
            let left = copy_at(checkout, commit, &file)?;
            if !copies.contains_key(&file) {
                copies.insert(file.clone(), vec![copy_at(checkout, base, &file)?]);
            }
            let own = copies.entry(file.clone()).or_default();
            if !own.contains(&began) {
                changed_between.insert(file);
            }
            own.push(left);
        }
    }
    let mut unfit = Vec::new();
    for (file, own) in &copies {
        let head = copy_at(checkout, "HEAD", file)?;
        let at_head = own.first() == Some(&head) || own.last() == Some(&head);
        if changed_between.contains(file) || !at_head {
            unfit.push(format!("{file} holds a change that no move made"));
        } else if !copy_at(checkout, revision, file)?.contains(" blob ") {
            unfit.push(format!("{file} is no file in the base now"));
        }
    }
    if unfit.is_empty() {
        Ok(copies.into_keys().collect())
    } else {
        Err(unfit.join("; "))
    }
}

/// What the tree of `commit` holds at `file`, its mode, type and object, as
/// git lists them; empty where it holds nothing there.
fn copy_at(checkout: &Path, commit: &str, file: &str) -> Result<String, String> {
    git(
        checkout,
        &["ls-tree", "--full-tree", "-z", commit, "--", file],
    )
}

/// Begins the merge of `revision`, and settles it with the base's copy of
/// each of `files`, which leaves it to be committed; or says why not, with
/// the merge under way where git began one.
fn merge(checkout: &Path, revision: &str, files: &BTreeSet<String>) -> Result<(), String> {
    let began = git(
        checkout,
        &["merge", "--no-ff", "--no-squash", "--no-commit", revision],
    );
    if !merging(checkout) {
        return Err(began
            .err()
            .unwrap_or_else(|| "git began no merge".to_string()));
    }
    let conflicts = git(
        checkout,
        &[
            "diff",
            "--name-only",
            "--no-relative",
            "--diff-filter=U",
            "-z",
        ],
    )?;
    let conflicts = paths(&conflicts);
    let others: Vec<String> = conflicts
        .iter()
        .filter(|file| !files.contains(*file))
        .map(|file| format!("{file} is in conflict, and no move changed it"))
        .collect();
    if !others.is_empty() {
        return Err(others.join("; "));
    }
    // git names no conflict where it failed for another reason.
    if let (Err(why), true) = (began, conflicts.is_empty()) {
        return Err(why);
    }
    // With no path after it, `git checkout <revision> --` would move the
    // checkout itself.
    if files.is_empty() {
        return Ok(());
    }
    let mut args = vec!["checkout", revision, "--"];
    let specs: Vec<String> = files.iter().map(|f| format!(":(top,literal){f}")).collect();
    args.extend(specs.iter().map(String::as_str));
    git(checkout, &args).map(|_| ())
}

/// Whether a merge is under way in the checkout.
fn merging(checkout: &Path) -> bool {
    git(
        checkout,
        &["rev-parse", "--quiet", "--verify", "MERGE_HEAD"],
    )
    .is_ok()
}

/// The paths that git gave with `-z`.
fn paths(given: &str) -> Vec<String> {
    given
        .split('\0')
        .filter(|path| !path.is_empty())
        .map(str::to_string)
        .collect()
}

/// Refuses a checkout whose tracked files hold changes, so that each commit
/// of the bump holds its own change alone.
fn unchanged(checkout: &Path) -> Result<(), String> {
    match changed(checkout) {
        Err(why) => Err(format!("the checkout: {why}")),
        Ok(paths) if !paths.is_empty() => Err(format!(
            "the checkout: its tracked files hold changes its commit does not: {}",
            paths.join(", ")
        )),
        Ok(_) => Ok(()),
    }
}

/// Runs `plan` in the checkout at `checkout`, each move's output passed to
/// `out`. A checkout whose tracked files hold changes is refused, so each
/// commit holds its own dependency's move alone. Each dependency that
/// reaches its release is one commit of the tracked files its moves
/// changed; one that does not has those files restored to the last
/// commit. The checkout can be a folder of a repository: a move that changes
/// a tracked file outside it is not made, and is undone there too.
pub fn run(plan: &Plan, checkout: &Path, out: &mut dyn Write) -> Ended {
    if let Err(why) = unchanged(checkout) {
        return Ended::Refused(why);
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
                (
                    Verdict::MovedBack { .. } | Verdict::MovedOn { .. } | Verdict::NotYet { .. },
                    _,
                ) => End::Out(planned.nothing_left().unwrap_or_default()),
                (Verdict::Cannot(why), _) => End::NotMoved(why.clone()),
                (Verdict::Move(_), Some(why)) => End::NotMoved(format!(
                    "the tracked files were not restored after an earlier move: {why}"
                )),
                (Verdict::Move(moves), None) => match carry(planned, moves, checkout, out) {
                    Ok(hook) => End::Moved {
                        moves: moves.clone(),
                        hook,
                    },
                    Err(why) => match git(checkout, &["checkout", "HEAD", "--", ":/"]) {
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

/// Runs each move, holds them to change no tracked file outside the checkout
/// where it is a folder of a repository, holds every declaration that was
/// read before the moves to be read after them, and the dependency's pin then
/// to be its release, neither older nor newer, and commits the tracked files
/// the moves changed; or says why not. The commit's body gives the moves,
/// after the folder that they ran in where it is not the repository's root.
/// It gives what a git hook of the repository changed as it committed, where
/// one did ([`commit`]).
fn carry(
    planned: &Planned,
    moves: &[String],
    checkout: &Path,
    out: &mut dyn Write,
) -> Result<Option<String>, String> {
    let before = read_repository(checkout);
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
    let outside = changed_in(checkout, &[":/", ":(exclude)."])?;
    if !outside.is_empty() {
        return Err(format!(
            "its moves changed files outside {}: {}",
            folder_path(checkout)?,
            outside.join(", ")
        ));
    }
    let reading = read(checkout).map_err(|why| format!("after its moves, {why}"))?;
    let new: Vec<String> = newly_unread(&before.deps.unread, &reading.deps.unread)
        .into_iter()
        .map(|one| format!("{} is unread: {}", place(one), one.reason))
        .collect();
    if !new.is_empty() {
        return Err(format!("after its moves, {}", new.join("; ")));
    }
    let dependency = reading
        .deps
        .dependencies
        .iter()
        .find(|d| d.identity == planned.identity)
        .ok_or("its moves left it declared nowhere in the checkout")?;
    match reading.pin(dependency) {
        Pin::Unknown(why) => return Err(format!("its pin is unknown after its moves: {why}")),
        Pin::Known(now) => match reading.rules(dependency).order(&now, &planned.version) {
            Order::Same => {}
            _ if reading.on_branch(dependency) => {
                return Err(format!("its locks record {now}, not {}", planned.version))
            }
            // No rule judged a version past the one named.
            Order::Newer => return Err(format!("its pin {now} past {}", planned.version)),
            Order::Older | Order::Undecided => {
                return Err(format!("its pin {now} is short of {}", planned.version))
            }
        },
    }
    let mut body = moves.join("\n");
    let folder = folder_path(checkout)?;
    if !folder.is_empty() {
        body = format!("In the folder {folder}:\n\n{body}");
    }
    git(checkout, &["add", "--update"])?;
    commit(checkout, "its moves", &move_subject(planned), &body)
        .map_err(|why| format!("its commit failed: {why}"))
}

/// The subject of the commit that moves `planned`.
fn move_subject(planned: &Planned) -> String {
    format!(
        "{}(deps): bump {} from {} to {}",
        planned.commit,
        planned.name,
        planned.pin.as_deref().unwrap_or("unknown"),
        planned.version
    )
}

/// Whether `subject` has the form that [`move_subject`] writes. A name may
/// hold a space; a pin and a version hold none.
fn is_move_subject(subject: &str) -> bool {
    let word = |text: &str| !text.is_empty() && !text.contains(char::is_whitespace);
    [CommitType::Fix, CommitType::Feat, CommitType::Chore]
        .iter()
        .find_map(|of| subject.strip_prefix(&format!("{of}(deps): bump ")))
        .and_then(|rest| rest.rsplit_once(" to "))
        .and_then(|(rest, version)| Some((rest.rsplit_once(" from ")?, version)))
        .is_some_and(|((name, pin), version)| !name.trim().is_empty() && word(pin) && word(version))
}

/// Commits what the index holds, which `made_by` made, as each commit of
/// the bump is made. It gives what a git hook of the repository changed as
/// it committed, where one did ([`not_as_made`]).
fn commit(
    checkout: &Path,
    made_by: &str,
    subject: &str,
    body: &str,
) -> Result<Option<String>, String> {
    let made = git(checkout, &["write-tree"]);
    git(checkout, &["commit", "--quiet", "-m", subject, "-m", body])?;
    Ok(not_as_made(checkout, made_by, made))
}

/// What a git hook of the repository changed as the bump committed the tree
/// `made`, which `made_by` made: the files that the commit holds otherwise,
/// and the tracked files it left changed; or that they could not be read.
/// None where the commit and the checkout are that tree. The bump mends
/// nothing, since a hook's change is the repository's own.
fn not_as_made(checkout: &Path, made_by: &str, made: Result<String, String>) -> Option<String> {
    let read = made.and_then(|made| {
        let committed = git(
            checkout,
            &["diff", "--name-only", made.trim(), "HEAD^{tree}"],
        )?;
        let committed: Vec<String> = committed.lines().map(str::to_string).collect();
        Ok((committed, changed(checkout)?))
    });
    let (committed, left) = match read {
        Ok(read) => read,
        Err(why) => {
            return Some(format!(
                "whether a git hook of the repository changed its commit could not be read: {why}"
            ))
        }
    };
    let parts: Vec<String> = [
        (format!("its commit differs from {made_by} in"), committed),
        (
            "the checkout holds a change not committed in".to_string(),
            left,
        ),
    ]
    .into_iter()
    .filter(|(_, files)| !files.is_empty())
    .map(|(says, files)| format!("{says} {}", files.join(", ")))
    .collect();
    (!parts.is_empty()).then(|| {
        format!(
            "{}, changed by a git hook of the repository",
            parts.join("; ")
        )
    })
}

/// The tracked files of the checkout that hold changes its commit does
/// not, as git names them.
fn changed(checkout: &Path) -> Result<Vec<String>, String> {
    changed_in(checkout, &[])
}

/// Those of [`changed`] that `specs`, pathspecs of git's, name; all of the
/// repository's where there are none.
fn changed_in(checkout: &Path, specs: &[&str]) -> Result<Vec<String>, String> {
    let mut args = vec!["status", "--porcelain", "--untracked-files=no", "--"];
    args.extend(specs);
    let status = git(checkout, &args)?;
    Ok(status
        .lines()
        .filter(|line| line.len() > 3)
        .map(|line| line[3..].to_string())
        .collect())
}

/// The path of the checkout from its repository's root, with no last `/`;
/// empty where it is that root.
fn folder_path(checkout: &Path) -> Result<String, String> {
    let prefix = git(checkout, &["rev-parse", "--show-prefix"])?;
    let prefix = prefix.trim_end_matches('\n');
    Ok(prefix.strip_suffix('/').unwrap_or(prefix).to_string())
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

#[cfg(test)]
mod tests {
    use super::*;

    /// What writes a move's subject and what reads it hold to each other:
    /// each type, a name with a space, and a pin that is unknown.
    #[test]
    fn made_again_subject_reads_as_written() {
        for commit in [CommitType::Fix, CommitType::Feat, CommitType::Chore] {
            for name in ["forge", "acme build tools", "@acme/from to"] {
                for pin in [Some("1.4.0".to_string()), None] {
                    let planned = Planned {
                        identity: Identity::parse("pkg:github/acme/forge").unwrap(),
                        name: name.into(),
                        pin,
                        version: "1.5.0".into(),
                        rules: Rules::Semver,
                        steps: Steps::None,
                        verdict: Verdict::Met,
                        files: vec![],
                        commit,
                    };
                    let subject = move_subject(&planned);
                    assert!(is_move_subject(&subject), "{subject}");
                }
            }
        }
        for other in [
            "chore(deps): take in 4f2a91c0b7de after a conflict",
            "fix(app): bump forge from 1.4.0 to 1.5.0",
            "chore(deps): bump forge from 1.4.0 to 1.5.0 and mend the app",
        ] {
            assert!(!is_move_subject(other), "{other}");
        }
    }
}
