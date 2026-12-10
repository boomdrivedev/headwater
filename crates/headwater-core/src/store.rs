//! The store of the held state, a seam: it reads the held state with the
//! version it was read at, and writes a new one whole, only where the held
//! state is still at the version read. `GitDirectory` keeps it in the
//! clone's git directory, and `Memory` is its fake, for the core's and the
//! command line's unit tests; one seam suite holds the profile and the fake
//! alike (`a-fake-is-proved-by-its-seams-suite-alone`).

use std::sync::Mutex;

use crate::held::Held;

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
