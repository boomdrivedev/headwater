//! The dependency channels of a run, each asked once: a timber channel
//! through the timber lookup, which answers every version it held and its
//! head, and a branch through the branch lookup, which answers its head and
//! then each distinct commit asked of it. Two pins of one channel share
//! its one answer.

use std::collections::{BTreeMap, BTreeSet};

use headwater_core::config::DependencyChannel;
use headwater_core::seams::{BranchAnswer, ChannelAnswered, ChannelAnswers};
use headwater_core::Identity;

use crate::git::Branches;
use crate::seams::Run;
use crate::timber::{ask_chain, Bound, StatusSource};

/// One pin to ask about: the dependency's identity, its channel, and the
/// commit its lock records, which a branch is asked about. A pin asked
/// with no commit asks its channel's head alone.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Ask {
    pub identity: Identity,
    pub channel: DependencyChannel,
    pub commit: Option<String>,
}

/// The lookups a dependency channel is asked through.
pub struct Channels<S: StatusSource, R: Run> {
    pub timber: S,
    pub branches: Branches<R>,
}

impl<S: StatusSource, R: Run> Channels<S, R> {
    /// Each distinct channel of `asks` asked once, and each distinct commit
    /// of a branch once, once its head was read.
    pub fn ask(&self, asks: &[Ask]) -> ChannelAnswers {
        let mut commits: BTreeMap<(Identity, DependencyChannel), BTreeSet<&str>> = BTreeMap::new();
        for ask in asks {
            let asked = commits
                .entry((ask.identity.clone(), ask.channel.clone()))
                .or_default();
            asked.extend(ask.commit.as_deref());
        }
        let channels = commits
            .into_iter()
            .map(|((identity, channel), commits)| {
                let answered = self.one(&identity, &channel, &commits);
                ((identity, channel), answered)
            })
            .collect();
        ChannelAnswers { channels }
    }

    fn one(
        &self,
        identity: &Identity,
        channel: &DependencyChannel,
        commits: &BTreeSet<&str>,
    ) -> Result<ChannelAnswered, String> {
        match channel {
            DependencyChannel::Timber { channel, component } => {
                let bound = Bound {
                    identity: identity.clone(),
                    channel: channel.clone(),
                    component: component.clone(),
                };
                ask_chain(&self.timber, &bound).map(ChannelAnswered::Timber)
            }
            DependencyChannel::Git { branch } => {
                let head = self.branches.head(identity, branch)?;
                let commits = commits
                    .iter()
                    .map(|commit| {
                        let on_line = if *commit == head {
                            Ok(true)
                        } else {
                            self.branches.on_line(identity, branch, commit)
                        };
                        ((*commit).to_string(), on_line)
                    })
                    .collect();
                Ok(ChannelAnswered::Branch(BranchAnswer { head, commits }))
            }
        }
    }
}
