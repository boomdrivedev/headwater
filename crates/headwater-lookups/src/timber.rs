//! The timber release lookup: for each identity `.config/headwater.toml`
//! binds to it, the head of the channel the binding names, which is the
//! one version timber has accepted onto that channel, as timber answers on
//! the asker's host. The host's one timber serving process answers each
//! repository's status at `/<owner>/<name>/status.json`, read from that
//! repository's ledger with the asker's own sign-in; the release is dated
//! by the promotion that moved the channel to it and linked to the
//! version's tag, and its notes are the ones the version's index carries.
//!
//! Where an identity's dependency channel is a timber channel, no other
//! release lookup answers for it, so a version reaches a report only once
//! a promotion puts it on the channel. For `headwater check`, the lookup
//! answers every version the channel held: the one its head moved it to
//! and the one each promotion of its chain moved it to; for
//! `headwater bump`, beside them, the notes of each version that any
//! channel of the component held, all from the one status.

use std::io::{Read, Write};
use std::net::{SocketAddr, TcpStream};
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

/// The core's address, where the host's timber serving process answers
/// (timber's `SERVING_HOST` and `SERVING_PORT`).
pub const ADDRESS: &str = "127.0.0.1:7420";

/// Whatever answers a repository's status, as timber's serving process
/// does: the JSON body, or why none came.
pub trait StatusSource {
    fn status(&self, owner: &str, name: &str) -> Result<Value, String>;
}

/// The host's timber serving process, over HTTP/1.0.
#[derive(Clone, Debug)]
pub struct HostServer {
    pub address: SocketAddr,
}

impl Default for HostServer {
    fn default() -> HostServer {
        let address = std::env::var("HEADWATER_TIMBER_ADDRESS")
            .ok()
            .and_then(|a| a.parse().ok())
            .unwrap_or_else(|| ADDRESS.parse().expect("the core's address is an address"));
        HostServer { address }
    }
}

impl StatusSource for HostServer {
    fn status(&self, owner: &str, name: &str) -> Result<Value, String> {
        let unreached = |why: String| {
            format!(
                "timber's serving process at {} did not answer: {why}; `timber status --page` in a checkout of {owner}/{name} starts it",
                self.address
            )
        };
        let mut stream = TcpStream::connect_timeout(&self.address, Duration::from_secs(3))
            .map_err(|e| unreached(e.to_string()))?;
        stream
            .set_read_timeout(Some(Duration::from_secs(60)))
            .map_err(|e| unreached(e.to_string()))?;
        let request = format!(
            "GET /{owner}/{name}/status.json HTTP/1.0\r\nHost: {}\r\nAccept: application/json\r\n\r\n",
            self.address
        );
        stream
            .write_all(request.as_bytes())
            .map_err(|e| unreached(e.to_string()))?;
        let mut response = Vec::new();
        stream
            .read_to_end(&mut response)
            .map_err(|e| unreached(e.to_string()))?;
        let text = String::from_utf8_lossy(&response);
        let body = text.split_once("\r\n\r\n").map_or("", |(_, body)| body);
        serde_json::from_str(body).map_err(|e| unreached(format!("its answer is not JSON: {e}")))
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

/// The lookup over a status source, for the identities bound to it.
pub struct Timber<S: StatusSource> {
    pub source: S,
    pub bound: Vec<Bound>,
}

impl<S: StatusSource> ReleaseLookup for Timber<S> {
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
                    Some(bound) => self.head(query, bound),
                };
                (query.identity.clone(), listing)
            })
            .collect()
    }
}

impl<S: StatusSource> Timber<S> {
    fn head(&self, query: &Query, bound: &Bound) -> Listing {
        let Some((owner, name)) = query.identity.github_repository() else {
            return Listing::Unreached(format!(
                "{} names no repository timber publishes from",
                query.identity
            ));
        };
        match self.source.status(owner, name) {
            Err(reason) => Listing::Unreached(reason),
            Ok(status) => read_head(&status, query, bound, owner, name),
        }
    }
}

/// The versions the channel `bound` names held, asked of `source`, or why
/// it was not reached.
pub fn ask_chain<S: StatusSource>(source: &S, bound: &Bound) -> Result<ChannelHeld, String> {
    let Some((owner, name)) = bound.identity.github_repository() else {
        return Err(format!(
            "{} names no repository timber publishes from",
            bound.identity
        ));
    };
    let status = source.status(owner, name)?;
    read_chain(&status, bound, owner, name)
}

/// The versions a channel held from a repository's status: the version
/// each promotion of its chain moved it to, then its head's, each once;
/// none for an empty channel; and why, for a refusal or a chain it cannot
/// read, never an empty one. The same status gives the notes of each
/// version that any channel of the component held.
pub fn read_chain(
    status: &Value,
    bound: &Bound,
    owner: &str,
    name: &str,
) -> Result<ChannelHeld, String> {
    let (_, at) = channel_at(status, bound, owner, name)?;
    let (head, versions) = held_by(at, bound, owner, name)?;
    Ok(ChannelHeld {
        head,
        versions,
        notes: component_notes(status, bound, owner, name),
    })
}

/// The head of the channel `bound` names and each version it held, from
/// the value of its `at`.
fn held_by(
    at: &Value,
    bound: &Bound,
    owner: &str,
    name: &str,
) -> Result<(Option<String>, Vec<String>), String> {
    match at["state"].as_str() {
        Some("empty") => Ok((None, vec![])),
        Some("at") => {
            let Some(head) = at["head"]["to"]["version"].as_str() else {
                return Err(format!(
                    "timber's head of {} for {owner}/{name} names no version",
                    bound.channel
                ));
            };
            let Some(chain) = at["chain"].as_array() else {
                return Err(format!(
                    "timber's chain of {} for {owner}/{name} is not a list of promotions",
                    bound.channel
                ));
            };
            let mut versions: Vec<String> = Vec::new();
            for link in chain {
                // Each link is the promotion's claim and the promotion.
                let Some(version) = link
                    .get(1)
                    .and_then(|promotion| promotion["to"]["version"].as_str())
                else {
                    return Err(format!(
                        "a promotion of timber's chain of {} for {owner}/{name} names no version: {link}",
                        bound.channel
                    ));
                };
                if !versions.iter().any(|v| v == version) {
                    versions.push(version.to_string());
                }
            }
            if !versions.iter().any(|v| v == head) {
                versions.push(head.to_string());
            }
            Ok((Some(head.to_string()), versions))
        }
        other => Err(not_read(bound, owner, name, other)),
    }
}

/// The notes of each version that any channel of `bound`'s component held,
/// each version once, as whichever of those channels carries them gives
/// them; and why each of those channels that could not be read was not.
fn component_notes(status: &Value, bound: &Bound, owner: &str, name: &str) -> ComponentNotes {
    let channels: Vec<&Value> = status["value"]["channels"]["value"]["channels"]
        .as_array()
        .into_iter()
        .flatten()
        .filter(|channel| of_component(channel, bound, name))
        .collect();
    let mut notes = ComponentNotes::default();
    for channel in &channels {
        let named = channel["channel"]["name"].as_str().unwrap_or_default();
        let one = Bound {
            channel: named.to_string(),
            ..bound.clone()
        };
        let held = answered_at(channel, owner, name).and_then(|at| held_by(at, &one, owner, name));
        match held {
            Err(why) => notes.refused.push(format!("the channel {named}: {why}")),
            Ok((_, versions)) => {
                for version in versions {
                    if notes.versions.iter().any(|(v, _)| *v == version) {
                        continue;
                    }
                    let carried = channels.iter().filter_map(|c| notes_in(c, &version));
                    // Of two channels that carry a version's notes, one that
                    // read them stands before one that could not.
                    let answer = carried
                        .min_by_key(|n| matches!(n, NotesAnswer::Unread(_)))
                        .unwrap_or_else(none_carried);
                    notes.versions.push((version, answer));
                }
            }
        }
    }
    notes
}

/// Whether a channel of a repository's status is one of `bound`'s
/// component.
fn of_component(channel: &Value, bound: &Bound, name: &str) -> bool {
    let component = channel["channel"]["component"].as_str();
    match &bound.component {
        Some(wanted) => component == Some(wanted.as_str()),
        None => component.is_none() || component == Some(name),
    }
}

/// The notes that a channel of a repository's status carries of `version`;
/// none where it carries none.
fn notes_in(channel: &Value, version: &str) -> Option<NotesAnswer> {
    let logged = channel["notes"]
        .as_array()?
        .iter()
        .find(|logged| logged["version"].as_str() == Some(version))?;
    Some(match logged["notes"]["answer"].as_str() {
        Some("ok") => match logged["notes"]["value"].as_str() {
            Some("") | None => NotesAnswer::WroteNothing,
            Some(text) => NotesAnswer::Text(text.to_string()),
        },
        _ => NotesAnswer::Unread(format!("timber could not render them: {}", logged["notes"])),
    })
}

/// The notes of a version whose status carries none.
fn none_carried() -> NotesAnswer {
    NotesAnswer::Unread("timber's status carries no notes for it".to_string())
}

fn not_read(bound: &Bound, owner: &str, name: &str, state: Option<&str>) -> String {
    format!(
        "timber's channel {} for {owner}/{name} is in a state headwater does not read: {state:?}",
        bound.channel
    )
}

/// The channel `bound` names in a repository's status, and where it is:
/// its entry and the value of its `at`; or why it was not reached.
fn channel_at<'a>(
    status: &'a Value,
    bound: &Bound,
    owner: &str,
    name: &str,
) -> Result<(&'a Value, &'a Value), String> {
    if status.get("answer").and_then(Value::as_str) != Some("ok") {
        return Err(refused("overview", status, owner, name));
    }
    let channels = &status["value"]["channels"];
    if channels.get("answer").and_then(Value::as_str) != Some("ok") {
        return Err(refused("channels", channels, owner, name));
    }
    let found = channels["value"]["channels"]
        .as_array()
        .into_iter()
        .flatten()
        .find(|c| {
            c["channel"]["name"].as_str() == Some(bound.channel.as_str())
                && of_component(c, bound, name)
        });
    let Some(channel) = found else {
        return Err(format!(
            "timber's policy for {owner}/{name} declares no channel {}",
            bound.channel
        ));
    };
    Ok((channel, answered_at(channel, owner, name)?))
}

/// The value of where a channel of a repository's status is, or why the
/// status refused it.
fn answered_at<'a>(channel: &'a Value, owner: &str, name: &str) -> Result<&'a Value, String> {
    let at = &channel["at"];
    if at.get("answer").and_then(Value::as_str) != Some("ok") {
        return Err(refused("channel's chain", at, owner, name));
    }
    Ok(&at["value"])
}

/// Why a repository's status gave no `what`.
fn refused(what: &str, answer: &Value, owner: &str, name: &str) -> String {
    format!(
        "timber's status of {owner}/{name} refused its {what}: {}",
        answer
            .get("refused")
            .or(answer.get("unreadable"))
            .unwrap_or(answer)
    )
}

/// The channel's head from a repository's status: its one accepted
/// version, dated by the promotion that put it there, with the notes the
/// status carries for that version.
pub fn read_head(status: &Value, query: &Query, bound: &Bound, owner: &str, name: &str) -> Listing {
    let (channel, at) = match channel_at(status, bound, owner, name) {
        Ok(found) => found,
        Err(why) => return Listing::Unreached(why),
    };
    match at["state"].as_str() {
        Some("empty") => Listing::Listed(vec![]),
        Some("at") => {
            let head = &at["head"];
            let Some(version) = head["to"]["version"].as_str() else {
                return Listing::Unreached(format!(
                    "timber's head of {} for {owner}/{name} names no version",
                    bound.channel
                ));
            };
            let date = head["at"]
                .as_i64()
                .and_then(|s| OffsetDateTime::from_unix_timestamp(s).ok())
                .and_then(|t| t.format(&Rfc3339).ok());
            let notes = notes_in(channel, version).unwrap_or_else(none_carried);
            let tag = query.tag_scheme.tag_of(version);
            Listing::Listed(vec![Listed {
                link: format!("https://github.com/{owner}/{name}/releases/tag/{tag}"),
                tag,
                version: version.to_string(),
                date,
                prerelease: None,
                withdrawn: false,
                notes: Some((NOTES.to_string(), notes)),
                upstream_facts: Default::default(),
            }])
        }
        other => Listing::Unreached(not_read(bound, owner, name, other)),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;
    use std::cell::Cell;

    /// sluice's status, which counts each time it is asked.
    struct Status {
        channels: Vec<Value>,
        asked: Cell<usize>,
    }

    impl StatusSource for Status {
        fn status(&self, _: &str, _: &str) -> Result<Value, String> {
            self.asked.set(self.asked.get() + 1);
            Ok(
                json!({"answer": "ok", "value": {"channels": {"answer": "ok",
                "value": {"channels": self.channels}}}}),
            )
        }
    }

    /// The channel `name`, promoted to each of `held` in turn, carrying the
    /// notes given.
    fn channel(name: &str, held: &[&str], notes: &[(&str, &str)]) -> Value {
        let to = |version: &str| json!({"to": {"version": version}, "at": 1795000000});
        let chain: Vec<Value> = held.iter().map(|v| json!(["sha256:1", to(v)])).collect();
        let notes: Vec<Value> = notes
            .iter()
            .map(|(v, text)| json!({"version": v, "notes": {"answer": "ok", "value": text}}))
            .collect();
        json!({"channel": {"component": null, "name": name},
            "at": {"answer": "ok", "value": {"state": "at",
                "head": to(held.last().unwrap()), "chain": chain}},
            "notes": notes})
    }

    /// What `stable` of sluice answers for the bump, asked in one status.
    fn stable_of(channels: Vec<Value>) -> ChannelHeld {
        let source = Status {
            channels,
            asked: Cell::new(0),
        };
        let bound = Bound {
            identity: Identity::github("boomdrivedev", "sluice"),
            channel: "stable".into(),
            component: None,
        };
        let held = ask_chain(&source, &bound).unwrap();
        assert_eq!(source.asked.get(), 1);
        held
    }

    fn text(version: &str, notes: &str) -> (String, NotesAnswer) {
        (version.to_string(), NotesAnswer::Text(notes.to_string()))
    }

    #[test]
    fn timber_at_once_notes_of_two_promotions() {
        let held = stable_of(vec![channel(
            "stable",
            &["0.97.5", "0.98.0"],
            &[("0.97.5", "## Fixes"), ("0.98.0", "")],
        )]);
        assert_eq!(held.head.as_deref(), Some("0.98.0"));
        assert_eq!(
            held.notes,
            ComponentNotes {
                versions: vec![
                    text("0.97.5", "## Fixes"),
                    ("0.98.0".to_string(), NotesAnswer::WroteNothing)
                ],
                refused: vec![],
            }
        );
    }

    /// `stable` passed over 0.97.5, which `beta` held; a channel of another
    /// component adds nothing.
    #[test]
    fn timber_at_once_notes_of_a_version_beta_alone_held() {
        let mut site = channel("beta", &["9.0.0"], &[("9.0.0", "## Site")]);
        site["channel"]["component"] = json!("site");
        let held = stable_of(vec![
            channel(
                "beta",
                &["0.97.5", "0.98.0"],
                &[("0.97.5", "## Fixes"), ("0.98.0", "## Features")],
            ),
            channel("stable", &["0.97.2", "0.98.0"], &[("0.97.2", "## Old")]),
            site,
        ]);
        assert_eq!(held.versions, vec!["0.97.2", "0.98.0"]);
        assert_eq!(
            held.notes.versions,
            vec![
                text("0.97.5", "## Fixes"),
                text("0.98.0", "## Features"),
                text("0.97.2", "## Old")
            ]
        );
        assert!(held.notes.refused.is_empty());
    }

    /// The status carries 0.98.0's notes alone, and could not render those
    /// of 0.97.6: the notes of both others are unread, each saying why.
    #[test]
    fn timber_at_once_notes_the_status_leaves_out_are_unread() {
        let mut stable = channel(
            "stable",
            &["0.97.5", "0.97.6", "0.98.0"],
            &[("0.98.0", "## Features"), ("0.97.6", "")],
        );
        stable["notes"][1]["notes"] =
            json!({"answer": "unreadable", "unreadable": {"said": "no tag v0.97.6"}});
        let notes = stable_of(vec![stable]).notes.versions;
        assert_eq!(notes[0].0, "0.97.5");
        assert_eq!(
            notes[0].1,
            NotesAnswer::Unread("timber's status carries no notes for it".into())
        );
        let NotesAnswer::Unread(why) = &notes[1].1 else {
            panic!("0.97.6's notes are read: {notes:?}")
        };
        assert!(why.contains("no tag v0.97.6"), "{why}");
        assert_eq!(notes[2], text("0.98.0", "## Features"));
    }

    /// `beta`'s chain is refused: `stable`'s head is answered, and the
    /// notes of what `beta` held are unread, with the refusal.
    #[test]
    fn timber_at_once_notes_of_a_refused_channel_are_unread() {
        let mut beta = channel("beta", &["0.98.0"], &[]);
        beta["at"] = json!({"answer": "refused", "refused": {"why": "a broken chain"}});
        let held = stable_of(vec![
            beta,
            channel("stable", &["0.98.0"], &[("0.98.0", "## Features")]),
        ]);
        assert_eq!(held.head.as_deref(), Some("0.98.0"));
        assert_eq!(held.notes.versions, vec![text("0.98.0", "## Features")]);
        let [why] = held.notes.refused.as_slice() else {
            panic!("{:?}", held.notes.refused)
        };
        assert!(
            why.contains("beta") && why.contains("a broken chain"),
            "{why}"
        );
    }
}
