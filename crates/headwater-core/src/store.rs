//! The store of the held state, a seam: it reads a repository's held state
//! with the version it was read at, the count of the repository's events,
//! and records one event, a run's findings or an acknowledgement, only
//! where the repository's held state is still at the version read.
//! headwater's store for each drive is its profile (`headwater-store`), and
//! `Memory` is its fake, for the core's and the command line's unit tests;
//! one seam suite, [`suite`], holds the profile and the fake alike
//! (`a-fake-is-proved-by-its-seams-suite-alone`).

use std::collections::BTreeMap;
use std::fmt;
use std::sync::Mutex;

use serde::Serialize;

use crate::held::{Held, Recorded, UnreadRun, UnreadVersions};

#[cfg(feature = "suite")]
pub mod suite;

/// The version a repository's held state was read at: the count of the
/// repository's events.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct Version(pub u64);

/// Why an event was not recorded.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum WriteError {
    /// The repository's held state is no longer at the version read;
    /// nothing changed.
    Moved,
    /// The write failed, with why; nothing changed.
    Failed(String),
}

impl fmt::Display for WriteError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            WriteError::Moved => write!(f, "the held state moved since it was read"),
            WriteError::Failed(why) => write!(f, "{why}"),
        }
    }
}

/// Where the held state is kept: the drive and the store.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct Place {
    pub drive: String,
    pub store: String,
}

/// Where the held state is kept, and how a repository's held state is
/// read and an event recorded.
pub trait Store {
    /// The drive and the store the held state is kept in.
    fn place(&self) -> Place;
    /// The held state of `repository` and the version it was read at: an
    /// absent one is empty at version 0, and one that cannot be read is
    /// `Err` with why.
    fn read(&self, repository: &str) -> Result<(Held, Version), String>;
    /// `event` recorded for `repository`, whole, only where its held state
    /// is still at `read`; an event naming another repository is refused.
    fn record(&self, repository: &str, read: Version, event: &Recorded) -> Result<(), WriteError>;
    /// The versions of `identity` that `lookup` could not read, over every
    /// repository of the drive: each run that could not, and the lookup's
    /// last answer for each repository; `Err` with why where the store
    /// cannot be read.
    fn unread_versions(&self, identity: &str, lookup: &str) -> Result<UnreadVersions, String>;
}

/// The fake: each repository's events, kept in memory, each read folding
/// them through [`Held::apply`].
#[derive(Debug)]
pub struct Memory {
    place: Place,
    events: Mutex<BTreeMap<String, Vec<Recorded>>>,
}

impl Default for Memory {
    /// A store of the drive `local` named `memory`, holding no event.
    fn default() -> Memory {
        Memory::named("local", "memory")
    }
}

impl Memory {
    /// A store of the drive `drive` named `store`, holding no event.
    pub fn named(drive: &str, store: &str) -> Memory {
        Memory {
            place: Place {
                drive: drive.to_string(),
                store: store.to_string(),
            },
            events: Mutex::new(BTreeMap::new()),
        }
    }

    /// Each event recorded for `repository`, in the order recorded.
    pub fn events(&self, repository: &str) -> Vec<Recorded> {
        self.events
            .lock()
            .map(|events| events.get(repository).cloned().unwrap_or_default())
            .unwrap_or_default()
    }
}

impl Store for Memory {
    fn place(&self) -> Place {
        self.place.clone()
    }

    fn read(&self, repository: &str) -> Result<(Held, Version), String> {
        let events = self.events.lock().map_err(|e| e.to_string())?;
        let mut held = Held::default();
        let recorded = events.get(repository).map_or(&[][..], Vec::as_slice);
        for event in recorded {
            held.apply(event);
        }
        Ok((held, Version(recorded.len() as u64)))
    }

    fn record(&self, repository: &str, read: Version, event: &Recorded) -> Result<(), WriteError> {
        if event.repository() != repository {
            return Err(WriteError::Failed(format!(
                "the event names the repository {}, not {repository}",
                event.repository()
            )));
        }
        let mut events = self
            .events
            .lock()
            .map_err(|e| WriteError::Failed(e.to_string()))?;
        let recorded = events.entry(repository.to_string()).or_default();
        if Version(recorded.len() as u64) != read {
            return Err(WriteError::Moved);
        }
        recorded.push(event.clone());
        Ok(())
    }

    fn unread_versions(&self, identity: &str, lookup: &str) -> Result<UnreadVersions, String> {
        let events = self.events.lock().map_err(|e| e.to_string())?;
        let mut unread = UnreadVersions::default();
        for (repository, recorded) in events.iter() {
            let mut held = Held::default();
            for event in recorded {
                held.apply(event);
                let Recorded::Scanned(findings) = event else {
                    continue;
                };
                let asked = findings
                    .dependencies
                    .iter()
                    .filter(|found| found.scanned.is_some() && found.identity == identity)
                    .flat_map(|found| &found.lookups)
                    .filter(|asked| asked.lookup == lookup);
                for asked in asked {
                    for version in asked.versions_not_read() {
                        unread.runs.insert(UnreadRun {
                            repository: repository.clone(),
                            version,
                            asked_at: asked.asked_at.clone(),
                        });
                    }
                }
            }
            let answer = held
                .identities
                .get(identity)
                .and_then(|held| held.lookups.get(lookup))
                .and_then(|held| held.answer.clone());
            unread
                .answers
                .extend(answer.map(|answer| (repository.clone(), answer)));
        }
        Ok(unread)
    }
}
