//! The branch lookup: a branch of a repository on GitHub as a dependency
//! channel, asked through `gh api` signed in as the asker and keeping no
//! credential. Its head is the commit GitHub names at the branch's ref,
//! `repos/<owner>/<name>/branches/<branch>`; a commit is on its line where
//! GitHub's comparison of the branch with it,
//! `repos/<owner>/<name>/compare/<branch>...<commit>`, finds the two
//! `identical` or the commit `behind`, and off it where it finds the commit
//! `ahead` or the two `diverged`. A comparison GitHub answers `Not Found`
//! once the branch was read names a commit GitHub does not know there, off
//! the line. GitHub is sent the owner, the name, the branch and the commits
//! asked about, and nothing else of the checkout.
//!
//! As the release lookup `branch`, it lists the head of each identity's
//! branch as its one release: at the head's commit in full, dated by the
//! commit's committer date, linked to the commit's page, its notes the
//! commit's message through the notes lookup `branch`, all read from the
//! one answer that names the head.

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

use headwater_core::seams::{Listed, Listing, NotesAnswer, Query, ReleaseLookup};
use headwater_core::Identity;
use serde_json::Value;

use crate::seams::{line, Ran, Run};

/// The lookup's name in what it answers.
pub const LOOKUP: &str = "branch";

/// The notes lookup's name: the head commit's message.
pub const NOTES: &str = "branch";

/// A branch's head as GitHub names it at the branch's ref: its commit in
/// full, and the commit's committer date and message where the answer
/// gives them.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Head {
    pub commit: String,
    pub date: Option<String>,
    pub message: Option<String>,
}

/// The branches of repositories on GitHub, asked through `run` from the
/// directory `dir`, which `gh` reads nothing of.
pub struct Branches<R: Run> {
    pub run: R,
    pub dir: PathBuf,
}

/// What `gh api` gave of a path: the JSON it printed, or GitHub's status
/// and the words of `gh` or GitHub.
enum Answered {
    Json(Value),
    Failed { not_found: bool, words: String },
}

impl<R: Run> Branches<R> {
    pub fn new(run: R, dir: &Path) -> Branches<R> {
        Branches {
            run,
            dir: dir.to_path_buf(),
        }
    }

    /// The head of `branch` of the repository `identity` names, or why it
    /// was not reached.
    pub fn head(&self, identity: &Identity, branch: &str) -> Result<Head, String> {
        let (owner, name) = repository(identity)?;
        let path = format!("repos/{owner}/{name}/branches/{branch}");
        match self.api(&path)? {
            Answered::Json(answer) => {
                let commit = answer["commit"]["sha"].as_str().ok_or_else(|| {
                    format!(
                        "GitHub's answer for the branch {branch} of {owner}/{name} names no commit"
                    )
                })?;
                let text = |field: &Value| field.as_str().map(str::to_string);
                Ok(Head {
                    commit: commit.to_string(),
                    date: text(&answer["commit"]["commit"]["committer"]["date"]),
                    message: text(&answer["commit"]["commit"]["message"]),
                })
            }
            Answered::Failed { words, .. } => Err(format!(
                "GitHub did not answer the branch {branch} of {owner}/{name}: {words}"
            )),
        }
    }

    /// Whether `commit` is on the line of `branch`, which [`Branches::head`]
    /// read: the branch's head or a commit the head descends from. GitHub
    /// knowing no such commit puts it off the line.
    pub fn on_line(&self, identity: &Identity, branch: &str, commit: &str) -> Result<bool, String> {
        let (owner, name) = repository(identity)?;
        if commit.is_empty() || !commit.bytes().all(|b| b.is_ascii_hexdigit()) {
            return Err(format!("{commit} is not a commit's hexadecimal name"));
        }
        let path = format!("repos/{owner}/{name}/compare/{branch}...{commit}");
        match self.api(&path)? {
            Answered::Json(answer) => match answer["status"].as_str() {
                Some("identical" | "behind") => Ok(true),
                Some("ahead" | "diverged") => Ok(false),
                other => Err(format!(
                    "GitHub compared {branch} of {owner}/{name} with {commit} and answered a status headwater does not read: {other:?}"
                )),
            },
            Answered::Failed {
                not_found: true, ..
            } => Ok(false),
            Answered::Failed { words, .. } => Err(format!(
                "GitHub did not compare {branch} of {owner}/{name} with {commit}: {words}"
            )),
        }
    }

    /// `gh api <path>`: its JSON, or what failed; why where `gh` never
    /// answered.
    fn api(&self, path: &str) -> Result<Answered, String> {
        let args = ["api", path];
        match self.run.run("gh", &args, &self.dir, &[]) {
            Ran::NotFound => Err("gh cannot be started: it is not on the asker's path".into()),
            Ran::Stopped(words) => Err(words),
            Ran::Ended {
                success: true,
                stdout,
                ..
            } => serde_json::from_slice(&stdout)
                .map(Answered::Json)
                .map_err(|e| format!("`{}` printed no JSON: {e}", line("gh", &args))),
            Ran::Ended {
                success: false,
                stdout,
                stderr,
            } => {
                // GitHub's error body, where it gave one, names its status.
                let body: Option<Value> = serde_json::from_slice(&stdout).ok();
                let not_found = body
                    .as_ref()
                    .and_then(|b| b["status"].as_str())
                    .is_some_and(|s| s == "404");
                let words = String::from_utf8_lossy(&stderr).trim().to_string();
                let words = if words.is_empty() {
                    body.as_ref()
                        .and_then(|b| b["message"].as_str())
                        .unwrap_or("gh failed and said nothing")
                        .to_string()
                } else {
                    words
                };
                Ok(Answered::Failed { not_found, words })
            }
        }
    }
}

/// The release lookup `branch`: the head of the branch the binding names
/// for each identity bound, as its one release.
pub struct BranchReleases<R: Run> {
    pub branches: Branches<R>,
    /// Each identity whose dependency channel is a branch, with the branch.
    pub bound: BTreeMap<Identity, String>,
}

impl<R: Run> ReleaseLookup for BranchReleases<R> {
    fn name(&self) -> &str {
        LOOKUP
    }

    fn list_releases(&self, queries: &[Query]) -> Vec<(Identity, Listing)> {
        queries
            .iter()
            .map(|query| {
                let identity = &query.identity;
                let listing = match self.bound.get(identity) {
                    None => {
                        Listing::Unreached(format!("the binding names no branch for {identity}"))
                    }
                    Some(branch) => match self.branches.head(identity, branch) {
                        Err(reason) => Listing::Unreached(reason),
                        Ok(head) => Listing::Listed(vec![listed(identity, branch, head)]),
                    },
                };
                (identity.clone(), listing)
            })
            .collect()
    }
}

/// The head of `branch` as a release: at its commit, dated by its
/// committer date, linked to its commit's page, never a prerelease or
/// withdrawn, its notes its message, or unread where the answer gave none.
fn listed(identity: &Identity, branch: &str, head: Head) -> Listed {
    let link = match identity.github_repository() {
        Some((owner, name)) => format!("https://github.com/{owner}/{name}/commit/{}", head.commit),
        None => String::new(),
    };
    let notes = match head.message {
        Some(message) if message.is_empty() => NotesAnswer::WroteNothing,
        Some(message) => NotesAnswer::Text(message),
        None => NotesAnswer::Unread(format!(
            "GitHub's answer for the branch {branch} of {identity} gives no message of its head"
        )),
    };
    Listed {
        tag: head.commit.clone(),
        version: head.commit,
        date: head.date,
        link,
        prerelease: Some(false),
        withdrawn: false,
        notes: Some((NOTES.to_string(), notes)),
        upstream_facts: BTreeMap::new(),
        breaking: vec![],
        breaking_unread: vec![],
    }
}

/// The owner and name of the repository on GitHub that `identity` names,
/// or why it names none.
fn repository(identity: &Identity) -> Result<(&str, &str), String> {
    identity.github_repository().ok_or_else(|| {
        format!("{identity} names no repository on GitHub, so no branch of it is asked")
    })
}
