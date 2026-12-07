//! The files a reading's dependency descriptions read: every path git
//! tracks in the checkout, and each file's bytes as they stand, committed
//! or not, so every description reads the same repository state and
//! writes nothing in it. git is asked once, with `--no-optional-locks`,
//! so it refreshes no index; a file git does not track, an ignored one
//! among them, is in no view. Tests build a view from inline text.

use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};
use std::process::Command;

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
}
