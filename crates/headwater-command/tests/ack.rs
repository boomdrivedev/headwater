//! `headwater ack`'s acknowledgement of one release, and its one table of
//! refusals: each file under `tests/cases/ack/` is a request, its release,
//! its words, who it names and who git names, made of a checkout that
//! declares lodash at 4.17.20 and sluice by the tag `v0.21.2`, and the
//! refusal's words are compared with the file beside it, `<case>.answer`
//! (`wrong-input-is-one-table-of-cases-for-each-input`). `BLESS=1` writes
//! each answer as it now is, for a person to read.

use std::path::Path;
use std::process::Command;

use headwater_command::ack::{acknowledgement, asker, record, Request};
use headwater_core::held::{Acknowledgement, Recorded, Word};
use headwater_core::store::{Memory, Store};
use serde::Deserialize;

const REPOSITORY: &str = "boomdrivedev/headwater";

const AT: &str = "2026-12-10T09:05:00Z";

/// A checkout whose git tracks a lockfile pinning lodash at 4.17.20 and a
/// flake pinning sluice by the tag `v0.21.2`, its git naming `user` where
/// one is given.
fn checkout(dir: &Path, user: Option<(&str, &str)>) {
    let files = [
        (
            "package.json",
            r#"{"dependencies": {"lodash": "^4.17.20"}}"#,
        ),
        (
            "package-lock.json",
            r#"{"lockfileVersion": 3, "packages": {"node_modules/lodash": {"version": "4.17.20"}}}"#,
        ),
        (
            "flake.lock",
            r#"{"nodes": {
  "sluice": {"original": {"type": "github", "owner": "boomdrivedev", "repo": "sluice", "ref": "v0.21.2"}},
  "root": {"inputs": {"sluice": "sluice"}}}, "root": "root", "version": 7}"#,
        ),
    ];
    for (path, text) in files {
        std::fs::write(dir.join(path), text).unwrap();
    }
    let git = |args: &[&str]| {
        let status = Command::new("git")
            .arg("-C")
            .arg(dir)
            .args(args)
            .status()
            .unwrap();
        assert!(status.success(), "git {args:?}");
    };
    git(&["init", "-q"]);
    git(&["add", "."]);
    if let Some((name, email)) = user {
        git(&["config", "user.name", name]);
        git(&["config", "user.email", email]);
    }
}

fn request(release: &str, words: &[Word], by: Option<&str>) -> Request {
    Request {
        release: release.into(),
        words: words.to_vec(),
        by: by.map(str::to_string),
    }
}

/// `headwater ack pkg:npm/lodash@4.17.21 --dismiss --by 'Ada
/// <ada@example.com>'` keeps one `Acknowledged` event naming the
/// repository, the release, the word, who gave it and when, and reaches no
/// lookup: it is given none. A tag's spelling names the release's version.
#[test]
fn twenty_the_ack_records_one_event_and_reaches_no_lookup() {
    let dir = tempfile::tempdir().unwrap();
    checkout(dir.path(), None);
    let store = Memory::default();
    let given = acknowledgement(
        dir.path(),
        REPOSITORY,
        &request(
            "pkg:npm/lodash@4.17.21",
            &[Word::Dismissed],
            Some("Ada <ada@example.com>"),
        ),
        None,
        AT,
    )
    .unwrap();
    record(&store, &given).unwrap();
    let kept = Acknowledgement {
        repository: REPOSITORY.into(),
        identity: "pkg:npm/lodash".into(),
        version: "4.17.21".into(),
        word: Word::Dismissed,
        by: "Ada <ada@example.com>".into(),
        at: AT.into(),
    };
    assert_eq!(
        store.events(REPOSITORY),
        vec![Recorded::Acknowledged(kept.clone())]
    );
    let (held, _) = store.read(REPOSITORY).unwrap();
    assert_eq!(held.acknowledgements, vec![kept]);
    assert!(held.identities.is_empty());

    let tag = acknowledgement(
        dir.path(),
        REPOSITORY,
        &request(
            "pkg:github/boomdrivedev/sluice@v0.98.0",
            &[Word::Dismissed],
            Some("Ada"),
        ),
        None,
        AT,
    )
    .unwrap();
    assert_eq!(tag.version, "0.98.0");
}

/// An acknowledgement names whom `--by` names, else the asker's git
/// identity in the checkout, and is refused where neither names anyone.
#[test]
fn twenty_who_gives_an_acknowledgement() {
    let dir = tempfile::tempdir().unwrap();
    checkout(dir.path(), Some(("Ada", "ada@example.com")));
    let named = asker(dir.path());
    assert_eq!(named.as_deref(), Some("Ada <ada@example.com>"));
    let skip = |by: Option<&str>, git: Option<&str>| {
        acknowledgement(
            dir.path(),
            REPOSITORY,
            &request("pkg:npm/lodash@4.17.21", &[Word::Skipped], by),
            git,
            AT,
        )
    };
    assert_eq!(
        skip(None, named.as_deref()).unwrap().by,
        "Ada <ada@example.com>"
    );
    assert_eq!(skip(Some("Grace"), named.as_deref()).unwrap().by, "Grace");
    let why = skip(None, None).unwrap_err();
    assert!(why.contains("no one gives the acknowledgement"), "{why}");
}

/// One case of the table: a request, and whom git names.
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Case {
    release: String,
    words: Vec<Word>,
    by: Option<String>,
    git_names: Option<String>,
}

#[test]
fn twenty_each_refusal_of_an_ack() {
    let dir = tempfile::tempdir().unwrap();
    checkout(dir.path(), None);
    let folder = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/cases/ack");
    let mut cases: Vec<_> = std::fs::read_dir(&folder)
        .unwrap()
        .map(|entry| entry.unwrap().path())
        .filter(|path| path.extension().is_some_and(|e| e == "request"))
        .collect();
    cases.sort();
    assert_eq!(cases.len(), 7, "{cases:?}");
    let bless = std::env::var_os("BLESS").is_some();
    let mut differ = Vec::new();
    for case in &cases {
        let read: Case = serde_json::from_str(&std::fs::read_to_string(case).unwrap()).unwrap();
        let store = Memory::default();
        let asked = Request {
            release: read.release,
            words: read.words,
            by: read.by,
        };
        let given = match acknowledgement(
            dir.path(),
            REPOSITORY,
            &asked,
            read.git_names.as_deref(),
            AT,
        ) {
            Ok(given) => {
                record(&store, &given).unwrap();
                format!(
                    "kept {} {} by {}\n",
                    given.version,
                    given.word.as_str(),
                    given.by
                )
            }
            Err(why) => format!("refused: {why}\n"),
        };
        if given.starts_with("refused") {
            assert!(store.events(REPOSITORY).is_empty());
        }
        let file = case.with_extension("answer");
        if bless {
            std::fs::write(&file, &given).unwrap();
            continue;
        }
        let held = std::fs::read_to_string(&file).unwrap_or_default();
        if held != given {
            differ.push(format!(
                "{}:\n  held:  {held:?}\n  given: {given:?}",
                case.file_name().unwrap().to_string_lossy()
            ));
        }
    }
    assert!(differ.is_empty(), "{}", differ.join("\n"));
}
