//! The dependency channels of a run, each asked once: a timber channel
//! through the timber lookup, which answers its head, its moves, every
//! version it held and the notes of its component's versions, or that it held
//! none, where nothing has moved it and the producer's policy declares it;
//! and a branch through the branch lookup, which answers its head and
//! then each distinct commit asked of it. Two pins of one channel share
//! its one answer.

use std::collections::{BTreeMap, BTreeSet};

use headwater_core::check::Asked;
use headwater_core::config::DependencyChannel;
use headwater_core::seams::{BranchAnswer, ChannelAnswered, ChannelAnswers, ChannelHeld};
use headwater_core::Identity;

use crate::git::Branches;
use crate::policy;
use crate::seams::Run;
use crate::timber::{ask_channel, Bound, Channel, VersionsSource};

/// The lookups a dependency channel is asked through, and the drive that
/// timber is asked about, or why none was taken, with which each timber
/// channel is unreached.
pub struct Channels<S: VersionsSource, R: Run> {
    pub timber: S,
    pub drive: Result<String, String>,
    pub branches: Branches<R>,
}

impl<S: VersionsSource, R: Run> Channels<S, R> {
    /// Each distinct channel of `asks` asked once, and each distinct commit
    /// of a branch once, once its head was read. A pin asked with no commit
    /// asks its channel's head alone.
    pub fn ask(&self, asks: &[Asked]) -> ChannelAnswers {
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
                let held = match ask_channel(&self.timber, &self.drive, &bound)? {
                    Channel::Held(held) => held,
                    // One that the producer's policy declares has held
                    // nothing yet; any other name is one to check.
                    Channel::Unplaced(words) => {
                        let Branches { run, dir } = &self.branches;
                        policy::declares(run, dir, identity, component.as_deref(), channel)
                            .map_err(|why| format!("{words}; {why}"))?;
                        ChannelHeld::default()
                    }
                };
                Ok(ChannelAnswered::Timber(held))
            }
            DependencyChannel::Git { branch } => {
                let head = self.branches.head(identity, branch)?.commit;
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
