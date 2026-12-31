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
//! Against a base, what a revision of the clone held, a pin that the base
//! holds at the same version is given with its verdict and fails nothing,
//! save where the change moves its dependency to another channel or takes
//! it out of the settings; one that is new or that moved is held as ever.
//!
//! A bolt's channel, `alpha/<name>`, that the settings name fails the check
//! of a change that lands on the default branch, and is named in any other;
//! where the branch is not given, the check says that it did not judge it.
//!
//! The judgement reaches no lookup and writes nothing: it reads one
//! reading and the answers its channels gave.

use serde::Serialize;

use crate::breaking_changes::not_offered;
use crate::config::{self, Config, DependencyChannel};
use crate::declaration::{Declaration, Dependency, Input, Pin, Unread};
use crate::identity::Identity;
use crate::reading::{Base, BaseSettings, Onto, Reading, RepositoryState, DESCRIPTIONS, TIMBER};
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
    /// How it stands to the base, where the check has one.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub base: Option<PinBase>,
}

impl PinCheck {
    /// Whether it fails the check: its channel is not shown to have held
    /// it, and no base holds it.
    pub fn fails(&self) -> bool {
        self.base
            .as_ref()
            .map_or(self.verdict != Verdict::Held, |base| base.fails)
    }
}

/// How a pin stands to the base.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum PinState {
    /// The base holds no such pin, or the change of its dependency's
    /// channel makes it one to judge anew.
    New,
    /// The base holds it at another version.
    Moved,
    /// The base holds it at the same version.
    HeldByBase,
}

/// The pin of the base that one moved from.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct PinFrom {
    pub pin: Pin,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub revision: Option<String>,
}

/// The channel that the base's settings name for a dependency, and the one
/// that the checkout's do, none where the change takes it out of them.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct SettingsChange {
    pub from: DependencyChannel,
    pub to: Option<DependencyChannel>,
}

/// How a pin stands to the base: its state, what it moved from, the change
/// of the settings that it is judged anew for, and whether it fails the
/// check.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct PinBase {
    pub state: PinState,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub from: Option<PinFrom>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub settings: Option<SettingsChange>,
    pub fails: bool,
}

/// A dependency of the checkout whose channel the change moves or takes
/// out.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct ChannelChange {
    pub identity: Identity,
    #[serde(flatten)]
    pub change: SettingsChange,
}

/// A declaration of the base, in the check's scope, that did not parse, so
/// that no pin is compared with what it may hold.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct BaseUnread {
    pub location: String,
    pub reason: String,
}

/// The base of a check: the revision named and its commit, what the change
/// does to the settings, and what of the base did not parse.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct BaseCheck {
    pub revision: String,
    pub commit: String,
    pub channels: Vec<ChannelChange>,
    /// The dependency descriptions that the change takes out, which the
    /// check reads all the same.
    pub descriptions: Vec<String>,
    /// Why the base's settings are refused, where they are: every pin is
    /// then new.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub settings_unread: Option<String>,
    pub unread: Vec<BaseUnread>,
}

/// A bolt's channel that the checkout's settings name, and the identities
/// and prefixes that they name it for.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct BoltChannel {
    pub channel: String,
    pub of: Vec<String>,
}

/// The bolts' channels that the settings name, and the branch that the
/// change lands on, none where the check was not given it and judged
/// nothing; and whether they fail the check, landing on the default branch.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct BoltChannels {
    pub named: Vec<BoltChannel>,
    pub onto: Option<Onto>,
    pub fails: bool,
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
/// dependency channel; and, against a base, how many of the pins refused or
/// unreached it holds.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize)]
pub struct Counts {
    pub held: usize,
    pub refused: usize,
    pub unreached: usize,
    pub unread: usize,
    pub no_channel: usize,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub held_by_base: Option<usize>,
}

/// The check of one reading: its base where it has one, each pin held to its channel, each
/// declaration that could not be read, and the counts.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct Check {
    pub state: RepositoryState,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub base: Option<BaseCheck>,
    /// The bolts' channels that the settings name, where they name any.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub bolt_channels: Option<BoltChannels>,
    pub pins: Vec<PinCheck>,
    pub unread: Vec<UnreadCheck>,
    pub counts: Counts,
}

impl Check {
    /// Whether every pin held to a channel is held by it or by the base,
    /// none among them included, no declaration in the check's scope is
    /// unread, and no bolt's channel is on its way to the default branch.
    pub fn passed(&self) -> bool {
        self.counts.unread == 0
            && !self.pins.iter().any(PinCheck::fails)
            && !self.bolt_channels.as_ref().is_some_and(|bolts| bolts.fails)
    }

    /// The check of a change that lands on the branch that `onto` gives.
    pub fn landing(mut self, onto: Onto) -> Check {
        if let Some(bolts) = &mut self.bolt_channels {
            bolts.fails = onto.branch == onto.default_branch;
            bolts.onto = Some(onto);
        }
        self
    }
}

/// The scope of `unread` under `config`: bound where an address it gives names a
/// repository whose `pkg:github/<owner>/<repo>` a `[[timber]]` or `[[git]]`
/// entry names, outright or by a prefix, as it would name the
/// repository's pins; unparsed where it gives no address, or one that
/// cannot be parsed; and outside otherwise.
fn scope(config: &Config, unread: &Unread) -> Scope {
    let Some(named) = unread.input.as_ref().and_then(Input::repositories) else {
        return Scope::Unparsed;
    };
    named
        .into_iter()
        .find(|(owner, repo)| {
            config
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
    judged(reading, None, answers)
}

/// The check of `reading` against what its channels answered, in which a
/// pin that `base` holds at the same version fails nothing.
pub fn judge_with_base(reading: &Reading, base: &Base, answers: &ChannelAnswers) -> Check {
    judged(reading, Some(base), answers)
}

fn judged(reading: &Reading, base: Option<&Base>, answers: &ChannelAnswers) -> Check {
    let mut pins = Vec::new();
    let mut channels = Vec::new();
    let mut counts = Counts {
        held_by_base: base.map(|_| 0),
        ..Counts::default()
    };
    for (dependency, channel) in with_channels(reading) {
        let Some(channel) = channel else {
            counts.no_channel += 1;
            continue;
        };
        let change = base.and_then(|base| settings_change(reading, base, &dependency.identity));
        let mut stands = base.map(|base| stand(dependency, &channel, base).into_iter());
        for declaration in &dependency.declarations {
            let mut verdict = verdict(dependency, declaration, &channel, answers);
            // A producer that leaves the settings leaves with its pins.
            if let (
                Verdict::Refused(why) | Verdict::Unreached(why),
                Some(SettingsChange { to: None, .. }),
            ) = (&mut verdict, &change)
            {
                why.push_str(&format!(
                    "; move or take out the pin first, then its entry in {}",
                    config::PATH
                ));
            }
            match verdict {
                Verdict::Held => counts.held += 1,
                Verdict::Refused(_) => counts.refused += 1,
                Verdict::Unreached(_) => counts.unreached += 1,
            }
            let stand = stands.as_mut().and_then(Iterator::next);
            let base = stand.map(|stand| pin_base(stand, change.as_ref(), &verdict));
            if let (Some(held), Some(base)) = (&mut counts.held_by_base, &base) {
                if base.state == PinState::HeldByBase && verdict != Verdict::Held {
                    *held += 1;
                }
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
                base,
            });
        }
        channels.extend(change.map(|change| ChannelChange {
            identity: dependency.identity.clone(),
            change,
        }));
    }
    let unread = reading
        .deps
        .unread
        .iter()
        .map(|unread| {
            let scope = scope(&reading.config, unread);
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
        base: base.map(|base| base_check(reading, base, channels)),
        bolt_channels: bolt_channels(&reading.config),
        pins,
        unread,
        counts,
    }
}

/// The bolts' channels that `config` names, none where it names none, not
/// judged.
fn bolt_channels(config: &Config) -> Option<BoltChannels> {
    let named: Vec<BoltChannel> = config
        .bolt_channels()
        .into_iter()
        .map(|(channel, of)| BoltChannel {
            channel: channel.to_string(),
            of: of.into_iter().map(str::to_string).collect(),
        })
        .collect();
    (!named.is_empty()).then_some(BoltChannels {
        named,
        onto: None,
        fails: false,
    })
}

/// The change of the channel of `identity` from the base's settings to the
/// checkout's own; none where the base's name none, or the same one.
fn settings_change(reading: &Reading, base: &Base, identity: &Identity) -> Option<SettingsChange> {
    let BaseSettings::Read(settings) = &base.settings else {
        return None;
    };
    let from = settings.dependency_channel(identity)?;
    let to = reading.config.own_dependency_channel(identity);
    (to.as_ref() != Some(&from)).then_some(SettingsChange { from, to })
}

/// A pin matched with the base's.
#[derive(Clone, Debug)]
enum Stand {
    New,
    Moved(PinFrom),
    Held,
}

/// Whether two declarations of one dependency are at the same version, as
/// its channel is asked: the versions alike by the dependency's version
/// rules, or the commits that their locks record alike for a branch. Where
/// either gives none, the two must say the same.
fn same_version(
    dependency: &Dependency,
    channel: &DependencyChannel,
    a: &Declaration,
    b: &Declaration,
) -> bool {
    let alike = match channel {
        DependencyChannel::Timber { .. } => a
            .pin
            .version()
            .zip(b.pin.version())
            .map(|(a, b)| dependency.rules().order(a, b) == Order::Same),
        DependencyChannel::Git { .. } => a
            .revision
            .as_ref()
            .zip(b.revision.as_ref())
            .map(|(a, b)| a == b),
    };
    alike.unwrap_or_else(|| a.says == b.says && a.pin == b.pin && a.revision == b.revision)
}

/// How each declaration of `dependency`, in order, stands to the base's,
/// each of which stands for one: the one at its own location where the two
/// are at the same version, else one at the same version anywhere, else the
/// one at its location, which it moved from. Each is new where the base's
/// settings are refused.
fn stand(dependency: &Dependency, channel: &DependencyChannel, base: &Base) -> Vec<Stand> {
    let mut left: Vec<&Declaration> = match base.settings {
        BaseSettings::Refused(_) => Vec::new(),
        BaseSettings::None | BaseSettings::Read(_) => base
            .deps
            .dependencies
            .iter()
            .filter(|held| held.identity == dependency.identity)
            .flat_map(|held| &held.declarations)
            .collect(),
    };
    let mut take = |wanted: &dyn Fn(&Declaration) -> bool| {
        let at = left.iter().position(|held| wanted(held))?;
        Some(left.remove(at))
    };
    let pins = &dependency.declarations;
    let mut stands = vec![Stand::New; pins.len()];
    for anywhere in [false, true] {
        for (pin, stand) in pins.iter().zip(&mut stands) {
            let held = |held: &Declaration| {
                (anywhere || held.location == pin.location)
                    && same_version(dependency, channel, pin, held)
            };
            if matches!(stand, Stand::New) && take(&held).is_some() {
                *stand = Stand::Held;
            }
        }
    }
    for (pin, stand) in pins.iter().zip(&mut stands) {
        if matches!(stand, Stand::New) {
            if let Some(from) = take(&|held| held.location == pin.location) {
                *stand = Stand::Moved(PinFrom {
                    pin: from.pin.clone(),
                    revision: from.revision.clone(),
                });
            }
        }
    }
    stands
}

/// How a pin that stands as `stand` is given, where its dependency's
/// channel changes by `change`: one that the base holds is then new. The
/// change is named beside each pin that the base had, and beside each pin
/// of a dependency taken out, which is held to a channel for it alone.
fn pin_base(stand: Stand, change: Option<&SettingsChange>, verdict: &Verdict) -> PinBase {
    let settings = change
        .filter(|change| !matches!(stand, Stand::New) || change.to.is_none())
        .cloned();
    let (state, from) = match stand {
        Stand::Held if change.is_none() => (PinState::HeldByBase, None),
        Stand::Held | Stand::New => (PinState::New, None),
        Stand::Moved(from) => (PinState::Moved, Some(from)),
    };
    PinBase {
        state,
        from,
        settings,
        fails: state != PinState::HeldByBase && *verdict != Verdict::Held,
    }
}

/// The base of the check of `reading`, whose dependencies' channels change
/// by `channels`.
fn base_check(reading: &Reading, base: &Base, channels: Vec<ChannelChange>) -> BaseCheck {
    let settings_unread = match &base.settings {
        BaseSettings::Refused(why) => Some(why.clone()),
        BaseSettings::None | BaseSettings::Read(_) => None,
    };
    BaseCheck {
        revision: base.revision.clone(),
        commit: base.commit.clone(),
        channels,
        descriptions: descriptions_out(reading, base),
        settings_unread,
        unread: base
            .deps
            .unread
            .iter()
            .filter(|unread| scope(&reading.config, unread) != Scope::Outside)
            .map(|unread| BaseUnread {
                location: unread.location.clone(),
                reason: unread.reason.clone(),
            })
            .collect(),
    }
}

/// The dependency descriptions that the base's settings bind and the
/// checkout's own do not: of settings that name none, each that recognises
/// a file of either side.
fn descriptions_out(reading: &Reading, base: &Base) -> Vec<String> {
    let BaseSettings::Read(settings) = &base.settings else {
        return Vec::new();
    };
    let Some(own) = reading.config.own_descriptions() else {
        return Vec::new();
    };
    let held = |names: &[String], name: &str| names.iter().any(|n| n == name);
    DESCRIPTIONS
        .iter()
        .map(|(name, _)| *name)
        .filter(|name| match &settings.binding.dependency_descriptions {
            Some(named) => held(named, name),
            None => held(&base.descriptions, name) || held(&reading.descriptions, name),
        })
        .filter(|name| !held(own, name))
        .map(str::to_string)
        .collect()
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

/// The repository on GitHub that `identity` names, else the identity.
fn repository_of(identity: &Identity) -> String {
    identity.github_repository().map_or_else(
        || identity.to_string(),
        |(owner, name)| format!("{owner}/{name}"),
    )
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
            component,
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
                        Verdict::Refused(match held.head {
                            Some(head) => format!(
                                "{name}'s {channel_name} never held {version}; its head is {head}"
                            ),
                            None => {
                                let of = component.as_ref().map_or_else(String::new, |component| {
                                    format!(" of {component}")
                                });
                                format!(
                                    "not yet: {} has released nothing on {channel_name}{of}; the pin {version} cannot have come from it",
                                    repository_of(identity)
                                )
                            }
                        })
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
            let repository = repository_of(identity);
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
