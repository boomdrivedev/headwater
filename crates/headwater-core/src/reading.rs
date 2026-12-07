//! One reading of a repository state: the checkout as it stands,
//! committed or not, named by its commit and whether it holds changes,
//! read by the bound dependency descriptions and the tiers declaration.
//! A report is made from one reading, so it never mixes the declarations
//! of two repository states. Each description reads the files git
//! tracks. Reading writes nothing: files are read as plain files, and git
//! is asked only with `--no-optional-locks`, so it refreshes no index.

use std::path::{Path, PathBuf};
use std::process::Command;

use serde::Serialize;

use crate::config::{self, Config};
use crate::declaration::{Deps, Unread};
use crate::files::Files;
use crate::{actions, cargo, container, flake, golang, mise, npm, python, watch};

/// A dependency description: what it reads of the files the checkout
/// tracks, none where it recognises none.
pub type Description = fn(&Files) -> Option<Deps>;

/// Every dependency description headwater has, by its profile's name, in
/// the order a reading names them.
pub const DESCRIPTIONS: [(&str, Description); 9] = [
    (flake::PROFILE, flake::read),
    (npm::PROFILE, npm::read),
    (python::PROFILE, python::read),
    (cargo::PROFILE, cargo::read),
    (golang::PROFILE, golang::read),
    (mise::PROFILE, mise::read),
    (actions::PROFILE, actions::read),
    (container::PROFILE, container::read),
    (watch::PROFILE, watch::read),
];

/// The repository state a report is of: its commit and whether it holds
/// uncommitted changes, which every report names.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct RepositoryState {
    pub path: PathBuf,
    /// The commit checked out, where git names one.
    pub commit: Option<String>,
    /// Whether the checkout holds changes its commit does not.
    pub changes: bool,
}

/// Everything a scan derives from, made once, so a report never mixes the
/// declarations of two repository states.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Reading {
    pub state: RepositoryState,
    pub deps: Deps,
    pub config: Config,
    /// The dependency descriptions bound: those the binding names, or,
    /// where it names none, each that recognised a file the checkout
    /// tracks.
    pub descriptions: Vec<String>,
}

/// The reading of the checkout at `path`.
pub fn read_repository(path: &Path) -> Reading {
    let file = |name: &str| std::fs::read_to_string(path.join(name)).ok();
    let state = RepositoryState {
        path: path.to_path_buf(),
        commit: git(path, &["rev-parse", "HEAD"]),
        changes: git(path, &["status", "--porcelain", "--untracked-files=no"])
            .is_some_and(|s| !s.is_empty()),
    };
    let mut unread_config: Vec<Unread> = Vec::new();
    let config = match file(config::PATH).map(|text| Config::parse(&text)) {
        None => Config::default(),
        Some(Ok(config)) => config,
        Some(Err(error)) => {
            unread_config.push(Unread {
                description: "tiers declaration".to_string(),
                location: config::PATH.to_string(),
                reason: format!("{error}; read as no file, the default tier alone"),
            });
            Config::default()
        }
    };
    let named = config.binding.dependency_descriptions.as_ref();
    let mut descriptions = Vec::new();
    let mut parts = Vec::new();
    let files = Files::tracked(path);
    for (profile, read) in DESCRIPTIONS {
        if named.is_some_and(|named| !named.iter().any(|n| n == profile)) {
            continue;
        }
        let deps = read(&files);
        // A description the binding names reads the checkout whether or
        // not it finds a file; with none named, one that recognises none
        // is not bound.
        if named.is_some() || deps.is_some() {
            descriptions.push(profile.to_string());
        }
        parts.extend(deps);
    }
    parts.push(Deps {
        dependencies: vec![],
        unread: unread_config,
    });
    Reading {
        state,
        deps: Deps::merge(parts),
        config,
        descriptions,
    }
}

fn git(path: &Path, args: &[&str]) -> Option<String> {
    let out = Command::new("git")
        .arg("--no-optional-locks")
        .arg("-C")
        .arg(path)
        .args(args)
        .output()
        .ok()?;
    out.status
        .success()
        .then(|| String::from_utf8_lossy(&out.stdout).trim().to_string())
}
