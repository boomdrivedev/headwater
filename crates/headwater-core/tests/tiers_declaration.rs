//! The tiers declaration's one table of cases: each file under
//! `tests/cases/tiers-declaration/` is read as `.config/headwater.toml`,
//! and what `Config::parse` answers is compared with the file beside it,
//! `<case>.answer`: the refusal's words, or each tier with its cadence's
//! length in hours. One case stands for each kind of refusal, and one for
//! a file accepted (`wrong-input-is-one-table-of-cases-for-each-input`).
//! `BLESS=1` writes each answer as it now is, for a person to read.

use std::fmt::Write;
use std::path::Path;

use headwater_core::config::{CommitType, DEFAULT_TIER};
use headwater_core::{Config, Identity};

/// What `Config::parse` answers of `text`, as a case's answer file holds it.
fn answer(text: &str) -> String {
    match Config::parse(text) {
        Err(error) => format!("refused: {error}\n"),
        Ok(config) => {
            let mut out = String::from("accepted\n");
            let tiers =
                std::iter::once(DEFAULT_TIER).chain(config.tiers.keys().map(String::as_str));
            for tier in tiers {
                let hours = config.cadence_length(tier).map_or_else(
                    || "no length".to_string(),
                    |l| format!("{} hours", l.whole_hours()),
                );
                let _ = writeln!(out, "{tier}: {} is {hours}", config.cadence(tier));
            }
            out
        }
    }
}

#[test]
fn c7_each_refusal_of_the_tiers_declaration() {
    let folder = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/cases/tiers-declaration");
    let mut cases: Vec<_> = std::fs::read_dir(&folder)
        .unwrap()
        .map(|entry| entry.unwrap().path())
        .filter(|path| path.extension().is_some_and(|e| e == "toml"))
        .collect();
    cases.sort();
    assert_eq!(cases.len(), 18, "{cases:?}");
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

/// flume, named outright by an entry whose commits are fixes, is a fix;
/// sluice, under the prefix's entry, and lodash, under none, are chores.
#[test]
fn timber_at_once_commit_type_is_the_closest_entrys() {
    let config = Config::parse(
        r#"
[[timber]]
prefixes = ["pkg:github/boomdrivedev/"]
channel = "stable"

[[timber]]
identities = ["pkg:github/boomdrivedev/flume"]
channel = "stable"
commit = "fix"
"#,
    )
    .unwrap();
    let of = |identity: &str| config.commit_type(&Identity::parse(identity).unwrap());
    assert_eq!(of("pkg:github/boomdrivedev/flume"), CommitType::Fix);
    assert_eq!(of("pkg:github/boomdrivedev/sluice"), CommitType::Chore);
    assert_eq!(of("pkg:npm/lodash"), CommitType::Chore);
}

/// A branch's entry gives the type as a timber channel's does.
#[test]
fn timber_at_once_commit_type_of_a_branchs_entry() {
    let config = Config::parse(
        r#"
[[git]]
identities = ["pkg:github/boomdrivedev/schemas"]
branch = "stable"
commit = "feat"
"#,
    )
    .unwrap();
    let schemas = Identity::github("boomdrivedev", "schemas");
    assert_eq!(config.commit_type(&schemas), CommitType::Feat);
}

/// A type that is none of the three refuses the file in an entry of either
/// kind, naming the value and each of the three.
#[test]
fn timber_at_once_commit_type_of_no_form_is_refused() {
    for (entry, given) in [
        ("[[timber]]\nchannel = \"stable\"\n", "docs"),
        ("[[git]]\nbranch = \"stable\"\n", "fix!"),
    ] {
        let text = format!(
            "{entry}identities = [\"pkg:github/boomdrivedev/flume\"]\ncommit = \"{given}\"\n"
        );
        let refused = Config::parse(&text).unwrap_err().to_string();
        for named in [given, "`fix`", "`feat`", "`chore`"] {
            assert!(refused.contains(named), "{named} in {refused}");
        }
    }
}
