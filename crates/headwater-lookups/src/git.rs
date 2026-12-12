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

use std::path::{Path, PathBuf};

use headwater_core::Identity;
use serde_json::Value;

use crate::seams::{line, Ran, Run};

/// The lookup's name in what it answers.
pub const LOOKUP: &str = "branch";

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

    /// The commit at `branch` of the repository `identity` names, or why
    /// it was not reached.
    pub fn head(&self, identity: &Identity, branch: &str) -> Result<String, String> {
        let (owner, name) = repository(identity)?;
        let path = format!("repos/{owner}/{name}/branches/{branch}");
        match self.api(&path)? {
            Answered::Json(answer) => answer["commit"]["sha"]
                .as_str()
                .map(str::to_string)
                .ok_or_else(|| {
                    format!(
                        "GitHub's answer for the branch {branch} of {owner}/{name} names no commit"
                    )
                }),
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

/// The owner and name of the repository on GitHub that `identity` names,
/// or why it names none.
fn repository(identity: &Identity) -> Result<(&str, &str), String> {
    identity.github_repository().ok_or_else(|| {
        format!("{identity} names no repository on GitHub, so no branch of it is asked")
    })
}
