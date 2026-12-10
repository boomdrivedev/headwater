//! The one table of cases of a repository's name: each file under
//! `tests/cases/origin/` gives the address of a clone's `origin` remote,
//! or `(no origin)` for a clone with none, or `(no git directory)` for a
//! checkout in no git repository. The test makes that checkout, asks
//! `reading::repository` of it, and compares what it answers with the file
//! beside it, `<case>.answer`: the repository it names, or the refusal's
//! words (`wrong-input-is-one-table-of-cases-for-each-input`). `BLESS=1`
//! writes each answer as it now is, for a person to read.

use std::path::Path;
use std::process::Command;

use headwater_core::reading::repository;

/// `git` run in `dir`, with no hook or settings of the host's.
fn git(dir: &Path, args: &[&str]) {
    let status = Command::new("git")
        .arg("-C")
        .arg(dir)
        .args(["-c", "core.hooksPath=/dev/null"])
        .args(args)
        .status()
        .unwrap();
    assert!(status.success(), "git {args:?}");
}

/// What `reading::repository` answers of a checkout made as `given` says.
fn answer(given: &str) -> String {
    let dir = tempfile::tempdir().unwrap();
    let given = given.trim();
    if given != "(no git directory)" {
        git(dir.path(), &["init", "-q"]);
        if given != "(no origin)" {
            git(dir.path(), &["remote", "add", "origin", given]);
        }
    }
    let answer = match repository(dir.path()) {
        Ok(name) => format!("names {name}\n"),
        Err(why) => format!("refused: {why}\n"),
    };
    let entries = std::fs::read_dir(dir.path()).unwrap().count();
    let made = usize::from(given != "(no git directory)");
    assert_eq!(entries, made, "the reading wrote into the checkout");
    answer
}

#[test]
fn c6_each_origin_names_its_repository() {
    let folder = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/cases/origin");
    let mut cases: Vec<_> = std::fs::read_dir(&folder)
        .unwrap()
        .map(|entry| entry.unwrap().path())
        .filter(|path| path.extension().is_some_and(|e| e == "origin"))
        .collect();
    cases.sort();
    assert_eq!(cases.len(), 8, "{cases:?}");
    let bless = std::env::var_os("BLESS").is_some();
    let mut differ = Vec::new();
    for case in &cases {
        let given = answer(&std::fs::read_to_string(case).unwrap());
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
