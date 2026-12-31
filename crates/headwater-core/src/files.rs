//! The files a reading's dependency descriptions read: every path git
//! tracks in the checkout, and each file's bytes as they stand, committed
//! or not, so every description reads the same repository state and
//! writes nothing in it. git is asked once, with `--no-optional-locks`,
//! so it refreshes no index; a file git does not track, an ignored one
//! among them, is in no view. A view of a revision holds the files that
//! its commit does, read from git's objects alone: nothing is checked out
//! or fetched. Tests build a view from inline text.

use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::OnceLock;

/// The tracked paths of a checkout, each relative to its root and written
/// with `/`, and where their bytes come from.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Files {
    paths: BTreeSet<String>,
    source: Source,
}

#[derive(Clone, Debug, PartialEq, Eq)]
enum Source {
    /// Each file read from the checkout when a description asks for it.
    Checkout(PathBuf),
    /// Each file read from the blob that a commit gives it, when a
    /// description asks for it.
    Commit {
        root: PathBuf,
        /// Each path's blob; none of a submodule, which has no text.
        blobs: BTreeMap<String, Option<String>>,
        /// The first read that failed, naming its file.
        failed: OnceLock<String>,
    },
    /// Each file's text given outright.
    Inline(BTreeMap<String, String>),
}

impl Files {
    /// The files git tracks in the checkout at `root`: none where git names
    /// none, as outside a repository.
    pub fn tracked(root: &Path) -> Files {
        let listed = Command::new("git")
            .arg("--no-optional-locks")
            .arg("-C")
            .arg(root)
            .args(["ls-files", "-z"])
            .output()
            .ok()
            .filter(|out| out.status.success())
            .map(|out| out.stdout)
            .unwrap_or_default();
        let paths = listed
            .split(|b| *b == 0)
            .filter(|p| !p.is_empty())
            .map(|p| String::from_utf8_lossy(p).into_owned())
            .collect();
        Files {
            paths,
            source: Source::Checkout(root.to_path_buf()),
        }
    }

    /// The files of the commit that `revision` names in the clone of the
    /// checkout at `root`, those of the same folder where `root` is one of
    /// its repository, and that commit; or why git cannot give them.
    pub fn at(root: &Path, revision: &str) -> Result<(Files, String), String> {
        if revision.starts_with('-') {
            return Err(format!(
                "`{revision}` begins with `-`, and no revision does"
            ));
        }
        let named = format!("{revision}^{{commit}}");
        let commit = objects(root, &["rev-parse", "--verify", &named])
            .map_err(|why| format!("git finds no commit `{revision}`: {why}"))?;
        let commit = String::from_utf8_lossy(&commit).trim().to_string();
        let listed = objects(root, &["ls-tree", "-r", "-z", &commit])
            .map_err(|why| format!("git cannot list the files of {commit}: {why}"))?;
        // Each entry is `<mode> <type> <object>`, a tab and the path.
        let blobs: BTreeMap<String, Option<String>> = listed
            .split(|b| *b == 0)
            .filter_map(|entry| {
                let entry = String::from_utf8_lossy(entry);
                let (what, path) = entry.split_once('\t')?;
                let mut what = what.split(' ').skip(1);
                let blob = (what.next()? == "blob").then_some(what.next()?);
                Some((path.to_string(), blob.map(str::to_string)))
            })
            .collect();
        let files = Files {
            paths: blobs.keys().cloned().collect(),
            source: Source::Commit {
                root: root.to_path_buf(),
                blobs,
                failed: OnceLock::new(),
            },
        };
        Ok((files, commit))
    }

    /// The first file of a commit that git could not give when it was asked
    /// for, with why; `text` gives none for it, as for one that is not
    /// there, so a reader of a commit asks this before it trusts what it
    /// read. None of any other view.
    pub fn failed(&self) -> Option<&str> {
        match &self.source {
            Source::Commit { failed, .. } => failed.get().map(String::as_str),
            Source::Checkout(_) | Source::Inline(_) => None,
        }
    }

    /// A view of the files given, each path with its text.
    pub fn inline<'a>(files: impl IntoIterator<Item = (&'a str, &'a str)>) -> Files {
        let files: BTreeMap<String, String> = files
            .into_iter()
            .map(|(path, text)| (path.to_string(), text.to_string()))
            .collect();
        Files {
            paths: files.keys().cloned().collect(),
            source: Source::Inline(files),
        }
    }

    /// Every tracked path, in order.
    pub fn paths(&self) -> impl Iterator<Item = &str> {
        self.paths.iter().map(String::as_str)
    }

    /// Whether `path` is tracked.
    pub fn holds(&self, path: &str) -> bool {
        self.paths.contains(path)
    }

    /// The text of a tracked file as it stands; none where it is not
    /// tracked or cannot be read, as a tracked file removed since its
    /// commit. Bytes that are not UTF-8 are read as the replacement
    /// character, so a parser refuses them.
    pub fn text(&self, path: &str) -> Option<String> {
        if !self.holds(path) {
            return None;
        }
        match &self.source {
            Source::Inline(files) => files.get(path).cloned(),
            Source::Checkout(root) => std::fs::read(root.join(path))
                .ok()
                .map(|bytes| String::from_utf8_lossy(&bytes).into_owned()),
            Source::Commit {
                root,
                blobs,
                failed,
            } => match objects(root, &["cat-file", "blob", blobs.get(path)?.as_deref()?]) {
                Ok(bytes) => Some(String::from_utf8_lossy(&bytes).into_owned()),
                Err(why) => {
                    failed.get_or_init(|| format!("{path}: {why}"));
                    None
                }
            },
        }
    }

    /// Every tracked path whose file name is `name`, in order.
    pub fn named<'a>(&'a self, name: &'a str) -> impl Iterator<Item = &'a str> + 'a {
        self.paths().filter(move |path| file_name(path) == name)
    }

    /// The first of `names` that stands, tracked, in the directory `dir`
    /// or the nearest one above it: a lockfile beside a manifest.
    pub fn nearest(&self, dir: &str, names: &[&str]) -> Option<String> {
        let mut at = Some(dir);
        while let Some(dir) = at {
            if let Some(found) = names
                .iter()
                .map(|name| join(dir, name))
                .find(|path| self.holds(path))
            {
                return Some(found);
            }
            at = (!dir.is_empty()).then(|| parent(dir));
        }
        None
    }
}

/// What git prints for `args` in the checkout at `root`, asked of the
/// objects that the clone holds: a partial clone fetches none it lacks.
fn objects(root: &Path, args: &[&str]) -> Result<Vec<u8>, String> {
    let out = Command::new("git")
        .env("GIT_NO_LAZY_FETCH", "1")
        .arg("--no-optional-locks")
        .arg("-C")
        .arg(root)
        .args(args)
        .output()
        .map_err(|error| format!("git does not run: {error}"))?;
    if out.status.success() {
        Ok(out.stdout)
    } else {
        Err(String::from_utf8_lossy(&out.stderr).trim().to_string())
    }
}

/// The last segment of a path.
pub fn file_name(path: &str) -> &str {
    path.rsplit_once('/').map_or(path, |(_, name)| name)
}

/// The directory a path stands in, the empty string for the root.
pub fn parent(path: &str) -> &str {
    path.rsplit_once('/').map_or("", |(dir, _)| dir)
}

/// `name` in the directory `dir`.
pub fn join(dir: &str, name: &str) -> String {
    if dir.is_empty() {
        name.to_string()
    } else {
        format!("{dir}/{name}")
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_nearest_lockfile_stands_beside_or_above() {
        let files = Files::inline([
            ("package-lock.json", "{}"),
            ("apps/web/package.json", "{}"),
            ("apps/api/yarn.lock", ""),
        ]);
        let locks = ["package-lock.json", "yarn.lock"];
        assert_eq!(
            files.nearest("apps/web", &locks).as_deref(),
            Some("package-lock.json")
        );
        assert_eq!(
            files.nearest("apps/api", &locks).as_deref(),
            Some("apps/api/yarn.lock")
        );
        assert_eq!(files.nearest("", &["Cargo.lock"]), None);
        assert_eq!(
            files.named("package.json").collect::<Vec<_>>(),
            vec!["apps/web/package.json"]
        );
    }

    /// Runs git in `dir`, and gives what it prints.
    fn git(dir: &Path, args: &[&str]) -> String {
        let out = Command::new("git")
            .arg("-C")
            .arg(dir)
            .args(["-c", "user.name=t", "-c", "user.email=t@example.invalid"])
            .args(["-c", "commit.gpgsign=false"])
            .args(args)
            .output()
            .unwrap();
        assert!(out.status.success(), "git {args:?}");
        String::from_utf8(out.stdout).unwrap().trim().to_string()
    }

    /// A repository whose one commit holds `go.mod` and `tools/go.mod`.
    fn committed() -> tempfile::TempDir {
        let dir = tempfile::tempdir().unwrap();
        git(dir.path(), &["init", "-q", "-b", "main"]);
        std::fs::create_dir(dir.path().join("tools")).unwrap();
        std::fs::write(dir.path().join("go.mod"), "module root\n").unwrap();
        std::fs::write(dir.path().join("tools/go.mod"), "module tools\n").unwrap();
        git(dir.path(), &["add", "."]);
        git(dir.path(), &["commit", "-q", "-m", "fixture"]);
        dir
    }

    #[test]
    fn revision_files_are_the_commits_and_not_the_checkouts() {
        let dir = committed();
        std::fs::write(dir.path().join("go.mod"), "module changed\n").unwrap();
        std::fs::write(dir.path().join("new.mod"), "").unwrap();
        git(dir.path(), &["add", "new.mod"]);
        let (files, commit) = Files::at(dir.path(), "main").unwrap();
        assert_eq!(commit, git(dir.path(), &["rev-parse", "HEAD"]));
        assert_eq!(
            files.paths().collect::<Vec<_>>(),
            vec!["go.mod", "tools/go.mod"]
        );
        assert_eq!(files.text("go.mod").as_deref(), Some("module root\n"));
        assert_eq!(files.text("new.mod"), None);
        assert_eq!(files.failed(), None);
    }

    #[test]
    fn revision_files_of_a_folder_have_its_paths() {
        let dir = committed();
        let (files, _) = Files::at(&dir.path().join("tools"), "HEAD").unwrap();
        assert_eq!(files.paths().collect::<Vec<_>>(), vec!["go.mod"]);
        assert_eq!(files.text("go.mod").as_deref(), Some("module tools\n"));
    }

    #[test]
    fn revision_unknown_is_an_error_naming_it() {
        let why = Files::at(committed().path(), "no-such-branch").unwrap_err();
        assert!(why.contains("no-such-branch"), "{why}");
    }

    #[test]
    fn revision_that_looks_like_a_flag_is_refused() {
        let why = Files::at(committed().path(), "--all").unwrap_err();
        assert!(why.contains("`--all` begins with `-`"), "{why}");
    }

    #[test]
    fn revision_with_a_missing_object_names_the_file() {
        let dir = committed();
        let blob = git(dir.path(), &["rev-parse", "HEAD:go.mod"]);
        let loose = format!(".git/objects/{}/{}", &blob[..2], &blob[2..]);
        std::fs::remove_file(dir.path().join(loose)).unwrap();
        let (files, _) = Files::at(dir.path(), "HEAD").unwrap();
        assert_eq!(files.failed(), None);
        assert_eq!(files.text("go.mod"), None);
        assert!(files.text("tools/go.mod").is_some());
        let why = files.failed().unwrap();
        assert!(why.starts_with("go.mod: "), "{why}");
    }
}
