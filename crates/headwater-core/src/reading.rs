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

use crate::config::{self, Config, DependencyChannel};
use crate::declaration::{Dependency, Deps, Pin, Unread};
use crate::files::Files;
use crate::version::Rules;
use crate::{actions, cargo, container, devenv, flake, golang, mise, npm, python, watch};

/// A dependency description: what it reads of the files the checkout
/// tracks, none where it recognises none.
pub type Description = fn(&Files) -> Option<Deps>;

/// The Package URL types of the identities a dependency description can
/// declare: these alone, or every type.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Types {
    Of(&'static [&'static str]),
    Every,
}

impl Types {
    /// Whether it holds the Package URL type `kind`, as `github`.
    pub fn holds(&self, kind: &str) -> bool {
        match self {
            Types::Of(types) => types.contains(&kind),
            Types::Every => true,
        }
    }
}

/// Every dependency description headwater has, by its profile's name, with
/// the Package URL types of the identities it can declare, in the order a
/// reading names them.
pub const DESCRIPTIONS: [(&str, Types, Description); 10] = [
    (flake::PROFILE, flake::TYPES, flake::read),
    (devenv::PROFILE, devenv::TYPES, devenv::read),
    (npm::PROFILE, npm::TYPES, npm::read),
    (python::PROFILE, python::TYPES, python::read),
    (cargo::PROFILE, cargo::TYPES, cargo::read),
    (golang::PROFILE, golang::TYPES, golang::read),
    (mise::PROFILE, mise::TYPES, mise::read),
    (actions::PROFILE, actions::TYPES, actions::read),
    (container::PROFILE, container::TYPES, container::read),
    (watch::PROFILE, watch::TYPES, watch::read),
];

/// The Package URL types the description of the profile's name `profile`
/// can declare; none where no description is so named.
pub fn types_of(profile: &str) -> Option<Types> {
    DESCRIPTIONS
        .iter()
        .find(|(name, _, _)| *name == profile)
        .map(|(_, types, _)| *types)
}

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

impl Reading {
    /// Whether `dependency`'s dependency channel is a branch: a `[[git]]`
    /// entry names it.
    pub fn on_branch(&self, dependency: &Dependency) -> bool {
        matches!(
            self.config.dependency_channel(&dependency.identity),
            Some(DependencyChannel::Git { .. })
        )
    }

    /// `dependency`'s pin under the binding: the commit its locks record
    /// where its dependency channel is a branch, and otherwise the oldest
    /// of its declarations' pins.
    pub fn pin(&self, dependency: &Dependency) -> Pin {
        if self.on_branch(dependency) {
            dependency.commit()
        } else {
            dependency.pin()
        }
    }

    /// `dependency`'s version rules under the binding: none on a branch,
    /// under which two commits are the same where spelled alike and
    /// undecided otherwise, and otherwise its ecosystem's.
    pub fn rules(&self, dependency: &Dependency) -> Rules {
        if self.on_branch(dependency) {
            Rules::None
        } else {
            dependency.rules()
        }
    }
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
    for (profile, _, read) in DESCRIPTIONS {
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

/// Why a checkout in no git repository has no held state.
pub const NO_GIT_DIRECTORY: &str = "the checkout has no git directory";

/// Why a clone with no `origin` remote has no held state.
pub const NO_ORIGIN: &str = "the clone names no `origin`";

/// The repository of the drive the checkout at `checkout` is a clone of:
/// the owner and the name in the address of its clone's `origin` remote,
/// the last two parts of the address's path without `.git`, lowercased,
/// so every checkout of it on every host of the drive names it alike:
/// `git@github.com:BoomdriveDev/headwater.git`,
/// `https://github.com/boomdrivedev/headwater` and
/// `ssh://git@github.com/boomdrivedev/headwater.git` are each
/// `boomdrivedev/headwater`. git is asked with `--no-optional-locks`, so it
/// writes nothing. A checkout in no git repository, a clone with no
/// `origin`, and an address that names no owner and name are refused,
/// each naming why.
pub fn repository(checkout: &Path) -> Result<String, String> {
    if git(checkout, &["rev-parse", "--git-dir"]).is_none() {
        return Err(NO_GIT_DIRECTORY.to_string());
    }
    let address = git(checkout, &["config", "--get", "remote.origin.url"])
        .filter(|address| !address.is_empty())
        .ok_or_else(|| NO_ORIGIN.to_string())?;
    repository_of(&address).ok_or_else(|| {
        format!("the address `{address}` of the clone's `origin` names no owner and name")
    })
}

/// The owner and name an `origin` address names, lowercased: the last two
/// parts of its path, without `.git`. An scp-like address's path follows
/// its `:`, and a URL's its host.
fn repository_of(address: &str) -> Option<String> {
    let path = match address.split_once("://") {
        Some((_, rest)) => rest.split_once('/').map_or("", |(_, path)| path),
        None => match address.split_once(':') {
            Some((host, path)) if !host.contains('/') => path,
            _ => address,
        },
    };
    let path = path.trim_end_matches('/');
    let path = path.strip_suffix(".git").unwrap_or(path);
    let parts: Vec<&str> = path.split('/').filter(|part| !part.is_empty()).collect();
    match parts.as_slice() {
        [.., owner, name] => Some(format!("{owner}/{name}").to_lowercase()),
        _ => None,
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
