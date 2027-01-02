//! The timber release lookup: for each identity `.config/headwater.toml`
//! binds to it, the head of the channel the binding names, which is the
//! one version timber has accepted onto that channel, as timber answers on
//! the asker's host. The host's one timber serving process answers the
//! question `versions` on its socket, of one drive and one repository: each
//! channel's head and when it moved there, and each version with its notes
//! and the moves that brought a channel to it. The release is dated by the
//! move that brought the channel to it and linked to the version's tag.
//!
//! Where an identity's dependency channel is a timber channel, no other
//! release lookup answers for it, so a version reaches a report only once
//! a move puts it on the channel. For `headwater check`, the lookup
//! answers every version the channel held; for `headwater bump`, beside
//! them, the channel's moves in their order and the notes of each version
//! of the component, all from the one answer.
//!
//! timber answers a version's notes as text, as absent or as unreadable,
//! and only a text is read, an empty one among them: the other two are
//! unread with timber's words, and never notes that name no step.
//!
//! Beside each version, timber answers whether it holds a breaking change,
//! in the form of its commit `0d316c290`, first published in `v0.30.0`: a
//! yes, a no, or `absent` where the version's index says nothing, which an
//! older timber's answer says of every version by giving no such member.
//! Any other answer is a version that timber could not read, and never a
//! no (a-version-that-timber-calls-breaking-is-offered-as-a-major-one).
//!
//! timber gives an error in the tools' one form, an object `error` with
//! `kind`, `message` and `next`, or in its own form of before, where
//! `answer` names the error. Both are read, by one function, wherever an
//! answer or a part of one can be an error
//! (every-tool-prints-an-error-in-one-json-form). An `error` that is there
//! is never passed over: one that is no object is of no form.
//!
//! timber gives the moment of a move, `moved_at`, as text in UTC from its
//! protocol 10 on, and as a number of seconds before it. One function reads
//! both, and the two compare as one moment.
//!
//! A run that an event of the drive's store triggered names the event in
//! each question, which timber answers once its copy holds it
//! (timber-answers-for-a-followed-repository-as-for-the-drives-own). Where
//! timber says that it does not hold the event, or gives no answer in
//! time, the run asks it nothing more: each repository it then comes to is
//! unread with those words, and the next run asks again.

use std::cell::RefCell;
use std::collections::BTreeMap;
use std::io::{self, BufRead, BufReader, Read, Write};
use std::os::unix::net::UnixStream;
use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};

use headwater_core::seams::{
    BreakingVersion, ChannelHeld, ComponentNotes, Listed, Listing, NotesAnswer, Query,
    ReleaseLookup, UnreadVersion,
};
use headwater_core::Identity;
use serde_json::Value;
use time::format_description::well_known::Rfc3339;
use time::OffsetDateTime;

/// The profiles' names in a binding and a report.
pub const LOOKUP: &str = "timber";
pub const NOTES: &str = "timber";

/// The socket in timber's state folder where the host's timber serving
/// process answers.
pub const SOCKET: &str = "drive-store.sock";

/// The first version of timber's protocol that answers the question
/// `versions`, whose form stays in each later one.
pub const PROTOCOL: u64 = 8;

/// How long the lookup waits for one answer. timber waits up to 30 seconds
/// for the event, then starts reads of indexes for 20, the last of which
/// can take some 30 more; the rest is for the notes, which it renders as it
/// answers. A question that runs out of it is unread, never a no, and the
/// next run asks again.
const WAIT: Duration = Duration::from_secs(120);

/// The component a repository that names none publishes as.
const REPOSITORY_COMPONENT: &str = "repository";

/// Whatever answers the question `versions` of a drive about one
/// repository, as timber's serving process does: its answer in timber's one
/// answer form, or why none came.
pub trait VersionsSource {
    fn versions(&self, drive: &str, owner: &str, name: &str) -> Result<Value, String>;
}

impl<S: VersionsSource + ?Sized> VersionsSource for &S {
    fn versions(&self, drive: &str, owner: &str, name: &str) -> Result<Value, String> {
        (**self).versions(drive, owner, name)
    }
}

/// The host's timber serving process, on its socket, as one run asks it.
#[derive(Clone, Debug)]
pub struct HostTimber {
    /// The socket's path, none where the host names no folder of state.
    pub socket: Option<PathBuf>,
    /// The number of the event of the drive's timber store that triggered
    /// the run, which each question names, where one did.
    pub event: Option<u64>,
    /// How long one answer is waited for.
    pub wait: Duration,
    /// The answer that ended the run's questions, given for each later one:
    /// that timber does not hold the event, or that no answer came in time.
    ended: RefCell<Option<Result<Value, String>>>,
}

impl HostTimber {
    /// The timber that answers on `socket`, asked of no event.
    pub fn on(socket: Option<PathBuf>) -> HostTimber {
        HostTimber {
            socket,
            event: None,
            wait: WAIT,
            ended: RefCell::new(None),
        }
    }

    /// The host's own, asked by a run that the event numbered `event`
    /// triggered, or that none did.
    pub fn triggered_by(event: Option<u64>) -> HostTimber {
        HostTimber {
            event,
            ..HostTimber::default()
        }
    }

    /// Whether `answer` says that timber does not hold the event the
    /// question named: an unreadable answer whose words name the event.
    /// Any other unreadable answer is its repository's alone.
    fn lacks_the_event(&self, answer: &Value) -> bool {
        self.event.is_some_and(|event| {
            ok(answer).is_err_and(|why| {
                why.kind == NotOkKind::Unreadable && why.words.contains(&format!("event {event} "))
            })
        })
    }
}

impl Default for HostTimber {
    /// The socket in timber's state folder, `$XDG_STATE_HOME/timber`, else
    /// `~/.local/state/timber`.
    fn default() -> HostTimber {
        let var = |name: &str| {
            std::env::var_os(name)
                .filter(|value| !value.is_empty())
                .map(PathBuf::from)
        };
        let state =
            var("XDG_STATE_HOME").or_else(|| var("HOME").map(|home| home.join(".local/state")));
        HostTimber::on(state.map(|state| state.join("timber").join(SOCKET)))
    }
}

impl VersionsSource for HostTimber {
    fn versions(&self, drive: &str, owner: &str, name: &str) -> Result<Value, String> {
        if let Some(ended) = &*self.ended.borrow() {
            return ended.clone();
        }
        let Some(socket) = &self.socket else {
            return Err(
                "neither XDG_STATE_HOME nor HOME is set, so timber's socket has no place"
                    .to_string(),
            );
        };
        let unreached = |why: String| {
            format!(
                "timber's serving process at {} did not answer: {why}; `timber status --page` in a checkout of {owner}/{name} starts it",
                socket.display()
            )
        };
        let ended = |error: io::Error| {
            if !matches!(
                error.kind(),
                io::ErrorKind::WouldBlock | io::ErrorKind::TimedOut
            ) {
                return unreached(error.to_string());
            }
            let why = format!(
                "timber's serving process at {} gave no answer about {owner}/{name} in {} seconds, so this run asks it nothing more, and the next run asks again",
                socket.display(),
                self.wait.as_secs_f32()
            );
            *self.ended.borrow_mut() = Some(Err(why.clone()));
            why
        };
        let stream = UnixStream::connect(socket).map_err(|e| unreached(e.to_string()))?;
        stream
            .set_read_timeout(Some(self.wait))
            .and_then(|()| stream.set_write_timeout(Some(self.wait)))
            .map_err(|e| unreached(e.to_string()))?;
        let mut lines = BufReader::new(Until {
            stream: &stream,
            end: Instant::now() + self.wait,
        });
        let hello = line(&mut lines).map_err(ended)?;
        spoken(socket, &hello)?;
        let event = self
            .event
            .map_or_else(String::new, |event| format!(r#","event":{event}"#));
        // One line, its keys in the order that timber's own form gives them.
        let question = format!(
            r#"{{"question":"versions","drive":{},"repository":{{"owner":{},"name":{}}}{event}}}"#,
            Value::from(drive),
            Value::from(owner),
            Value::from(name)
        );
        writeln!(&stream, "{question}").map_err(ended)?;
        let answer = line(&mut lines).map_err(ended)?;
        let answer = serde_json::from_str(&answer)
            .map_err(|e| unreached(format!("its answer is not JSON: {e}")))?;
        if self.lacks_the_event(&answer) {
            *self.ended.borrow_mut() = Some(Ok(answer.clone()));
        }
        Ok(answer)
    }
}

/// What timber writes on `stream`, read until `end` and no later, however
/// many pieces it comes in.
struct Until<'a> {
    stream: &'a UnixStream,
    end: Instant,
}

impl Read for Until<'_> {
    fn read(&mut self, into: &mut [u8]) -> io::Result<usize> {
        let left = self.end.saturating_duration_since(Instant::now());
        if left.is_zero() {
            return Err(io::ErrorKind::TimedOut.into());
        }
        // macOS refuses to set it once timber has closed its end, which it
        // does with its answer written: the read then waits for nothing.
        let _ = self.stream.set_read_timeout(Some(left));
        self.stream.read(into)
    }
}

/// The next line that timber writes, or why none came.
fn line(lines: &mut impl BufRead) -> io::Result<String> {
    let mut line = String::new();
    match lines.read_line(&mut line)? {
        0 => Err(io::Error::new(
            io::ErrorKind::UnexpectedEof,
            "it closed the connection and wrote no line",
        )),
        _ => Ok(line),
    }
}

/// Whether what answers on `socket`, whose first line is `hello`, is a
/// timber that knows the question; or what to do where it is not, in which
/// case nothing is asked.
fn spoken(socket: &Path, hello: &str) -> Result<(), String> {
    let read: Value = serde_json::from_str(hello).unwrap_or_default();
    match (read["hello"].as_str(), read["protocol"].as_u64()) {
        (Some("timber"), Some(protocol)) if protocol >= PROTOCOL => Ok(()),
        (Some("timber"), Some(protocol)) => Err(format!(
            "timber's serving process at {} speaks protocol {protocol}, and headwater needs {PROTOCOL} or later: update timber",
            socket.display()
        )),
        _ => Err(format!(
            "what answers at {} is not timber: its first line is {:?}",
            socket.display(),
            hello.trim_end()
        )),
    }
}

/// One identity's binding: the channel read, and the component where the
/// publishing repository names one.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Bound {
    pub identity: Identity,
    pub channel: String,
    pub component: Option<String>,
}

/// The lookup over a source of versions, for the identities bound to it,
/// asked of one drive; where the drive is why none was taken, no question
/// is asked and each identity is unreached with it.
pub struct Timber<S: VersionsSource> {
    pub source: S,
    pub drive: Result<String, String>,
    pub bound: Vec<Bound>,
}

impl<S: VersionsSource> ReleaseLookup for Timber<S> {
    fn name(&self) -> &str {
        LOOKUP
    }

    fn list_releases(&self, queries: &[Query]) -> Vec<(Identity, Listing)> {
        queries
            .iter()
            .map(|query| {
                let listing = match self.bound.iter().find(|b| b.identity == query.identity) {
                    None => Listing::Unreached(format!(
                        "the binding names no timber channel for {}",
                        query.identity
                    )),
                    Some(bound) => self
                        .head(query, bound)
                        .map_or_else(Listing::Unreached, |head| Listing::Listed(vec![head])),
                };
                (query.identity.clone(), listing)
            })
            .collect()
    }
}

impl<S: VersionsSource> Timber<S> {
    fn head(&self, query: &Query, bound: &Bound) -> Result<Listed, String> {
        let asked = Asked::of(&self.source, &self.drive, bound)?;
        asked.listed(query)
    }
}

/// What the channel `bound` names held, asked of `source` about `drive`, or
/// why it was not reached.
pub fn ask_held<S: VersionsSource>(
    source: &S,
    drive: &Result<String, String>,
    bound: &Bound,
) -> Result<ChannelHeld, String> {
    Asked::of(source, drive, bound)?.held()
}

/// What timber answered of a channel: what it held, or that the answer has
/// no place for it, in words that say so.
pub enum Channel {
    Held(ChannelHeld),
    Unplaced(String),
}

/// As [`ask_held`], with a channel that the answer has no place for told
/// apart from one that was not reached.
pub fn ask_channel<S: VersionsSource>(
    source: &S,
    drive: &Result<String, String>,
    bound: &Bound,
) -> Result<Channel, String> {
    let asked = Asked::of(source, drive, bound)?;
    match asked.place()? {
        Some(_) => asked.held().map(Channel::Held),
        None => asked.unplaced().map(Channel::Unplaced),
    }
}

/// timber's answer about one repository of a drive, and the binding it was
/// asked for.
struct Asked<'a> {
    answer: Value,
    bound: &'a Bound,
    drive: &'a str,
    owner: &'a str,
    name: &'a str,
}

/// A channel's head: its version, that version's index where the answer
/// gives it, and the moment the channel moved there.
struct Head<'a> {
    version: &'a str,
    index: Option<&'a str>,
    moved_at: OffsetDateTime,
}

/// The moment that `given` spells, in either form of a timber's `moved_at`:
/// text in UTC, in RFC 3339, or a whole number of seconds since the Unix
/// epoch; none where it is neither
/// (a-recorded-time-is-rfc-3339-in-a-field-named-at).
fn moment(given: &Value) -> Option<OffsetDateTime> {
    match given {
        Value::String(text) => OffsetDateTime::parse(text, &Rfc3339)
            .ok()
            .filter(|at| at.offset().is_utc()),
        // The form of a timber of a protocol before 10. This arm goes once
        // no computer runs one, and PROTOCOL is then 10.
        _ => OffsetDateTime::from_unix_timestamp(given.as_i64()?).ok(),
    }
}

impl<'a> Asked<'a> {
    fn of<S: VersionsSource>(
        source: &S,
        drive: &'a Result<String, String>,
        bound: &'a Bound,
    ) -> Result<Asked<'a>, String> {
        let Some((owner, name)) = bound.identity.github_repository() else {
            return Err(format!(
                "{} names no repository timber publishes from",
                bound.identity
            ));
        };
        let drive = drive
            .as_ref()
            .map_err(|why| format!("timber was not asked, since no drive was taken: {why}"))?;
        Ok(Asked {
            answer: source.versions(drive, owner, name)?,
            bound,
            drive,
            owner,
            name,
        })
    }

    /// The one entry of the answer: the repository's.
    fn entry(&self) -> Result<&Value, String> {
        let value = ok(&self.answer).map_err(|why| {
            format!(
                "timber's answer about {}/{} in the drive {} is {why}",
                self.owner, self.name, self.drive
            )
        })?;
        match value["repositories"].as_array().map(Vec::as_slice) {
            Some([entry]) => Ok(entry),
            _ => Err(self.unformed("names no one repository")),
        }
    }

    fn unformed(&self, why: &str) -> String {
        format!(
            "timber's answer about {}/{} in the drive {} is of no form headwater reads: it {why}",
            self.owner, self.name, self.drive
        )
    }

    /// Each of the entry's `list` that is of the component the binding
    /// names, or where it names none, of `repository` or the one of the
    /// repository's own name.
    fn of_component(&self, list: &str) -> Result<Vec<&Value>, String> {
        let Some(all) = self.entry()?[list].as_array() else {
            return Err(self.unformed(&format!("gives no list of {list}")));
        };
        let ours = |of: &str| match &self.bound.component {
            Some(wanted) => of == wanted,
            None => of == REPOSITORY_COMPONENT || of == self.name,
        };
        Ok(all
            .iter()
            .filter(|one| one["component"].as_str().is_some_and(ours))
            .collect())
    }

    /// The place that the answer gives the channel the binding names.
    /// timber gives none to a channel that nothing has moved, declared or
    /// not.
    fn place(&self) -> Result<Option<&Value>, String> {
        let wanted = Some(self.bound.channel.as_str());
        let channels = self.of_component("channels")?;
        Ok(channels
            .into_iter()
            .find(|channel| channel["channel"].as_str() == wanted))
    }

    /// The words for a channel with no place in the answer.
    fn unplaced(&self) -> Result<String, String> {
        let channels = self.of_component("channels")?;
        let wanted = &self.bound.channel;
        let moved: Vec<&str> = channels
            .iter()
            .filter_map(|channel| channel["channel"].as_str())
            .collect();
        let moved = if moved.is_empty() {
            "none has moved".to_string()
        } else {
            format!("those that have moved are {}", moved.join(" and "))
        };
        let component = match &self.bound.component {
            Some(component) => format!("the component {component} of "),
            None => String::new(),
        };
        Ok(format!(
            "timber has no channel {wanted} of {component}{}/{} in the drive {}: nothing has moved {wanted} yet, or the policy declares no channel of that name; check the name, or wait for the channel's first version ({moved})",
            self.owner, self.name, self.drive
        ))
    }

    /// The head of the channel the binding names; one with no place is
    /// unread, whether or not the policy declares it.
    fn head(&self) -> Result<Head<'_>, String> {
        match self.place()? {
            Some(channel) => self.head_of(channel),
            None => Err(self.unplaced()?),
        }
    }

    /// The head that `channel`, one of the entry's, gives.
    fn head_of<'v>(&self, channel: &'v Value) -> Result<Head<'v>, String> {
        let name = channel["channel"].as_str().unwrap_or_default();
        let head = ok(&channel["head"]).map_err(|why| {
            format!(
                "timber's head of {name} for {}/{} is {why}",
                self.owner, self.name
            )
        })?;
        match (head["version"].as_str(), moment(&head["moved_at"])) {
            (Some(version), Some(moved_at)) => Ok(Head {
                version,
                index: head["index"].as_str(),
                moved_at,
            }),
            _ => Err(self.unformed(&format!("gives a head of {name} with no version or moment"))),
        }
    }

    /// The channel's head as a release: its one accepted version, dated by
    /// the move that brought the channel to it, with the notes the answer
    /// gives for that version.
    fn listed(&self, query: &Query) -> Result<Listed, String> {
        let head = self.head()?;
        let versions = self.of_component("versions")?;
        let notes = versions
            .iter()
            .find(|v| {
                v["version"].as_str() == Some(head.version)
                    && (head.index.is_none() || v["index"].as_str() == head.index)
            })
            .map_or_else(none_carried, |v| notes_of(v));
        let date = rfc3339(head.moved_at);
        let tag = query.tag_scheme.tag_of(head.version);
        let (breaking, breaking_unread) = self.breaking(&versions)?;
        Ok(Listed {
            link: format!(
                "https://github.com/{}/{}/releases/tag/{tag}",
                self.owner, self.name
            ),
            tag,
            version: head.version.to_string(),
            date,
            prerelease: None,
            withdrawn: false,
            notes: Some((NOTES.to_string(), notes)),
            upstream_facts: Default::default(),
            breaking,
            breaking_unread,
        })
    }

    /// Of `versions`, those of the component: each that holds a breaking
    /// change, with its notes, and each of which timber could not read it,
    /// with why and what lets timber read it.
    fn breaking(
        &self,
        versions: &[&Value],
    ) -> Result<(Vec<BreakingVersion>, Vec<UnreadVersion>), String> {
        let (mut breaking, mut unread) = (Vec::new(), Vec::new());
        for one in versions {
            let Some(version) = one["version"].as_str() else {
                return Err(self.unformed("gives a version with no name"));
            };
            match breaks(one) {
                Ok(Some(true)) => breaking.push(BreakingVersion {
                    version: version.to_string(),
                    notes: Some(notes_of(one)),
                }),
                Ok(Some(false) | None) => {}
                Err(why) => unread.push(UnreadVersion {
                    version: version.to_string(),
                    reason: format!(
                        "{}. timber reads it through a checkout of {}/{} on the computer where headwater runs: run `timber status --page` in one",
                        why.trim_end_matches('.'),
                        self.owner,
                        self.name
                    ),
                }),
            }
        }
        Ok((breaking, unread))
    }

    /// The channel's head, its moves, each version it held, and the notes
    /// of each version of its component.
    fn held(&self) -> Result<ChannelHeld, String> {
        let head = self.head()?;
        let mut notes = ComponentNotes::default();
        // Each move of the channel: its moment, whether it is the head's,
        // and its version. The answer gives the versions by the version
        // rules, which the sort keeps for moves of one moment.
        let mut moves: Vec<(OffsetDateTime, bool, &str)> = Vec::new();
        for one in self.of_component("versions")? {
            let Some(version) = one["version"].as_str() else {
                return Err(self.unformed("gives a version with no name"));
            };
            notes.versions.push((version.to_string(), notes_of(one)));
            let Some(moved) = one["moves"].as_array() else {
                return Err(self.unformed(&format!("gives {version} no list of moves")));
            };
            for to in moved {
                let (Some(channel), Some(at)) = (to["channel"].as_str(), moment(&to["moved_at"]))
                else {
                    return Err(self.unformed(&format!(
                        "gives a move to {version} with no channel or moment: {to}"
                    )));
                };
                if channel == self.bound.channel {
                    let heads = at == head.moved_at && version == head.version;
                    moves.push((at, heads, version));
                }
            }
        }
        moves.sort_by_key(|(at, heads, _)| (*at, *heads));
        if !moves.iter().any(|(_, heads, _)| *heads) {
            moves.push((head.moved_at, true, head.version));
        }
        // In the moves' order, so the last to a version stands.
        let moved_at: BTreeMap<String, String> = moves
            .iter()
            .filter_map(|(at, _, version)| Some((version.to_string(), rfc3339(*at)?)))
            .collect();
        let moves: Vec<String> = moves.into_iter().map(|(_, _, v)| v.to_string()).collect();
        let mut versions: Vec<String> = Vec::new();
        for version in &moves {
            if !versions.contains(version) {
                versions.push(version.clone());
            }
        }
        for channel in self.of_component("channels")? {
            if let Err(why) = self.head_of(channel) {
                let named = channel["channel"].as_str().unwrap_or_default();
                notes.refused.push(format!("the channel {named}: {why}"));
            }
        }
        let (_, breaking_unread) = self.breaking(&self.of_component("versions")?)?;
        Ok(ChannelHeld {
            head: Some(head.version.to_string()),
            versions,
            breaking_unread,
            moves,
            moved_at,
            notes,
        })
    }
}

/// `moment` in RFC 3339, in UTC, whichever form timber gave it in.
fn rfc3339(moment: OffsetDateTime) -> Option<String> {
    moment.format(&Rfc3339).ok()
}

/// An answer of timber's that is no value: which of its kinds it is, and
/// timber's words.
#[derive(Clone, Debug, PartialEq, Eq)]
struct NotOk {
    kind: NotOkKind,
    words: String,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum NotOkKind {
    Absent,
    Refused,
    Unreadable,
    /// An error of a kind that headwater does not know.
    Other,
    /// An answer in no form that headwater reads.
    Unknown,
}

impl NotOkKind {
    /// The kind that the word `kind` names.
    fn named(kind: &str) -> NotOkKind {
        match kind {
            "absent" => NotOkKind::Absent,
            "refused" => NotOkKind::Refused,
            "unreadable" => NotOkKind::Unreadable,
            _ => NotOkKind::Other,
        }
    }
}

impl std::fmt::Display for NotOk {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(&self.words)
    }
}

/// The value of an answer of timber's, or the error it is, with timber's
/// words. Every answer and each part of one is read here, and nothing else
/// looks at its members `error` and `answer`: the member that is there tells
/// the tools' one form of an error from timber's form of before.
fn ok(answer: &Value) -> Result<&Value, NotOk> {
    let unknown = || NotOk {
        kind: NotOkKind::Unknown,
        words: format!("of no form headwater reads: {answer}"),
    };
    // An `error` that is no object has no kind and no message, so it is of
    // no form, whatever stands beside it.
    if let Some(error) = answer.get("error") {
        return Err(one_form(error).unwrap_or_else(unknown));
    }
    let named = answer["answer"].as_str().unwrap_or_default();
    // An error in timber's form of before, which a timber of a protocol
    // before 10 gives. This arm goes once no computer runs one, and PROTOCOL
    // is then 10.
    let kind = match named {
        "ok" => return answer.get("value").ok_or_else(unknown),
        "absent" | "refused" | "unreadable" => NotOkKind::named(named),
        _ => return Err(unknown()),
    };
    let said = &answer[named];
    // What was asked, or why it was refused, then the source's own words,
    // each where timber gives it.
    let words: Vec<String> = ["what", "why", "said"]
        .iter()
        .filter_map(|key| said.get(key))
        .filter(|word| !word.is_null() && word.as_str() != Some("said"))
        .map(|word| {
            word.as_str()
                .map_or_else(|| word.to_string(), str::to_string)
        })
        .collect();
    let words = if words.is_empty() {
        answer.to_string()
    } else {
        words.join(": ")
    };
    Err(NotOk {
        kind,
        words: format!("{named}: {words}"),
    })
}

/// `error`, an error in the tools' one form, with its kind, its message as
/// it came and each command of its `next`; none where it gives no text as
/// its kind or its message. A member it does not know is passed over.
fn one_form(error: &Value) -> Option<NotOk> {
    let (kind, message) = (error["kind"].as_str()?, error["message"].as_str()?);
    let next: String = error["next"]
        .as_array()
        .into_iter()
        .flatten()
        .filter_map(Value::as_str)
        .map(|command| format!("; next: `{command}`"))
        .collect();
    Some(NotOk {
        kind: NotOkKind::named(kind),
        words: format!("{kind}: {message}{next}"),
    })
}

/// The notes that the answer gives of `version`, one of its versions: a
/// text, which an empty one is too, or unread with why.
fn notes_of(version: &Value) -> NotesAnswer {
    let Some(notes) = version.get("notes") else {
        return none_carried();
    };
    match ok(notes) {
        Ok(Value::String(text)) if text.is_empty() => NotesAnswer::WroteNothing,
        Ok(Value::String(text)) => NotesAnswer::Text(text.clone()),
        Ok(other) => NotesAnswer::Unread(format!("timber gave them as no text: {other}")),
        Err(why) if why.kind == NotOkKind::Absent => {
            NotesAnswer::Unread(format!("timber holds no notes of it: {why}"))
        }
        Err(why) => NotesAnswer::Unread(format!("timber could not give them: {why}")),
    }
}

/// Whether `version`, one of the answer's, holds a breaking change: yes or
/// no as its index says, none where it says nothing, or why timber's
/// answer could not be read.
fn breaks(version: &Value) -> Result<Option<bool>, String> {
    let Some(answer) = version.get("breaking") else {
        return Ok(None);
    };
    match ok(answer) {
        Ok(Value::Bool(yes)) => Ok(Some(*yes)),
        Ok(other) => Err(format!("of no form headwater reads: {other}")),
        Err(why) if why.kind == NotOkKind::Absent => Ok(None),
        Err(why) => Err(why.to_string()),
    }
}

/// The notes of a version that the answer gives none for.
fn none_carried() -> NotesAnswer {
    NotesAnswer::Unread("timber's answer carries no notes for it".to_string())
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;
    use std::cell::RefCell;
    use std::os::unix::net::UnixListener;
    use std::sync::mpsc::{channel as channel_of, Receiver};
    use std::thread::JoinHandle;

    /// A serving process on a socket of the test's own, which takes one
    /// connection, writes `hello`, and then answers with `answer`; and what
    /// it read of the connection to its end.
    fn serving(hello: &str, answer: Value) -> (tempfile::TempDir, HostTimber, JoinHandle<String>) {
        let folder = tempfile::tempdir().unwrap();
        let socket = folder.path().join(SOCKET);
        let listener = UnixListener::bind(&socket).unwrap();
        let hello = hello.to_string();
        let served = std::thread::spawn(move || {
            let (stream, _) = listener.accept().unwrap();
            writeln!(&stream, "{hello}").unwrap();
            let mut read = String::new();
            let mut lines = BufReader::new(&stream);
            while lines.read_line(&mut read).unwrap() > 0 {
                writeln!(&stream, "{answer}").unwrap();
            }
            read
        });
        (folder, HostTimber::on(Some(socket)), served)
    }

    #[test]
    fn judged_version_socket_asks_one_question() {
        let answer = json!({"answer": "ok", "value": {"drive": "d1", "repositories": []}});
        let (_folder, timber, served) =
            serving(r#"{"hello":"timber","protocol":9}"#, answer.clone());
        assert_eq!(timber.versions("d1", "boomdrivedev", "sluice"), Ok(answer));
        assert_eq!(
            served.join().unwrap(),
            "{\"question\":\"versions\",\"drive\":\"d1\",\"repository\":{\"owner\":\"boomdrivedev\",\"name\":\"sluice\"}}\n"
        );
    }

    /// An older timber, and what is no timber, are each named, and no line
    /// is written to either.
    #[test]
    fn judged_version_socket_refuses_protocol_7() {
        for (hello, named) in [
            (
                r#"{"hello":"timber","protocol":7}"#,
                &["protocol 7", "8 or later", "update timber"][..],
            ),
            (
                r#"{"hello":"flume","protocol":8}"#,
                &["is not timber", "flume"],
            ),
            ("HTTP/1.0 400 Bad Request", &["is not timber", "HTTP/1.0"]),
        ] {
            let (_folder, timber, served) = serving(hello, Value::Null);
            let why = timber.versions("d1", "boomdrivedev", "sluice").unwrap_err();
            for word in named {
                assert!(why.contains(word), "{why}");
            }
            assert_eq!(served.join().unwrap(), "", "{hello}");
        }
    }

    #[test]
    fn judged_version_socket_nothing_answers() {
        let folder = tempfile::tempdir().unwrap();
        let socket = folder.path().join(SOCKET);
        let timber = HostTimber::on(Some(socket.clone()));
        let why = timber.versions("d1", "boomdrivedev", "sluice").unwrap_err();
        assert!(why.contains(&socket.display().to_string()), "{why}");
        let starts = "`timber status --page` in a checkout of boomdrivedev/sluice starts it";
        assert!(why.contains(starts), "{why}");
        let why = HostTimber::on(None)
            .versions("d1", "boomdrivedev", "sluice")
            .unwrap_err();
        assert!(why.contains("XDG_STATE_HOME"), "{why}");
    }

    /// timber, giving one entry of sluice, and keeping the drive of each
    /// question it is asked.
    struct Sluice {
        channels: Vec<Value>,
        versions: Vec<Value>,
        asked: RefCell<Vec<String>>,
    }

    impl VersionsSource for Sluice {
        fn versions(&self, drive: &str, owner: &str, name: &str) -> Result<Value, String> {
            self.asked.borrow_mut().push(drive.to_string());
            Ok(
                json!({"answer": "ok", "value": {"drive": drive, "repositories": [
                    {"repository": {"owner": owner, "name": name}, "read": "source",
                     "channels": self.channels, "versions": self.versions}
                ]}}),
            )
        }
    }

    /// The channel `name` of the component `sluice`, at `version` since
    /// `moved_at`.
    fn channel(name: &str, version: &str, moved_at: i64) -> Value {
        json!({"component": "sluice", "channel": name, "head": {"answer": "ok",
            "value": {"version": version, "index": format!("sha256:{version}"), "moved_at": moved_at}}})
    }

    /// `version` of the component `sluice`, with its notes in timber's
    /// answer form and each move of a channel to it.
    fn version(version: &str, notes: Value, moves: &[(&str, i64)]) -> Value {
        let moves: Vec<Value> = moves
            .iter()
            .map(|(channel, at)| json!({"channel": channel, "moved_at": at}))
            .collect();
        json!({"component": "sluice", "version": version, "index": format!("sha256:{version}"),
            "tag": format!("v{version}"), "moves": moves, "notes": notes,
            "runs": {"answer": "ok", "value": []}})
    }

    fn wrote(text: &str) -> Value {
        json!({"answer": "ok", "value": text})
    }

    fn bound(channel: &str) -> Bound {
        Bound {
            identity: Identity::github("boomdrivedev", "sluice"),
            channel: channel.into(),
            component: None,
        }
    }

    /// What the channel `bound` names answers for the bump, asked once of
    /// the drive `d1`.
    fn held_by(
        bound: &Bound,
        channels: Vec<Value>,
        versions: Vec<Value>,
    ) -> Result<ChannelHeld, String> {
        let source = Sluice {
            channels,
            versions,
            asked: RefCell::new(vec![]),
        };
        let held = ask_held(&source, &Ok("d1".into()), bound);
        assert_eq!(*source.asked.borrow(), vec!["d1"]);
        held
    }

    fn stable_of(channels: Vec<Value>, versions: Vec<Value>) -> ChannelHeld {
        held_by(&bound("stable"), channels, versions).unwrap()
    }

    /// The notes that a scan's one release and a bump's version each have
    /// of sluice 0.98.0, `stable`'s head, whose notes timber answers so.
    fn notes_answered(notes: Value) -> NotesAnswer {
        let channels = vec![channel("stable", "0.98.0", 1795000000)];
        let versions = vec![version("0.98.0", notes, &[("stable", 1795000000)])];
        let held = stable_of(channels.clone(), versions.clone());
        let lookup = Timber {
            source: Sluice {
                channels,
                versions,
                asked: RefCell::new(vec![]),
            },
            drive: Ok("d1".into()),
            bound: vec![bound("stable")],
        };
        let query = Query::of_identity(Identity::github("boomdrivedev", "sluice"));
        let Listing::Listed(listed) = &lookup.list_releases(&[query])[0].1 else {
            panic!("sluice is unreached")
        };
        let [(_, for_the_bump)] = held.notes.versions.as_slice() else {
            panic!("{:?}", held.notes)
        };
        assert_eq!(
            listed[0].notes,
            Some((NOTES.to_string(), for_the_bump.clone()))
        );
        for_the_bump.clone()
    }

    fn unread(notes: Value, named: &[&str]) {
        let NotesAnswer::Unread(why) = notes_answered(notes.clone()) else {
            panic!("{notes} is read")
        };
        for word in named {
            assert!(why.contains(word), "{why}");
        }
    }

    #[test]
    fn judged_version_answer_notes_text() {
        assert_eq!(
            notes_answered(wrote("## Fixes")),
            NotesAnswer::Text("## Fixes".into())
        );
    }

    #[test]
    fn judged_version_answer_notes_empty_text_is_read() {
        assert_eq!(notes_answered(wrote("")), NotesAnswer::WroteNothing);
    }

    #[test]
    fn judged_version_answer_notes_absent_is_unread() {
        unread(
            json!({"answer": "absent", "absent": {"what": "the notes of sluice 0.98.0",
                "source": {"seam": "drive_store", "profile": "bound"}}}),
            &["timber holds no notes of it", "the notes of sluice 0.98.0"],
        );
    }

    /// Notes that timber could not give, and notes in no form that is read,
    /// are each unread: none is taken for notes that name no step.
    #[test]
    fn judged_version_answer_notes_unreadable_is_unread() {
        let said = "no checkout on this host has named boomdrivedev/sluice";
        unread(
            json!({"answer": "unreadable", "unreadable": {"what": "the notes of sluice 0.98.0",
                "said": said, "source": {"seam": "host", "profile": "checkouts"}}}),
            &["unreadable", said],
        );
        unread(
            json!({"answer": "refused", "refused": {"why": "said", "said": "not now"}}),
            &["refused", "not now"],
        );
        unread(json!({"answer": "ok", "value": null}), &["no text"]);
        unread(json!({"answer": "ok"}), &["no form"]);
        unread(json!("## Fixes"), &["no form"]);
    }

    /// A version whose entry gives no notes is unread, beside one that is
    /// read.
    #[test]
    fn judged_version_answer_notes_left_out_are_unread() {
        let mut bare = version("0.97.5", Value::Null, &[("stable", 1)]);
        bare.as_object_mut().unwrap().remove("notes");
        let held = stable_of(
            vec![channel("stable", "0.98.0", 2)],
            vec![
                bare,
                version("0.98.0", wrote("## Features"), &[("stable", 2)]),
            ],
        );
        assert_eq!(
            held.notes.versions,
            vec![
                (
                    "0.97.5".to_string(),
                    NotesAnswer::Unread("timber's answer carries no notes for it".into())
                ),
                (
                    "0.98.0".to_string(),
                    NotesAnswer::Text("## Features".into())
                ),
            ]
        );
    }

    /// `stable` moved to 0.98.0, back to 0.97.5, to 0.98.0 again and on to
    /// 0.99.0, each move's moment telling its place; `beta`'s moves are not
    /// among them. Of moves at one moment, the head's is last.
    #[test]
    fn judged_version_answer_moves_in_time_order() {
        let held = stable_of(
            vec![
                channel("beta", "0.99.0", 9),
                channel("stable", "0.99.0", 40),
            ],
            vec![
                version("0.97.5", wrote(""), &[("stable", 20)]),
                version(
                    "0.98.0",
                    wrote(""),
                    &[("beta", 5), ("stable", 10), ("stable", 30)],
                ),
                version("0.99.0", wrote(""), &[("beta", 9), ("stable", 40)]),
            ],
        );
        assert_eq!(held.moves, vec!["0.98.0", "0.97.5", "0.98.0", "0.99.0"]);
        assert_eq!(held.versions, vec!["0.98.0", "0.97.5", "0.99.0"]);
        assert_eq!(held.head.as_deref(), Some("0.99.0"));

        let back = stable_of(
            vec![channel("stable", "0.97.5", 10)],
            vec![
                version("0.97.5", wrote(""), &[("stable", 10)]),
                version("0.98.0", wrote(""), &[("stable", 10)]),
            ],
        );
        assert_eq!(back.moves, vec!["0.98.0", "0.97.5"]);
    }

    /// 0.97.6, to which no channel moved, gives its notes and is no version
    /// that `stable` held; a version of another component gives nothing.
    #[test]
    fn judged_version_answer_a_version_no_channel_held() {
        let mut site = version("9.0.0", wrote("## Site"), &[("stable", 3)]);
        site["component"] = json!("site");
        let held = stable_of(
            vec![channel("stable", "0.98.0", 2)],
            vec![
                version("0.97.5", wrote("## Fixes"), &[("stable", 1)]),
                version("0.97.6", wrote("## Between"), &[]),
                version("0.98.0", wrote("## Features"), &[("stable", 2)]),
                site,
            ],
        );
        assert_eq!(held.versions, vec!["0.97.5", "0.98.0"]);
        let text = |v: &str, notes: &str| (v.to_string(), NotesAnswer::Text(notes.to_string()));
        assert_eq!(
            held.notes,
            ComponentNotes {
                versions: vec![
                    text("0.97.5", "## Fixes"),
                    text("0.97.6", "## Between"),
                    text("0.98.0", "## Features")
                ],
                refused: vec![],
            }
        );
    }

    /// `beta`'s head is refused: `stable` is answered, and says so; and
    /// `beta` itself is unreached, with the claims of its fork.
    #[test]
    fn judged_version_answer_a_refused_channel() {
        let mut beta = channel("beta", "0.98.0", 1);
        beta["head"] = json!({"answer": "refused", "refused": {
            "why": {"forked": ["sha256:aa", "sha256:bb"]}, "said": null,
            "source": {"seam": "drive_store", "profile": "bound"}}});
        let channels = vec![beta, channel("stable", "0.98.0", 2)];
        let versions = vec![version("0.98.0", wrote("## Features"), &[("stable", 2)])];
        let held = stable_of(channels.clone(), versions.clone());
        assert_eq!(held.head.as_deref(), Some("0.98.0"));
        let [why] = held.notes.refused.as_slice() else {
            panic!("{:?}", held.notes.refused)
        };
        for word in ["the channel beta", "refused", "sha256:aa", "sha256:bb"] {
            assert!(why.contains(word), "{why}");
        }
        let why = held_by(&bound("beta"), channels, versions).unwrap_err();
        assert!(why.contains("sha256:aa"), "{why}");
    }

    /// A channel's name misspelt, or one that nothing has moved, is
    /// unreached, and never a channel that lists nothing newer.
    #[test]
    fn judged_version_answer_a_channel_with_no_place() {
        let channels = vec![channel("beta", "0.98.0", 1), channel("stable", "0.98.0", 2)];
        let why = held_by(&bound("stabel"), channels, vec![]).unwrap_err();
        for word in [
            "nothing has moved stabel yet",
            "no channel of that name",
            "check the name",
            "wait for the channel's first version",
            "beta and stable",
        ] {
            assert!(why.contains(word), "{why}");
        }
        let why = held_by(&bound("stable"), vec![], vec![]).unwrap_err();
        assert!(why.contains("none has moved"), "{why}");
    }

    /// timber names a component with no name of its own `repository`: a
    /// binding that names none takes it, or the one of the repository's own
    /// name, and one that names a component takes that alone.
    #[test]
    fn judged_version_answer_a_component_with_no_name() {
        let of = |component: &str, at: &str| {
            let mut channel = channel("stable", at, 1);
            channel["component"] = json!(component);
            channel
        };
        for (component, named) in [
            ("repository", None),
            ("sluice", None),
            ("site", Some("site")),
        ] {
            let bound = Bound {
                component: named.map(str::to_string),
                ..bound("stable")
            };
            let channels = vec![of("other", "9.0.0"), of(component, "0.98.0")];
            let held = held_by(&bound, channels, vec![]).unwrap();
            assert_eq!(held.head.as_deref(), Some("0.98.0"), "{component}");
            assert_eq!(held.moves, vec!["0.98.0"], "{component}");
        }
        let why = held_by(&bound("stable"), vec![of("site", "1.0.0")], vec![]).unwrap_err();
        assert!(why.contains("none has moved"), "{why}");
    }
    /// `version` of sluice, whose member `breaking` is `answer`.
    fn saying(at: &str, answer: Value) -> Value {
        let mut one = version(at, wrote(&format!("What {at} changed")), &[]);
        one["breaking"] = answer;
        one
    }

    fn unreadable(said: &str) -> Value {
        json!({"answer": "unreadable", "unreadable": {"what": "the word on sluice", "said": said,
            "source": {"seam": "store", "profile": "registry"}}})
    }

    /// What a scan lists of sluice, whose `stable` is at 0.98.0, where
    /// timber gives `versions`.
    fn listed_of(versions: Vec<Value>) -> Listed {
        let lookup = Timber {
            source: Sluice {
                channels: vec![channel("stable", "0.98.0", 2)],
                versions,
                asked: RefCell::new(vec![]),
            },
            drive: Ok("d1".into()),
            bound: vec![bound("stable")],
        };
        let query = Query::of_identity(Identity::github("boomdrivedev", "sluice"));
        match lookup.list_releases(&[query]).remove(0).1 {
            Listing::Listed(mut listed) => listed.remove(0),
            Listing::Unreached(why) => panic!("{why}"),
        }
    }

    fn breaking_of(listed: &Listed) -> Vec<&str> {
        listed.breaking.iter().map(|b| b.version.as_str()).collect()
    }

    #[test]
    fn breaking_timber_answer_yes_no_and_not_said() {
        let absent = json!({"answer": "absent", "absent": {"what": "the word on sluice 0.97.5",
            "source": {"seam": "drive_store", "profile": "bound"}}});
        for (answer, read) in [
            (wrote_bool(true), Some(true)),
            (wrote_bool(false), Some(false)),
            (absent, None),
        ] {
            assert_eq!(breaks(&saying("0.97.5", answer)), Ok(read));
        }
        // An older timber gives no such member.
        assert_eq!(breaks(&version("0.97.5", wrote(""), &[])), Ok(None));
    }

    fn wrote_bool(yes: bool) -> Value {
        json!({"answer": "ok", "value": yes})
    }

    /// A failed read is never a no: the version is given with timber's
    /// words and what lets timber read it.
    #[test]
    fn breaking_timber_answer_unreadable_is_unread() {
        let listed = listed_of(vec![
            saying("0.97.5", unreadable("the store did not answer.")),
            saying("0.98.0", wrote_bool(false)),
        ]);
        assert_eq!(listed.breaking, vec![]);
        let [unread] = listed.breaking_unread.as_slice() else {
            panic!("{:?}", listed.breaking_unread)
        };
        assert_eq!(unread.version, "0.97.5");
        assert!(
            unread.reason.ends_with(
                "the store did not answer. timber reads it through a checkout of \
                 boomdrivedev/sluice on the computer where headwater runs: run \
                 `timber status --page` in one"
            ),
            "{}",
            unread.reason
        );
    }

    /// A repository with no checkout on the computer: the reason gives
    /// timber's words, and the command that names a checkout to it.
    #[test]
    fn held_back_reason_names_the_page_command() {
        let said = "no command run in a checkout of it on this host has named it";
        let listed = listed_of(vec![saying("0.98.0", unreadable(said))]);
        let reason = &listed.breaking_unread[0].reason;
        assert!(reason.contains(said), "{reason}");
        let run = "a checkout of boomdrivedev/sluice on the computer where headwater runs: run \
                   `timber status --page` in one";
        assert!(reason.contains(run), "{reason}");
    }

    #[test]
    fn breaking_timber_answer_of_no_known_form_is_unread() {
        for answer in [
            json!("perhaps"),
            json!({"answer": "ok", "value": "perhaps"}),
            json!({"answer": "refused", "refused": {"why": "said", "said": "perhaps"}}),
        ] {
            let why = breaks(&saying("0.98.0", answer.clone())).unwrap_err();
            assert!(why.contains("perhaps"), "{answer}: {why}");
        }
    }

    /// An error in the tools' one form, with a member that headwater does not
    /// know.
    fn one_form_of(kind: &str, message: &str, next: &[&str]) -> Value {
        json!({"error": {"kind": kind, "message": message, "next": next,
            "source": {"seam": "drive_store", "profile": "bound"}}})
    }

    /// `beta` is refused: `stable` is answered and says so, and `beta` is
    /// unreached with the message as it came and each command that helps.
    #[test]
    fn one_form_error_for_a_channel() {
        let mut beta = channel("beta", "0.98.0", 1);
        beta["head"] = one_form_of("refused", "a fork:\n  sha256:aa", &["timber status"]);
        let channels = vec![beta, channel("stable", "0.98.0", 2)];
        let versions = vec![version("0.98.0", wrote(""), &[("stable", 2)])];
        let words = "refused: a fork:\n  sha256:aa; next: `timber status`";
        let held = stable_of(channels.clone(), versions.clone());
        assert_eq!(held.head.as_deref(), Some("0.98.0"));
        assert!(held.notes.refused[0].contains(words), "{:?}", held.notes);
        let why = held_by(&bound("beta"), channels, versions).unwrap_err();
        assert!(why.contains(words), "{why}");
    }

    #[test]
    fn one_form_error_for_notes_absent() {
        unread(
            one_form_of("absent", "the notes of sluice 0.98.0", &[]),
            &[
                "timber holds no notes of it",
                "absent: the notes of sluice 0.98.0",
            ],
        );
    }

    #[test]
    fn one_form_error_for_notes_of_no_known_kind() {
        unread(
            one_form_of("expired", "the key has ended", &[]),
            &["timber could not give them", "expired: the key has ended"],
        );
    }

    /// timber says nothing of whether the version breaks something.
    #[test]
    fn one_form_error_for_breaking_absent() {
        let absent = one_form_of("absent", "the word on sluice 0.98.0", &[]);
        let listed = listed_of(vec![saying("0.98.0", absent)]);
        assert_eq!((listed.breaking, listed.breaking_unread), (vec![], vec![]));
    }

    /// A failed read is never a no: the version is given with the reason.
    #[test]
    fn one_form_error_for_breaking_unreadable() {
        let lost = one_form_of("unreadable", "the store did not answer", &[]);
        let listed = listed_of(vec![saying("0.98.0", lost)]);
        assert_eq!(listed.breaking, vec![]);
        let [unread] = listed.breaking_unread.as_slice() else {
            panic!("{:?}", listed.breaking_unread)
        };
        assert_eq!(unread.version, "0.98.0");
        let words = "unreadable: the store did not answer. timber reads it";
        assert!(unread.reason.starts_with(words), "{}", unread.reason);
    }

    /// The error that ends a run's questions ends them in this form too.
    #[test]
    fn one_form_error_of_an_event_not_held() {
        let message = "event 4190 of the store timber_d1 cannot be read:\nnot held yet";
        let (_folder, timber, questions) = answering(Some(4190), LONG, move |_| {
            Some(one_form_of("unreadable", message, &[]))
        });
        for listed in listed_by(&timber, &["sluice", "flume"]) {
            assert!(listed.unwrap_err().contains(message));
        }
        assert_eq!(questions.try_iter().count(), 1);
    }

    /// An error of a kind that a later timber gives is an error with its
    /// kind and its message, wherever it stands.
    #[test]
    fn one_form_error_of_no_known_kind() {
        let mut later = one_form_of("expired", "the key has ended", &[]);
        later["error"]["until"] = json!("2026-12-24T09:00:00Z");
        let why = ok(&later).unwrap_err();
        assert_eq!(why.kind, NotOkKind::Other);
        assert_eq!(why.words, "expired: the key has ended");
        let why = breaks(&saying("0.98.0", later)).unwrap_err();
        assert_eq!(why, "expired: the key has ended");
    }

    #[test]
    fn one_form_error_with_no_message() {
        for error in [
            json!({"kind": "refused"}),
            json!({"message": "not now"}),
            json!({"kind": "absent", "message": null}),
        ] {
            let answer = json!({"error": error});
            let why = ok(&answer).unwrap_err();
            assert_eq!(why.kind, NotOkKind::Unknown, "{answer}");
            assert!(why.words.contains("no form headwater reads"), "{why}");
            assert!(breaks(&saying("0.98.0", answer)).is_err());
        }
    }

    /// An `error` that is no object is an error of no known form, whatever
    /// stands beside it, and never the value beside it.
    #[test]
    fn one_form_error_that_is_no_object() {
        for error in [json!("lost"), json!(["lost"]), json!(false), Value::Null] {
            let mut answer = wrote_bool(false);
            answer["error"] = error;
            let why = ok(&answer).unwrap_err();
            assert_eq!(why.kind, NotOkKind::Unknown, "{answer}");
            assert!(why.words.contains("no form headwater reads"), "{why}");
            assert!(breaks(&saying("0.98.0", answer)).is_err());
        }
    }

    /// The moment 1767225600 plus `seconds`, as a number and as text in UTC.
    fn both_forms(seconds: i64) -> [Value; 2] {
        [
            json!(1_767_225_600 + seconds),
            json!(format!("2026-01-01T00:00:0{seconds}Z")),
        ]
    }

    /// `stable` moved to 0.97.5 and then to 0.98.0, its head: what a bump
    /// reads and what a scan lists, where timber gives the head's moment as
    /// `head` and the moves' as `moves`.
    fn moved_at(head: &Value, moves: [&Value; 2]) -> (Result<ChannelHeld, String>, Listing) {
        let mut stable = channel("stable", "0.98.0", 0);
        stable["head"]["value"]["moved_at"] = head.clone();
        let versions: Vec<Value> = ["0.98.0", "0.97.5"]
            .iter()
            .zip([moves[1], moves[0]])
            .map(|(at, moment)| {
                let mut one = version(at, wrote(""), &[("stable", 0)]);
                one["moves"][0]["moved_at"] = moment.clone();
                one
            })
            .collect();
        let held = held_by(&bound("stable"), vec![stable.clone()], versions.clone());
        let lookup = Timber {
            source: Sluice {
                channels: vec![stable],
                versions,
                asked: RefCell::new(vec![]),
            },
            drive: Ok("d1".into()),
            bound: vec![bound("stable")],
        };
        let query = Query::of_identity(Identity::github("boomdrivedev", "sluice"));
        (held, lookup.list_releases(&[query]).remove(0).1)
    }

    /// Each moment as a number or as text, the head's in one and a move's in
    /// the other: they compare as one moment, so the head's move is found
    /// and not added, and the release has one date.
    #[test]
    fn moment_in_both_forms_is_one_moment() {
        for head in &both_forms(2) {
            for first in &both_forms(1) {
                for last in &both_forms(2) {
                    let (held, listing) = moved_at(head, [first, last]);
                    let named = format!("{head} {first} {last}");
                    assert_eq!(held.unwrap().moves, ["0.97.5", "0.98.0"], "{named}");
                    let Listing::Listed(listed) = listing else {
                        panic!("{named}: {listing:?}")
                    };
                    assert_eq!(listed[0].date.as_deref(), Some("2026-01-01T00:00:02Z"));
                }
            }
        }
    }

    /// A text that is no moment in UTC is what a missing one is, in a head
    /// and in a move.
    #[test]
    fn moment_that_is_none_is_as_a_missing_one() {
        let [_, good] = both_forms(2);
        for bad in [
            Value::Null,
            json!("soon"),
            json!(""),
            json!("1767225602"),
            json!("2026-01-01"),
            json!("2026-01-01T02:00:02+02:00"),
        ] {
            let (held, listing) = moved_at(&bad, [&good, &good]);
            let words = "gives a head of stable with no version or moment";
            let why = held.unwrap_err();
            assert!(why.contains(words), "{bad}: {why}");
            assert!(matches!(listing, Listing::Unreached(why) if why.contains(words)));
            let why = moved_at(&good, [&bad, &good]).0.unwrap_err();
            let words = "gives a move to 0.97.5 with no channel or moment";
            assert!(why.contains(words), "{bad}: {why}");
        }
    }

    #[test]
    fn breaking_timber_gives_a_version_no_channel_held() {
        let listed = listed_of(vec![
            saying("0.97.5", wrote_bool(true)),
            saying("0.98.0", wrote_bool(false)),
        ]);
        assert_eq!(listed.version, "0.98.0");
        assert_eq!(
            listed.breaking,
            vec![BreakingVersion {
                version: "0.97.5".into(),
                notes: Some(NotesAnswer::Text("What 0.97.5 changed".into())),
            }]
        );
    }

    #[test]
    fn breaking_timber_gives_none_that_says_nothing() {
        let listed = listed_of(vec![version("0.98.0", wrote(""), &[("stable", 2)])]);
        assert_eq!((listed.breaking, listed.breaking_unread), (vec![], vec![]));
    }

    #[test]
    fn breaking_timber_leaves_out_another_component() {
        let mut site = saying("2.0.0", wrote_bool(true));
        site["component"] = json!("site");
        let mut lost = saying("2.1.0", unreadable("lost"));
        lost["component"] = json!("site");
        let listed = listed_of(vec![site, lost, saying("0.98.0", wrote_bool(true))]);
        assert_eq!(breaking_of(&listed), vec!["0.98.0"]);
        assert_eq!(listed.breaking_unread, vec![]);
    }
    /// A serving process that takes one connection after another, reads the
    /// question of each and answers with what `answer` makes of it, or with
    /// nothing, holding the connection open; and each question it read.
    fn answering(
        event: Option<u64>,
        wait: Duration,
        answer: impl Fn(&Value) -> Option<Value> + Send + 'static,
    ) -> (tempfile::TempDir, HostTimber, Receiver<Value>) {
        let folder = tempfile::tempdir().unwrap();
        let socket = folder.path().join(SOCKET);
        let listener = UnixListener::bind(&socket).unwrap();
        let (asked, questions) = channel_of();
        std::thread::spawn(move || {
            let mut silent = Vec::new();
            for stream in listener.incoming() {
                let stream = stream.unwrap();
                writeln!(&stream, "{}", json!({"hello": "timber", "protocol": 8})).unwrap();
                let mut line = String::new();
                BufReader::new(&stream).read_line(&mut line).unwrap();
                let question = serde_json::from_str(&line).unwrap();
                let answer = answer(&question);
                asked.send(question).unwrap();
                match answer {
                    Some(answer) => writeln!(&stream, "{answer}").unwrap(),
                    None => silent.push(stream),
                }
            }
        });
        let timber = HostTimber {
            event,
            wait,
            ..HostTimber::on(Some(socket))
        };
        (folder, timber, questions)
    }

    /// timber's answer that its copy holds no event 4190.
    fn no_event() -> Value {
        json!({"answer": "unreadable", "unreadable": {"what": "event 4190 of the store timber_d1",
            "said": "this computer does not hold it yet: its copy holds events up to 4189. Ask again later.",
            "source": {"seam": "drive_store", "profile": "bound"}}})
    }

    /// What `timber` lists of each of `names`, on `stable`: its version, or
    /// why it was unreached.
    fn listed_by(timber: &HostTimber, names: &[&str]) -> Vec<Result<String, String>> {
        let identities = names.iter().map(|n| Identity::github("boomdrivedev", n));
        let lookup = Timber {
            source: timber,
            drive: Ok("d1".into()),
            bound: identities
                .clone()
                .map(|identity| Bound {
                    identity,
                    channel: "stable".into(),
                    component: None,
                })
                .collect(),
        };
        let queries: Vec<Query> = identities.map(Query::of_identity).collect();
        let listings = lookup.list_releases(&queries).into_iter();
        listings
            .map(|(_, listing)| match listing {
                Listing::Listed(mut listed) => Ok(listed.remove(0).version),
                Listing::Unreached(why) => Err(why),
            })
            .collect()
    }

    const LONG: Duration = Duration::from_secs(30);

    #[test]
    fn trigger_question_names_the_event() {
        let (_folder, timber, questions) = answering(Some(4190), LONG, |_| Some(json!({})));
        listed_by(&timber, &["sluice", "flume"]);
        let asked: Vec<Value> = questions.try_iter().collect();
        assert_eq!(asked.len(), 2);
        for question in asked {
            assert_eq!(question["drive"], "d1");
            assert_eq!(question["event"], 4190);
        }
    }

    #[test]
    fn trigger_question_names_none_where_none_was_handed() {
        let (_folder, timber, questions) = answering(None, LONG, |_| Some(json!({})));
        listed_by(&timber, &["sluice"]);
        assert_eq!(questions.try_iter().next().unwrap().get("event"), None);
    }

    /// The event moved `stable` from 0.97.5 to 0.98.0: timber answers with
    /// the move only where the question names it.
    #[test]
    fn trigger_event_held_gives_the_new_head() {
        let answer = |question: &Value| {
            let head = if question["event"] == 4190 {
                "0.98.0"
            } else {
                "0.97.5"
            };
            Some(
                json!({"answer": "ok", "value": {"drive": "d1", "repositories": [{
                "repository": question["repository"], "read": "source",
                "channels": [channel("stable", head, 1795000000)],
                "versions": [version(head, wrote(""), &[("stable", 1795000000)])]}]}}),
            )
        };
        for (event, head) in [(Some(4190), "0.98.0"), (None, "0.97.5")] {
            let (_folder, timber, _questions) = answering(event, LONG, answer);
            assert_eq!(listed_by(&timber, &["sluice"]), vec![Ok(head.to_string())]);
        }
    }

    #[test]
    fn trigger_event_not_held_is_asked_once() {
        let (_folder, timber, questions) = answering(Some(4190), LONG, |_| Some(no_event()));
        for listed in listed_by(&timber, &["sluice", "flume"]) {
            let why = listed.unwrap_err();
            assert!(why.contains("event 4190 of the store timber_d1"), "{why}");
            assert!(why.contains("does not hold it yet"), "{why}");
        }
        assert_eq!(questions.try_iter().count(), 1);
    }

    #[test]
    fn trigger_question_out_of_time_is_asked_once() {
        let (_folder, timber, questions) = answering(None, Duration::from_millis(200), |_| None);
        for listed in listed_by(&timber, &["sluice", "flume"]) {
            let why = listed.unwrap_err();
            assert!(
                why.contains("no answer") && why.contains("0.2 seconds"),
                "{why}"
            );
        }
        assert_eq!(questions.try_iter().count(), 1);
        assert_eq!(HostTimber::on(None).wait, Duration::from_secs(120));
    }

    /// An unreadable answer that names no event, or another one, says
    /// nothing of the next repository.
    #[test]
    fn trigger_another_unreadable_answer_is_its_repositorys_alone() {
        for said in [
            "no checkout on this host has named it",
            "event 41900 is lost",
        ] {
            let answer = move |_: &Value| Some(unreadable(said));
            let (_folder, timber, questions) = answering(Some(4190), LONG, answer);
            for listed in listed_by(&timber, &["sluice", "flume"]) {
                assert!(listed.unwrap_err().contains(said));
            }
            assert_eq!(questions.try_iter().count(), 2);
        }
    }
}
