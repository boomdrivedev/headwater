//! The notes a scan read, kept on the host, a seam: each release's notes
//! whole, by identity, release and notes lookup, never in the store, so a
//! report of a release a kept answer holds gives its notes as this host
//! keeps them, and unread where it keeps none, until its tier's next scan
//! reads them (54, 55, C.6). headwater's notes folder is its profile
//! (`headwater-store`), and `MemoryNotes` its fake; one seam suite,
//! [`suite`], holds them alike (`a-fake-is-proved-by-its-seams-suite-alone`).

use std::collections::BTreeMap;
use std::sync::Mutex;

use crate::identity::Identity;
use crate::seams::NotesAnswer;

#[cfg(feature = "suite")]
pub mod suite;

/// Why a release's notes are unread where this host keeps none.
pub const NONE_KEPT: &str = "this host keeps none of its notes";

/// Where the host keeps the notes its scans read.
pub trait Notes {
    /// `answer` kept for the release `version` of `identity`, as the notes
    /// lookup `lookup` read it: notes whole, or that upstream wrote none.
    /// Notes that could not be read are not kept.
    fn keep(
        &self,
        identity: &Identity,
        version: &str,
        lookup: &str,
        answer: &NotesAnswer,
    ) -> Result<(), String>;
    /// The notes kept for the release `version` of `identity` from the
    /// notes lookup `lookup`: none where none are kept, and `Err` with why
    /// where they cannot be read.
    fn read(
        &self,
        identity: &Identity,
        version: &str,
        lookup: &str,
    ) -> Result<Option<NotesAnswer>, String>;
}

/// The fake: the notes kept in memory.
#[derive(Debug, Default)]
pub struct MemoryNotes {
    kept: Mutex<BTreeMap<(String, String, String), NotesAnswer>>,
}

impl Notes for MemoryNotes {
    fn keep(
        &self,
        identity: &Identity,
        version: &str,
        lookup: &str,
        answer: &NotesAnswer,
    ) -> Result<(), String> {
        if matches!(answer, NotesAnswer::Unread(_)) {
            return Ok(());
        }
        let mut kept = self.kept.lock().map_err(|e| e.to_string())?;
        kept.insert(
            (
                identity.to_string(),
                version.to_string(),
                lookup.to_string(),
            ),
            answer.clone(),
        );
        Ok(())
    }

    fn read(
        &self,
        identity: &Identity,
        version: &str,
        lookup: &str,
    ) -> Result<Option<NotesAnswer>, String> {
        let kept = self.kept.lock().map_err(|e| e.to_string())?;
        Ok(kept
            .get(&(
                identity.to_string(),
                version.to_string(),
                lookup.to_string(),
            ))
            .cloned())
    }
}
