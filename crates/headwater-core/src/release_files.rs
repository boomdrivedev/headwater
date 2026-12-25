//! Whether the files that a dependency's archive inputs would name at a newer
//! version are there yet. A dependency channel moves to a version a few
//! minutes before the version's files are on the tool's GitHub release or on
//! timber's registry, so a move made in that time cannot be locked.
//!
//! This module says what to ask for and reads the answers; it asks nothing
//! itself, and takes the time from its caller. It asks in the first hour
//! after the channel's move alone, so that a file that never comes holds a
//! version back for an hour and no longer: the lock says it is missing then.

use std::collections::BTreeMap;

use serde::Serialize;
use time::Duration;

use crate::declaration::Declaration;
use crate::held::time_of;
use crate::{devenv, flake};

/// How long after its channel moved to a version a file of it is asked for.
const ASKED_FOR: Duration = Duration::HOUR;

/// What a server answered of one file.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum FileAnswer {
    There,
    /// The server says that there is no such file, in these words.
    NotThere(String),
    /// It could not be asked for, and why.
    NotKnown(String),
}

/// Each file asked for, by its address, with its answer.
pub type FileAnswers = BTreeMap<String, FileAnswer>;

/// A file of a release that was not shown to be there when a run asked.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct MissingFile {
    pub address: String,
    pub reason: String,
}

/// The files to ask for before `declarations`, those of one dependency, move
/// to `version`, a release attested at `tags`: each distinct address that
/// the move of an archive input would write, in order. None where
/// `moved_at`, when the dependency's timber channel last moved to the
/// version, is an hour before `now` or more, or is not given, as of a
/// dependency on no timber channel. Both are in RFC 3339.
pub fn to_ask(
    declarations: &[Declaration],
    version: &str,
    tags: &[String],
    moved_at: Option<&str>,
    now: &str,
) -> Vec<String> {
    let recent = moved_at
        .and_then(time_of)
        .zip(time_of(now))
        .is_some_and(|(moved, now)| now - moved < ASKED_FOR);
    let mut files: Vec<String> = Vec::new();
    if !recent {
        return files;
    }
    for declaration in declarations {
        if ![flake::PROFILE, devenv::PROFILE].contains(&declaration.description.as_str()) {
            continue;
        }
        let file = flake::archive_at(declaration, version, tags);
        files.extend(file.filter(|file| !files.contains(file)));
    }
    files
}

/// Each of `files` that `answers` do not show to be there, in order. One
/// that was not asked for is none.
pub fn missing(files: &[String], answers: &FileAnswers) -> Vec<MissingFile> {
    files
        .iter()
        .filter_map(|address| match answers.get(address)? {
            FileAnswer::There => None,
            FileAnswer::NotThere(reason) | FileAnswer::NotKnown(reason) => Some(MissingFile {
                address: address.clone(),
                reason: reason.clone(),
            }),
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::declaration::Pin;
    use crate::version::TagScheme;

    const MOVED: &str = "2026-12-24T09:00:00Z";
    const NOW: &str = "2026-12-24T09:02:00Z";

    fn input(says: &str) -> Declaration {
        Declaration {
            description: flake::PROFILE.into(),
            location: "flake.lock#/nodes/cli".into(),
            says: says.into(),
            pin: Pin::Known("1.2.3".into()),
            label: Some("cli".into()),
            tag_scheme: Some(TagScheme::default()),
            range: None,
            claims: vec!["flake.nix:4".into()],
            upstream: None,
            registry: None,
            tool: None,
            revision: None,
        }
    }

    fn file(name: &str) -> Declaration {
        input(&format!(
            "https://github.com/acme/cli/releases/download/v1.2.3/{name}"
        ))
    }

    fn asked(declarations: &[Declaration], moved_at: Option<&str>, now: &str) -> Vec<String> {
        to_ask(declarations, "1.3.0", &["v1.3.0".into()], moved_at, now)
    }

    /// The source on GitHub names no file, and the lock of devenv names its
    /// files as a flake's does.
    #[test]
    fn files_at_the_new_version() {
        let declarations = [
            input("github:acme/cli/v1.2.3"),
            file("cli-1.2.3-x86_64-linux.tar.gz"),
            Declaration {
                description: devenv::PROFILE.into(),
                ..file("cli-aarch64-darwin.tar.gz")
            },
            input(
                "https://registry.acme.example/acme/main/acme/cli/v1.2.3/cli-x86_64-linux.tar.gz",
            ),
        ];
        assert_eq!(
            asked(&declarations, Some(MOVED), NOW),
            [
                "https://github.com/acme/cli/releases/download/v1.3.0/cli-1.3.0-x86_64-linux.tar.gz",
                "https://github.com/acme/cli/releases/download/v1.3.0/cli-aarch64-darwin.tar.gz",
                "https://registry.acme.example/acme/main/acme/cli/v1.3.0/cli-x86_64-linux.tar.gz",
            ]
        );
    }

    #[test]
    fn files_named_once() {
        let declarations = [file("cli-linux"), file("cli-linux")];
        assert_eq!(asked(&declarations, Some(MOVED), NOW).len(), 1);
    }

    #[test]
    fn files_within_the_hour_alone() {
        let one = [file("cli-linux")];
        for (now, files) in [
            (MOVED, 1),
            ("2026-12-24T09:59:59Z", 1),
            ("2026-12-24T10:00:00Z", 0),
            ("2026-12-24T11:00:00Z", 0),
        ] {
            assert_eq!(asked(&one, Some(MOVED), now).len(), files, "{now}");
        }
    }

    #[test]
    fn files_of_no_timber_channel_are_none() {
        assert!(asked(&[file("cli-linux")], None, NOW).is_empty());
    }
}
