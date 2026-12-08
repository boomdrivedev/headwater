//! The store of the held state, a seam: it reads the held state with the
//! version it was read at, and writes a new one whole, only where the held
//! state is still at the version read. `GitDirectory` keeps it in the
//! clone's git directory, and `Memory` is its fake, for the core's and the
//! command line's unit tests; one seam suite holds the profile and the fake
//! alike (`a-fake-is-proved-by-its-seams-suite-alone`).

use std::fs::{File, OpenOptions};
use std::io::Write;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::Mutex;

use serde_json::Value;

use crate::held::{Held, FORMAT};

/// The version a held state was read at: the number of writes made to it.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct Version(pub u64);

/// Why a write was not made.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum WriteError {
    /// The held state is no longer at the version read; nothing changed.
    Moved,
    /// The write failed, with why; nothing changed.
    Failed(String),
}

/// Where the held state is kept, and how it is read and written.
pub trait Store {
    /// Where the held state is kept, as a report names it; none where it
    /// has no place.
    fn place(&self) -> Option<String>;
    /// The held state and the version it was read at: an absent one is
    /// empty at version 0, and one that cannot be read is `Err` with why.
    fn read(&self) -> Result<(Held, Version), String>;
    /// `next` written whole, only where the held state is still at `read`.
    fn write(&self, read: Version, next: &Held) -> Result<(), WriteError>;
}

/// The fake: a held state and its version, kept in memory.
#[derive(Debug, Default)]
pub struct Memory {
    kept: Mutex<(Held, u64)>,
}

impl Memory {
    /// A store that holds `held`, at version 1.
    pub fn holding(held: Held) -> Memory {
        Memory {
            kept: Mutex::new((held, 1)),
        }
    }
}

impl Store for Memory {
    fn place(&self) -> Option<String> {
        Some("memory".to_string())
    }

    fn read(&self) -> Result<(Held, Version), String> {
        let kept = self.kept.lock().map_err(|e| e.to_string())?;
        Ok((kept.0.clone(), Version(kept.1)))
    }

    fn write(&self, read: Version, next: &Held) -> Result<(), WriteError> {
        let mut kept = self
            .kept
            .lock()
            .map_err(|e| WriteError::Failed(e.to_string()))?;
        if Version(kept.1) != read {
            return Err(WriteError::Moved);
        }
        *kept = (next.clone(), kept.1 + 1);
        Ok(())
    }
}

/// The held state in the clone's common git directory, under `headwater/`,
/// which every worktree of the clone shares and no checkout's content
/// holds: `held.json`, the held state with its form's number and its
/// version, and `lock`, which a write holds while it checks the version
/// and renames the new file over the old.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct GitDirectory {
    /// `<git common dir>/headwater`, none where the checkout is in no git
    /// repository.
    folder: Option<PathBuf>,
}

/// Why a checkout in no git repository has no held state.
const NO_GIT_DIRECTORY: &str = "the checkout has no git directory";

impl GitDirectory {
    /// The store of the clone `checkout` is a worktree of, as git names its
    /// common directory; git is asked with `--no-optional-locks`, so it
    /// writes nothing.
    pub fn of(checkout: &Path) -> GitDirectory {
        let common = Command::new("git")
            .arg("--no-optional-locks")
            .arg("-C")
            .arg(checkout)
            .args(["rev-parse", "--path-format=absolute", "--git-common-dir"])
            .output()
            .ok()
            .filter(|out| out.status.success())
            .map(|out| String::from_utf8_lossy(&out.stdout).trim().to_string())
            .filter(|dir| !dir.is_empty());
        GitDirectory {
            folder: common.map(|dir| PathBuf::from(dir).join("headwater")),
        }
    }

    fn folder(&self) -> Result<&Path, String> {
        self.folder
            .as_deref()
            .ok_or_else(|| NO_GIT_DIRECTORY.to_string())
    }

    /// The held state written at `version` beside the old one, then
    /// renamed over it, so a reader sees the old or the new whole.
    fn replace(folder: &Path, version: Version, next: &Held) -> Result<(), String> {
        let mut form = serde_json::to_value(next).map_err(|e| e.to_string())?;
        if let Value::Object(fields) = &mut form {
            fields.insert("version".to_string(), Value::from(version.0));
        }
        let text = serde_json::to_vec(&form).map_err(|e| e.to_string())?;
        let file = folder.join("held.json");
        let beside = folder.join(format!("held.json.{}.tmp", std::process::id()));
        let written = File::create(&beside)
            .and_then(|mut f| f.write_all(&text).and_then(|()| f.sync_all()))
            .and_then(|()| std::fs::rename(&beside, &file));
        written.map_err(|e| {
            let _ = std::fs::remove_file(&beside);
            format!("{}: {e}", file.display())
        })
    }
}

impl Store for GitDirectory {
    fn place(&self) -> Option<String> {
        self.folder.as_ref().map(|f| f.display().to_string())
    }

    fn read(&self) -> Result<(Held, Version), String> {
        let file = self.folder()?.join("held.json");
        let text = match std::fs::read_to_string(&file) {
            Ok(text) => text,
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => {
                return Ok((Held::default(), Version(0)))
            }
            Err(e) => return Err(format!("{}: {e}", file.display())),
        };
        let named = |why: String| format!("{}: {why}", file.display());
        let form: Value = serde_json::from_str(&text)
            .map_err(|e| named(format!("not the held state's form: {e}")))?;
        match form.get("format").and_then(Value::as_u64) {
            Some(FORMAT) => {}
            Some(other) => {
                return Err(named(format!(
                    "of format {other}, and this headwater reads format {FORMAT}"
                )))
            }
            None => {
                return Err(named(
                    "not the held state's form: it names no format".into(),
                ))
            }
        }
        let version = form
            .get("version")
            .and_then(Value::as_u64)
            .ok_or_else(|| named("not the held state's form: it names no version".into()))?;
        let held: Held = serde_json::from_value(form)
            .map_err(|e| named(format!("not the held state's form: {e}")))?;
        Ok((held, Version(version)))
    }

    fn write(&self, read: Version, next: &Held) -> Result<(), WriteError> {
        let folder = self.folder().map_err(WriteError::Failed)?;
        let failed = |e: std::io::Error| WriteError::Failed(format!("{}: {e}", folder.display()));
        std::fs::create_dir_all(folder).map_err(failed)?;
        // The lock is released when its file is closed, so a run that dies
        // leaves none behind.
        let lock = OpenOptions::new()
            .read(true)
            .write(true)
            .create(true)
            .truncate(false)
            .open(folder.join("lock"))
            .map_err(failed)?;
        lock.lock().map_err(failed)?;
        // A held state that cannot be read is never written over.
        let (_, current) = self.read().map_err(WriteError::Failed)?;
        if current != read {
            return Err(WriteError::Moved);
        }
        GitDirectory::replace(folder, Version(read.0 + 1), next).map_err(WriteError::Failed)
    }
}
