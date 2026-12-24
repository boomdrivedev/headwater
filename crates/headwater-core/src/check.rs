//! `headwater check`'s judgement: each pin of each declaration of every
//! dependency that has a dependency channel, held to that channel. A timber
//! channel held a pin where a move brought it to the pin's version, by the
//! dependency's version rules; a branch held
//! one where the commit the lock records is on its line. A pin that gives
//! nothing to ask about is refused, and one whose channel was not reached
//! is unreached; either fails the check. A dependency no entry names is
//! asked about by no channel and counted. A declaration that could not be
//! read is in the check's scope, unread, and fails it where an address it
//! gives names a repository that a `[[timber]]` or `[[git]]` entry names,
//! or where it gives no address the check can parse; any other is outside
//! the check's scope, listed with its type and address, and fails
//! nothing. Beside the verdict of a pin whose timber channel is at a newer
//! version, the check gives why that one is not offered, where a scan would
//! say so; it fails nothing.
//!
//! The judgement reaches no lookup and writes nothing: it reads one
//! reading and the answers its channels gave.

use serde::Serialize;

use crate::breaking_changes::not_offered;
use crate::config::DependencyChannel;
use crate::declaration::{Declaration, Dependency, Input, Pin, Unread};
use crate::identity::Identity;
use crate::reading::{Reading, RepositoryState, TIMBER};
use crate::seams::{ChannelAnswer, ChannelAnswers};
use crate::version::Order;

/// One pin a dependency channel is asked about: the dependency, its
/// channel, and the commit its lock records, which a branch is asked
/// about. A timber channel is asked whatever its pins' commits.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Asked {
    pub identity: Identity,
    pub channel: DependencyChannel,
    pub commit: Option<String>,
}

/// What the check finds of one pin.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
#[serde(tag = "verdict", content = "why", rename_all = "snake_case")]
pub enum Verdict {
    Held,
    Refused(String),
    Unreached(String),
}

/// One pin held to its channel: the dependency, the declaration's label,
/// location, pin and recorded commit, the channel, and the verdict.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct PinCheck {
    pub identity: Identity,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub label: Option<String>,
    pub location: String,
    pub pin: Pin,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub revision: Option<String>,
    pub channel: DependencyChannel,
    #[serde(flatten)]
    pub verdict: Verdict,
    /// Why the newer version that its channel is at is not offered, where
    /// timber could not read whether one since the pin holds a breaking
    /// change.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub not_offered: Option<String>,
}

/// Whether a declaration that could not be read is in the check's scope.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
#[serde(tag = "scope", rename_all = "snake_case")]
pub enum Scope {
    /// An address it gives names `repository`, `<owner>/<repo>`, which the
    /// binding names: it is in the scope.
    Bound { repository: String },
    /// Each address it gives parses, and none names a repository the
    /// binding names: it is outside the scope.
    Outside,
    /// It gives no address, or one that cannot be parsed: it is in the
    /// scope, since the check cannot show it holds nothing there.
    Unparsed,
}

/// One declaration that could not be read: its description, location and
/// why, the input it fetches where it gives one, its scope, and whether it
/// fails the check, being in its scope.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct UnreadCheck {
    pub description: String,
    pub location: String,
    pub reason: String,
    #[serde(flatten)]
    pub input: Option<Input>,
    #[serde(flatten)]
    pub scope: Scope,
    pub fails: bool,
}

/// How many pins were held, refused and unreached, how many declarations
/// are unread and fail the check, and how many dependencies have no
/// dependency channel.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize)]
pub struct Counts {
    pub held: usize,
    pub refused: usize,
    pub unreached: usize,
    pub unread: usize,
    pub no_channel: usize,
}

/// The check of one reading: each pin held to its channel, each
/// declaration that could not be read, and the counts.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct Check {
    pub state: RepositoryState,
    pub pins: Vec<PinCheck>,
    pub unread: Vec<UnreadCheck>,
    pub counts: Counts,
}

impl Check {
    /// Whether every pin held to a channel is held, none among them
    /// included, and no declaration in the check's scope is unread.
    pub fn passed(&self) -> bool {
        self.counts.refused == 0 && self.counts.unreached == 0 && self.counts.unread == 0
    }
}

/// The scope of `unread`: bound where an address it gives names a
/// repository whose `pkg:github/<owner>/<repo>` a `[[timber]]` or `[[git]]`
/// entry names, outright or by a prefix, as it would name the
/// repository's pins; unparsed where it gives no address, or one that
/// cannot be parsed; and outside otherwise.
fn scope(reading: &Reading, unread: &Unread) -> Scope {
    let Some(named) = unread.input.as_ref().and_then(Input::repositories) else {
        return Scope::Unparsed;
    };
    named
        .into_iter()
        .find(|(owner, repo)| {
            reading
                .config
                .dependency_channel(&Identity::github(owner, repo))
                .is_some()
        })
        .map_or(Scope::Outside, |(owner, repo)| Scope::Bound {
            repository: format!("{owner}/{repo}"),
        })
}

/// Each dependency of `reading` with its dependency channel, where it has
/// one.
fn with_channels(
    reading: &Reading,
) -> impl Iterator<Item = (&Dependency, Option<DependencyChannel>)> {
    reading
        .deps
        .dependencies
        .iter()
        .map(|d| (d, reading.config.dependency_channel(&d.identity)))
}

/// What the check asks of the channels of `reading`: a timber channel for
/// each known pin, and a branch for each commit a lock records. A pin that
/// gives nothing to ask about asks nothing, and a dependency with no
/// dependency channel is asked about by none.
pub fn asks(reading: &Reading) -> Vec<Asked> {
    let mut asks = Vec::new();
    for (dependency, channel) in with_channels(reading) {
        let Some(channel) = channel else { continue };
        for declaration in &dependency.declarations {
            let commit = match &channel {
                DependencyChannel::Timber { .. } if declaration.pin.version().is_some() => None,
                DependencyChannel::Git { .. } if declaration.revision.is_some() => {
                    declaration.revision.clone()
                }
                _ => continue,
            };
            asks.push(Asked {
                identity: dependency.identity.clone(),
                channel: channel.clone(),
                commit,
            });
        }
    }
    asks
}

/// The check of `reading` against what its channels answered.
pub fn judge(reading: &Reading, answers: &ChannelAnswers) -> Check {
    let mut pins = Vec::new();
    let mut counts = Counts::default();
    for (dependency, channel) in with_channels(reading) {
        let Some(channel) = channel else {
            counts.no_channel += 1;
            continue;
        };
        for declaration in &dependency.declarations {
            let verdict = verdict(dependency, declaration, &channel, answers);
            match verdict {
                Verdict::Held => counts.held += 1,
                Verdict::Refused(_) => counts.refused += 1,
                Verdict::Unreached(_) => counts.unreached += 1,
            }
            pins.push(PinCheck {
                identity: dependency.identity.clone(),
                label: declaration.label.clone(),
                location: declaration.location.clone(),
                pin: declaration.pin.clone(),
                revision: declaration.revision.clone(),
                channel: channel.clone(),
                verdict,
                not_offered: held_back(dependency, declaration, &channel, answers),
            });
        }
    }
    let unread = reading
        .deps
        .unread
        .iter()
        .map(|unread| {
            let scope = scope(reading, unread);
            UnreadCheck {
                description: unread.description.clone(),
                location: unread.location.clone(),
                reason: unread.reason.clone(),
                input: unread.input.clone(),
                fails: scope != Scope::Outside,
                scope,
            }
        })
        .collect::<Vec<_>>();
    counts.unread = unread.iter().filter(|unread| unread.fails).count();
    Check {
        state: reading.state.clone(),
        pins,
        unread,
        counts,
    }
}

/// Why the head of the timber channel `channel` is not offered to the pin
/// of `declaration`, as a scan says it.
fn held_back(
    dependency: &Dependency,
    declaration: &Declaration,
    channel: &DependencyChannel,
    answers: &ChannelAnswers,
) -> Option<String> {
    let ChannelAnswer::Held(held) = answers.answer(&dependency.identity, channel, None) else {
        return None;
    };
    not_offered(
        dependency.rules(),
        declaration.pin.version()?,
        held.head.as_deref()?,
        TIMBER,
        &held.breaking_unread,
    )
}

/// The name a pin's lines give the dependency: its declaration's label,
/// else its identity.
fn named(dependency: &Dependency, declaration: &Declaration) -> String {
    declaration
        .label
        .clone()
        .unwrap_or_else(|| dependency.identity.to_string())
}

fn verdict(
    dependency: &Dependency,
    declaration: &Declaration,
    channel: &DependencyChannel,
    answers: &ChannelAnswers,
) -> Verdict {
    let identity = &dependency.identity;
    let name = named(dependency, declaration);
    match channel {
        DependencyChannel::Timber {
            channel: channel_name,
            ..
        } => {
            let version = match &declaration.pin {
                Pin::Known(version) => version,
                Pin::Unknown(why) => {
                    return Verdict::Refused(format!(
                        "{name}'s pin is unknown, so {channel} cannot be asked whether it held it: {why}"
                    ))
                }
            };
            match answers.answer(identity, channel, None) {
                ChannelAnswer::Unreached(why) => Verdict::Unreached(why),
                ChannelAnswer::OnLine(_) => {
                    Verdict::Unreached(format!("{channel} answered for {identity} as a branch"))
                }
                ChannelAnswer::Held(held) => {
                    let rules = dependency.rules();
                    if held
                        .versions
                        .iter()
                        .any(|v| rules.order(version, v) == Order::Same)
                    {
                        Verdict::Held
                    } else {
                        let head = held.head.map_or_else(
                            || "it is empty".to_string(),
                            |head| format!("its head is {head}"),
                        );
                        Verdict::Refused(format!(
                            "{name}'s {channel_name} never held {version}; {head}"
                        ))
                    }
                }
            }
        }
        DependencyChannel::Git { branch } => {
            let Some(commit) = declaration.revision.as_deref() else {
                return Verdict::Refused(format!(
                    "{} records no commit of {name}, so the branch {branch} cannot be asked whether it holds it",
                    declaration.location
                ));
            };
            let repository = identity
                .github_repository()
                .map_or_else(|| identity.to_string(), |(o, n)| format!("{o}/{n}"));
            match answers.answer(identity, channel, Some(commit)) {
                ChannelAnswer::Unreached(why) => Verdict::Unreached(why),
                ChannelAnswer::Held(_) => Verdict::Unreached(format!(
                    "{channel} answered for {identity} as a timber channel"
                )),
                ChannelAnswer::OnLine(answer) if answer.on_line => Verdict::Held,
                ChannelAnswer::OnLine(answer) => Verdict::Refused(format!(
                    "{commit} is not on {repository} {branch}, whose head is {}",
                    answer.head
                )),
            }
        }
    }
}
