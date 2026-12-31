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
use crate::files::{parent, Files};
use crate::version::Rules;
use crate::{actions, cargo, container, devenv, flake, golang, mise, npm, python, watch};

/// The release lookup that answers for a timber channel, as a binding
/// names it.
pub const TIMBER: &str = "timber";

/// A dependency description: what it reads of the files the checkout
/// tracks under the repository's binding, none where it recognises none.
pub type Description = fn(&Files, &Config) -> Option<Deps>;

/// Every dependency description headwater has, by its profile's name, in
/// the order a reading names them. The two Nix locks read under the
/// binding, which names the component of a tool's archive; every other
/// description reads the files alone.
pub const DESCRIPTIONS: [(&str, Description); 10] = [
    (flake::PROFILE, |files, binding| {
        flake::FLAKE.read(files, binding)
    }),
    (devenv::PROFILE, |files, binding| {
        devenv::read(files, binding)
    }),
    (npm::PROFILE, |files, _| npm::read(files)),
    (python::PROFILE, |files, _| python::read(files)),
    (cargo::PROFILE, |files, _| cargo::read(files)),
    (golang::PROFILE, |files, _| golang::read(files)),
    (mise::PROFILE, |files, _| mise::read(files)),
    (actions::PROFILE, |files, _| actions::read(files)),
    (container::PROFILE, |files, _| container::read(files)),
    (watch::PROFILE, |files, _| watch::read(files)),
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

impl Reading {
    /// Whether `dependency`'s dependency channel is a branch: a `[[git]]`
    /// entry names it.
    pub fn on_branch(&self, dependency: &Dependency) -> bool {
        matches!(
            self.config.dependency_channel(&dependency.identity),
            Some(DependencyChannel::Git { .. })
        )
    }

    /// Whether each run asks `dependency`'s release lookup, whatever its
    /// tier's cadence: a `[[timber]]` entry names it and the binding binds
    /// timber, so it has no cadence of its own.
    pub fn asked_each_run(&self, dependency: &Dependency) -> bool {
        self.config.binds_release_lookup(TIMBER)
            && self.config.timber_for(&dependency.identity).is_some()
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
    read_checkout(path, None)
}

/// The settings of a base, its own `.config/headwater.toml`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum BaseSettings {
    /// The base holds no such file.
    None,
    /// The file is refused, with why.
    Refused(String),
    Read(Box<Config>),
}

/// What the base of a check held: the revision named, the commit it is, and
/// what the descriptions read of that commit's files under the binding that
/// the checkout is read under too.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Base {
    pub revision: String,
    pub commit: String,
    pub settings: BaseSettings,
    pub deps: Deps,
    /// The dependency descriptions bound, as a [`Reading`]'s.
    pub descriptions: Vec<String>,
}

/// The reading of the checkout at `path` and that of the commit `revision`
/// names, both under the checkout's settings with the base's as their
/// fallback; or why git cannot give the base's files.
pub fn read_with_base(path: &Path, revision: &str) -> Result<(Reading, Base), String> {
    let (files, commit) = Files::at(path, revision)?;
    let settings = match files.text(config::PATH).map(|text| Config::parse(&text)) {
        // A link in the folder's place hides what the file says.
        None if files.holds(parent(config::PATH)) => {
            BaseSettings::Refused(format!("{} is not a folder", parent(config::PATH)))
        }
        None => BaseSettings::None,
        Some(Ok(config)) => BaseSettings::Read(Box::new(config)),
        Some(Err(refused)) => BaseSettings::Refused(refused.0),
    };
    let reading = read_checkout(
        path,
        match &settings {
            BaseSettings::Read(config) => Some(config.as_ref()),
            BaseSettings::None | BaseSettings::Refused(_) => None,
        },
    );
    let (parts, descriptions) = read_files(&files, &reading.config);
    if let Some(why) = files.failed() {
        return Err(why.to_string());
    }
    let base = Base {
        revision: revision.to_string(),
        commit,
        settings,
        deps: Deps::merge(parts),
        descriptions,
    };
    Ok((reading, base))
}

/// The reading of the checkout at `path`, its settings with `fallback` as
/// their fallback.
fn read_checkout(path: &Path, fallback: Option<&Config>) -> Reading {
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
                input: None,
            });
            Config::default()
        }
    };
    let config = match fallback {
        Some(base) => config.with_fallback(base.clone()),
        None => config,
    };
    let (mut parts, descriptions) = read_files(&Files::tracked(path), &config);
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

/// What each dependency description that `config` binds reads of `files`,
/// and the names of those bound.
fn read_files(files: &Files, config: &Config) -> (Vec<Deps>, Vec<String>) {
    let named = config.binding.dependency_descriptions.as_ref();
    let mut descriptions = Vec::new();
    let mut parts = Vec::new();
    for (profile, read) in DESCRIPTIONS {
        if named.is_some_and(|named| !named.iter().any(|n| n == profile)) {
            continue;
        }
        let deps = read(files, config);
        // A description the binding names reads the checkout whether or
        // not it finds a file; with none named, one that recognises none
        // is not bound.
        if named.is_some() || deps.is_some() {
            descriptions.push(profile.to_string());
        }
        parts.extend(deps);
    }
    (parts, descriptions)
}

/// The branch that a change lands on, and the default branch of its
/// repository.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct Onto {
    pub branch: String,
    pub default_branch: String,
}

impl Onto {
    /// The branch `branch` of the clone of the checkout at `path`, and the
    /// default branch, the one that the clone's own HEAD names, a bare
    /// repository's or the main checkout's, as sluice reads it; or why
    /// either cannot be told. Nothing is fetched. A name that no branch of
    /// the clone has is refused, so that a misspelt one never passes for
    /// another branch than the default.
    pub fn read(path: &Path, branch: &str) -> Result<Onto, String> {
        const HEADS: &str = "refs/heads/";
        let head = git(path, &["symbolic-ref", "-q", "main-worktree/HEAD"]);
        let default_branch = head
            .as_deref()
            .and_then(|head| head.strip_prefix(HEADS))
            .ok_or("the default branch cannot be read: the clone's HEAD names no branch")?;
        let branch = branch.strip_prefix(HEADS).unwrap_or(branch);
        let refs = git(
            path,
            &[
                "for-each-ref",
                "--format=%(refname)",
                HEADS,
                "refs/remotes/",
            ],
        )
        .unwrap_or_default();
        let held = refs.lines().any(|name| {
            let remotes = || name.strip_prefix("refs/remotes/")?.split_once('/');
            name.strip_prefix(HEADS) == Some(branch)
                || remotes().is_some_and(|(_, name)| name == branch)
        });
        if branch != default_branch && !held {
            return Err(format!(
                "the clone holds no branch {branch}, so whether a change onto it is one onto {default_branch}, the default branch, cannot be told"
            ));
        }
        Ok(Onto {
            branch: branch.to_string(),
            default_branch: default_branch.to_string(),
        })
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
