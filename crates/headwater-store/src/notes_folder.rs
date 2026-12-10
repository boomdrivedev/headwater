//! `NotesFolder`, the profile of the core's notes seam that keeps the
//! notes a scan read on the host, never in the store (C.6, 54, 55): one
//! file for each identity, release and notes lookup, at
//! `notes/<SHA-256 of the identity>/<version>/<notes lookup>` of
//! headwater's data folder, `$XDG_DATA_HOME/headwater`, else
//! `~/.local/share/headwater`. A file holds the notes whole; where upstream
//! wrote none, an empty mark beside it, `<notes lookup>.wrote-nothing`,
//! says so. Each is written beside and renamed over, so a reader finds the
//! old notes or the new, whole.

use std::fmt::Write as _;
use std::io::Write as _;
use std::path::{Path, PathBuf};

use headwater_core::notes::Notes;
use headwater_core::seams::NotesAnswer;
use headwater_core::Identity;
use sha2::{Digest, Sha256};

/// The ending of the mark that upstream wrote no notes.
const WROTE_NOTHING: &str = "wrote-nothing";

/// The host's notes, in headwater's data folder.
#[derive(Clone, Debug)]
pub struct NotesFolder {
    /// `notes/` of headwater's data folder, or why it is unknown.
    folder: Result<PathBuf, String>,
}

/// headwater's data folder: `headwater/` under `xdg_data_home`, else under
/// `home`'s `.local/share`; none where neither is given.
pub fn data_folder(xdg_data_home: Option<&Path>, home: Option<&Path>) -> Option<PathBuf> {
    xdg_data_home
        .filter(|path| !path.as_os_str().is_empty())
        .map(Path::to_path_buf)
        .or_else(|| home.map(|home| home.join(".local").join("share")))
        .map(|data| data.join("headwater"))
}

/// A name as one part of a path: each byte outside letters, digits, `.`,
/// `_`, `+` and `-` written as `%` and two hexadecimal digits, and a name
/// of dots alone written whole so, so it never names a folder above.
fn part(name: &str) -> String {
    let all_dots = name.bytes().all(|byte| byte == b'.');
    let mut out = String::new();
    for byte in name.bytes() {
        let kept = byte.is_ascii_alphanumeric() || matches!(byte, b'.' | b'_' | b'+' | b'-');
        if kept && !all_dots {
            out.push(char::from(byte));
        } else {
            let _ = write!(out, "%{byte:02X}");
        }
    }
    out
}

impl NotesFolder {
    /// The notes in `data`, headwater's data folder, or none where it is
    /// unknown.
    pub fn new(data: Option<PathBuf>) -> NotesFolder {
        NotesFolder {
            folder: data.map(|data| data.join("notes")).ok_or_else(|| {
                "headwater's data folder is unknown: neither XDG_DATA_HOME nor HOME names a folder"
                    .to_string()
            }),
        }
    }

    /// The notes of this host, in `$XDG_DATA_HOME/headwater`, else
    /// `~/.local/share/headwater`.
    pub fn of_host() -> NotesFolder {
        let var = |name: &str| std::env::var_os(name).map(PathBuf::from);
        NotesFolder::new(data_folder(
            var("XDG_DATA_HOME").as_deref(),
            var("HOME").as_deref(),
        ))
    }

    /// The file of the release `version` of `identity` from `lookup`.
    fn file(&self, identity: &Identity, version: &str, lookup: &str) -> Result<PathBuf, String> {
        let folder = self.folder.as_ref().map_err(Clone::clone)?;
        let digest: String = Sha256::digest(identity.to_string().as_bytes())
            .iter()
            .map(|byte| format!("{byte:02x}"))
            .collect();
        Ok(folder.join(digest).join(part(version)).join(part(lookup)))
    }
}

/// `file` with `.<ending>` added to its name.
fn beside(file: &Path, ending: &str) -> PathBuf {
    let mut name = file.file_name().unwrap_or_default().to_os_string();
    name.push(".");
    name.push(ending);
    file.with_file_name(name)
}

/// `bytes` written beside `file` and renamed over it.
fn replace(file: &Path, bytes: &[u8]) -> std::io::Result<()> {
    let written = beside(file, &format!("{}.tmp", std::process::id()));
    let result = std::fs::File::create(&written)
        .and_then(|mut f| f.write_all(bytes).and_then(|()| f.sync_all()))
        .and_then(|()| std::fs::rename(&written, file));
    if result.is_err() {
        let _ = std::fs::remove_file(&written);
    }
    result
}

/// `file` removed, where it is.
fn remove(file: &Path) -> std::io::Result<()> {
    match std::fs::remove_file(file) {
        Err(error) if error.kind() != std::io::ErrorKind::NotFound => Err(error),
        _ => Ok(()),
    }
}

impl Notes for NotesFolder {
    fn keep(
        &self,
        identity: &Identity,
        version: &str,
        lookup: &str,
        answer: &NotesAnswer,
    ) -> Result<(), String> {
        let file = self.file(identity, version, lookup)?;
        let mark = beside(&file, WROTE_NOTHING);
        let named = |error: std::io::Error| format!("{}: {error}", file.display());
        let kept = match answer {
            NotesAnswer::Unread(_) => return Ok(()),
            NotesAnswer::Text(text) => file
                .parent()
                .map_or(Ok(()), std::fs::create_dir_all)
                .and_then(|()| replace(&file, text.as_bytes()))
                .and_then(|()| remove(&mark)),
            NotesAnswer::WroteNothing => file
                .parent()
                .map_or(Ok(()), std::fs::create_dir_all)
                .and_then(|()| replace(&mark, b""))
                .and_then(|()| remove(&file)),
        };
        kept.map_err(named)
    }

    fn read(
        &self,
        identity: &Identity,
        version: &str,
        lookup: &str,
    ) -> Result<Option<NotesAnswer>, String> {
        let file = self.file(identity, version, lookup)?;
        match std::fs::read(&file) {
            Ok(bytes) => String::from_utf8(bytes)
                .map(|text| Some(NotesAnswer::Text(text)))
                .map_err(|_| format!("{}: not UTF-8", file.display())),
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => {
                Ok(beside(&file, WROTE_NOTHING)
                    .is_file()
                    .then_some(NotesAnswer::WroteNothing))
            }
            Err(error) => Err(format!("{}: {error}", file.display())),
        }
    }
}

#[cfg(test)]
mod tests {
    use headwater_core::notes::suite;
    use tempfile::TempDir;

    use super::*;

    /// A notes folder of its own, which it outlives.
    struct Fresh {
        _dir: TempDir,
        notes: NotesFolder,
    }

    impl Fresh {
        fn new() -> Fresh {
            let dir = tempfile::tempdir().unwrap();
            Fresh {
                notes: NotesFolder::new(Some(dir.path().join("headwater"))),
                _dir: dir,
            }
        }
    }

    impl Notes for Fresh {
        fn keep(
            &self,
            identity: &Identity,
            version: &str,
            lookup: &str,
            answer: &NotesAnswer,
        ) -> Result<(), String> {
            self.notes.keep(identity, version, lookup, answer)
        }
        fn read(
            &self,
            identity: &Identity,
            version: &str,
            lookup: &str,
        ) -> Result<Option<NotesAnswer>, String> {
            self.notes.read(identity, version, lookup)
        }
    }

    #[test]
    fn c6_the_notes_suite_holds_the_notes_folder() {
        suite::suite(Fresh::new);

        // Each file is where its identity's digest, its release and its
        // notes lookup name it, and a release spelt with dots alone or a
        // slash names no folder above.
        let fresh = Fresh::new();
        let sluice = Identity::github("boomdrivedev", "sluice");
        let text = NotesAnswer::Text("## 0.98.0\n".into());
        fresh
            .keep(&sluice, "0.98.0", "github-release", &text)
            .unwrap();
        let file = fresh
            .notes
            .file(&sluice, "0.98.0", "github-release")
            .unwrap();
        let digest: String = Sha256::digest(b"pkg:github/boomdrivedev/sluice")
            .iter()
            .map(|byte| format!("{byte:02x}"))
            .collect();
        assert_eq!(
            file,
            fresh
                ._dir
                .path()
                .join(format!("headwater/notes/{digest}/0.98.0/github-release"))
        );
        assert_eq!(std::fs::read_to_string(&file).unwrap(), "## 0.98.0\n");
        for odd in ["..", "1.0/../..", "."] {
            fresh.keep(&sluice, odd, "github-release", &text).unwrap();
            let file = fresh.notes.file(&sluice, odd, "github-release").unwrap();
            assert!(
                file.starts_with(fresh._dir.path().join(format!("headwater/notes/{digest}"))),
                "{file:?}"
            );
            assert!(
                !file
                    .components()
                    .any(|part| part == std::path::Component::ParentDir),
                "{file:?}"
            );
            assert_eq!(
                fresh.read(&sluice, odd, "github-release"),
                Ok(Some(text.clone()))
            );
        }

        // A folder that is not known keeps nothing and says why.
        let unknown = NotesFolder::new(None);
        let why = unknown
            .keep(&sluice, "0.98.0", "github-release", &text)
            .unwrap_err();
        assert!(why.contains("data folder is unknown"), "{why}");
        assert_eq!(
            data_folder(None, Some(Path::new("/home/ada"))),
            Some(PathBuf::from("/home/ada/.local/share/headwater"))
        );
        assert_eq!(
            data_folder(Some(Path::new("/xdg/data")), Some(Path::new("/home/ada"))),
            Some(PathBuf::from("/xdg/data/headwater"))
        );
    }
}
