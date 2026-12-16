//! `headwater check`'s judgement: each pin of each declaration of every
//! dependency that has a dependency channel, held to that channel. A timber
//! channel held a pin where its head, or a promotion of its chain, moved it
//! to the pin's version, by the dependency's version rules; a branch held
//! one where the commit the lock records is on its line. A pin that gives
//! nothing to ask about is refused, and one whose channel was not reached
//! is unreached; either fails the check. A dependency no entry names is
//! asked about by no channel and counted. A declaration that could not be
//! read is unread and fails the check where its description can declare a
//! dependency the binding names, by the Package URL types it can declare
//! and the `[[timber]]` and `[[git]]` entries, or where it is of no
//! description; any other is named and fails nothing.
//!
//! The judgement reaches no lookup and writes nothing: it reads one
//! reading and the answers its channels gave.

use serde::Serialize;

use crate::config::DependencyChannel;
use crate::declaration::{Declaration, Dependency, Pin, Unread};
use crate::identity::Identity;
use crate::reading::{self, Reading, RepositoryState};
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
}

/// One declaration that could not be read: its description, location and
/// why, and whether it fails the check, being in its scope.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct UnreadCheck {
    pub description: String,
    pub location: String,
    pub reason: String,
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

/// Whether `unread` is in the check's scope, and so fails it: its
/// description can declare a dependency of a type the binding names, or it
/// is of no description, so the check cannot show it outside its scope.
fn fails(reading: &Reading, unread: &Unread) -> bool {
    reading::types_of(&unread.description)
        .is_none_or(|types| reading.config.names_dependency_of(types))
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
            });
        }
    }
    let unread = reading
        .deps
        .unread
        .iter()
        .map(|unread| UnreadCheck {
            description: unread.description.clone(),
            location: unread.location.clone(),
            reason: unread.reason.clone(),
            fails: fails(reading, unread),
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
