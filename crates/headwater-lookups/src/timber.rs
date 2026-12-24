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

use std::io::{BufRead, BufReader, Write};
use std::os::unix::net::UnixStream;
use std::path::{Path, PathBuf};
use std::time::Duration;

use headwater_core::seams::{
    ChannelHeld, ComponentNotes, Listed, Listing, NotesAnswer, Query, ReleaseLookup,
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

/// How long the lookup waits for a line: timber renders each version's
/// notes as it answers.
const WAIT: Duration = Duration::from_secs(60);

/// The component a repository that names none publishes as.
const REPOSITORY_COMPONENT: &str = "repository";

/// Whatever answers the question `versions` of a drive about one
/// repository, as timber's serving process does: its answer in timber's one
/// answer form, or why none came.
pub trait VersionsSource {
    fn versions(&self, drive: &str, owner: &str, name: &str) -> Result<Value, String>;
}

/// The host's timber serving process, on its socket: the socket's path,
/// none where the host names no folder of state.
#[derive(Clone, Debug)]
pub struct HostTimber {
    pub socket: Option<PathBuf>,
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
        HostTimber {
            socket: state.map(|state| state.join("timber").join(SOCKET)),
        }
    }
}

impl VersionsSource for HostTimber {
    fn versions(&self, drive: &str, owner: &str, name: &str) -> Result<Value, String> {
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
        let stream = connected(socket).map_err(|e| unreached(e.to_string()))?;
        let mut lines = BufReader::new(&stream);
        let hello = line(&mut lines).map_err(unreached)?;
        spoken(socket, &hello)?;
        // One line, its keys in the order that timber's own form gives them.
        let question = format!(
            r#"{{"question":"versions","drive":{},"repository":{{"owner":{},"name":{}}}}}"#,
            Value::from(drive),
            Value::from(owner),
            Value::from(name)
        );
        writeln!(&stream, "{question}").map_err(|e| unreached(e.to_string()))?;
        let answer = line(&mut lines).map_err(unreached)?;
        serde_json::from_str(&answer).map_err(|e| unreached(format!("its answer is not JSON: {e}")))
    }
}

fn connected(socket: &Path) -> std::io::Result<UnixStream> {
    let stream = UnixStream::connect(socket)?;
    stream.set_read_timeout(Some(WAIT))?;
    stream.set_write_timeout(Some(WAIT))?;
    Ok(stream)
}

/// The next line that timber writes, or why none came.
fn line(lines: &mut impl BufRead) -> Result<String, String> {
    let mut line = String::new();
    match lines.read_line(&mut line) {
        Ok(0) => Err("it closed the connection and wrote no line".to_string()),
        Ok(_) => Ok(line),
        Err(e) => Err(e.to_string()),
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
/// gives it, and the moment the channel moved there, in seconds since the
/// Unix epoch.
struct Head<'a> {
    version: &'a str,
    index: Option<&'a str>,
    moved_at: i64,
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

    /// The head of the channel the binding names. timber gives no place to
    /// a channel that nothing has moved, declared or not, so one with none
    /// is why it is unread, whichever of the two it is.
    fn head(&self) -> Result<Head<'_>, String> {
        let channels = self.of_component("channels")?;
        let wanted = &self.bound.channel;
        let named = |channel: &&&Value| channel["channel"].as_str() == Some(wanted);
        let Some(channel) = channels.iter().find(named) else {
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
            return Err(format!(
                "timber has no channel {wanted} of {component}{}/{} in the drive {}: nothing has moved {wanted} yet, or the policy declares no channel of that name; check the name, or wait for the channel's first version ({moved})",
                self.owner, self.name, self.drive
            ));
        };
        self.head_of(channel)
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
        match (head["version"].as_str(), head["moved_at"].as_i64()) {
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
        let date = OffsetDateTime::from_unix_timestamp(head.moved_at)
            .ok()
            .and_then(|t| t.format(&Rfc3339).ok());
        let tag = query.tag_scheme.tag_of(head.version);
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
            breaking: vec![],
            breaking_unread: vec![],
        })
    }

    /// The channel's head, its moves, each version it held, and the notes
    /// of each version of its component.
    fn held(&self) -> Result<ChannelHeld, String> {
        let head = self.head()?;
        let mut notes = ComponentNotes::default();
        // Each move of the channel: its moment, whether it is the head's,
        // and its version. The answer gives the versions by the version
        // rules, which the sort keeps for moves of one moment.
        let mut moves: Vec<(i64, bool, &str)> = Vec::new();
        for one in self.of_component("versions")? {
            let Some(version) = one["version"].as_str() else {
                return Err(self.unformed("gives a version with no name"));
            };
            notes.versions.push((version.to_string(), notes_of(one)));
            let Some(moved) = one["moves"].as_array() else {
                return Err(self.unformed(&format!("gives {version} no list of moves")));
            };
            for to in moved {
                let (Some(channel), Some(at)) = (to["channel"].as_str(), to["moved_at"].as_i64())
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
        Ok(ChannelHeld {
            head: Some(head.version.to_string()),
            versions,
            moves,
            notes,
        })
    }
}

/// The value of an answer in timber's one answer form, or which of the
/// other three it is, with timber's words.
fn ok(answer: &Value) -> Result<&Value, String> {
    let named = answer["answer"].as_str().unwrap_or_default();
    let said = &answer[named];
    match named {
        "ok" => match answer.get("value") {
            Some(value) => Ok(value),
            None => Err(format!("of no form headwater reads: {answer}")),
        },
        "absent" | "refused" | "unreadable" => {
            // What was asked, or why it was refused, then the source's own
            // words, each where timber gives it.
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
            Err(format!("{named}: {words}"))
        }
        _ => Err(format!("of no form headwater reads: {answer}")),
    }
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
        Err(why) if notes["answer"] == "absent" => {
            NotesAnswer::Unread(format!("timber holds no notes of it: {why}"))
        }
        Err(why) => NotesAnswer::Unread(format!("timber could not give them: {why}")),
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
        let timber = HostTimber {
            socket: Some(socket),
        };
        (folder, timber, served)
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
        let timber = HostTimber {
            socket: Some(socket.clone()),
        };
        let why = timber.versions("d1", "boomdrivedev", "sluice").unwrap_err();
        assert!(why.contains(&socket.display().to_string()), "{why}");
        let starts = "`timber status --page` in a checkout of boomdrivedev/sluice starts it";
        assert!(why.contains(starts), "{why}");
        let why = HostTimber { socket: None }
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
}
