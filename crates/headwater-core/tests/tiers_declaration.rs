//! The tiers declaration's one table of cases: each file under
//! `tests/cases/tiers-declaration/` is read as `.config/headwater.toml`,
//! and what `Config::parse` answers is compared with the file beside it,
//! `<case>.answer`: the refusal's words, or each tier with its cadence's
//! length in hours. One case stands for each kind of refusal, and one for
//! a file accepted (`wrong-input-is-one-table-of-cases-for-each-input`).
//! `BLESS=1` writes each answer as it now is, for a person to read.

use std::fmt::Write;
use std::path::Path;

use headwater_core::config::DEFAULT_TIER;
use headwater_core::Config;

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
    assert_eq!(cases.len(), 10, "{cases:?}");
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
