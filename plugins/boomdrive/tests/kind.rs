//! The package of the kind `headwater/bump`, read as Flume reads it from
//! the source `headwater`, and its statechart: where each end of the bump
//! takes the place. No test reads a prompt for its words
//! (`no-task-reads-markdown`): each is found by its path alone.

use std::path::{Component, Path, PathBuf};

use toml::Value;
use weir_kinds::{read_package_dir, Identity};

fn package() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("kinds/bump@2")
}

/// `text` read as one TOML value, for a table or a list compared whole.
fn value(text: &str) -> Value {
    toml::from_str::<toml::Table>(&format!("v = {text}")).unwrap()["v"].clone()
}

/// The prompt a stage's parameters name: a file inside the package,
/// found by its path and never read.
fn prompt_inside(params: &Value) -> String {
    let prompt = params["prompt"].as_str().unwrap();
    let path = Path::new(prompt);
    assert!(
        path.components().all(|c| matches!(c, Component::Normal(_))),
        "{prompt} lies inside the package"
    );
    assert!(package().join(path).is_file(), "{prompt} is a file");
    prompt.to_string()
}

/// The plugin holds one version of the kind, and no other package.
#[test]
fn nothing_left_kind_is_the_plugins_one_package() {
    let kinds = Path::new(env!("CARGO_MANIFEST_DIR")).join("kinds");
    let held: Vec<_> = std::fs::read_dir(kinds)
        .unwrap()
        .map(|entry| entry.unwrap().file_name())
        .collect();
    assert_eq!(held, ["bump@2"]);
}

/// The package at version 2, and each transition of its statechart: a pass
/// and exit 4 go to `landing`, exit 4 read before any other failure.
#[test]
fn bump_kind_reads_as_flume_reads_it() {
    let held: Identity = "headwater/bump@2".parse().unwrap();
    let read = read_package_dir(&package(), &held).unwrap();
    assert_eq!(read.identity, held);
    let kind = read.kind.statechart().expect("one statechart kind");
    assert_eq!(kind.name(), "bump");
    assert_eq!(kind.version(), 2);
    assert!(kind.lands);

    let text = std::fs::read_to_string(package().join("kind.toml")).unwrap();
    let declared: toml::Table = toml::from_str(&text).unwrap();
    let main = &declared["kinds"]["bump"]["regions"]["main"];
    assert_eq!(main["initial"].as_str(), Some("move"));
    let states = main["states"].as_table().unwrap();
    let mut names: Vec<&String> = states.keys().collect();
    names.sort();
    assert_eq!(names, vec!["carry", "fix", "landing", "move"]);

    let moves = &states["move"];
    assert_eq!(moves["machine"].as_str(), Some("command"));
    assert_eq!(
        moves["params"]["command"],
        value(r#"["headwater", "bump", "{{params}}"]"#)
    );
    assert_eq!(moves["params"]["max_send_backs"].as_integer(), Some(1));
    assert_eq!(
        moves["transitions"],
        value(
            r#"[{ when = { final = "passed" }, to = "landing" },
                { when = { ev = "stage.exit", is = 4 }, to = "landing" },
                { when = { final = "failed" }, to = "carry" }]"#
        )
    );

    for (stage, deliverable, prompt) in [
        ("carry", "report:{{state}}/carry.md", "prompts/carry.md"),
        ("fix", "commits", "prompts/fix.md"),
    ] {
        let state = &states[stage];
        assert_eq!(state["machine"].as_str(), Some("stage"), "{stage}");
        let params = &state["params"];
        assert_eq!(params["agents"], value("[{}]"), "{stage}: one agent");
        assert_eq!(
            params["deliverables"],
            value(&format!("[\"{deliverable}\"]")),
            "{stage}"
        );
        assert_eq!(prompt_inside(params), prompt);
        assert_eq!(
            state["transitions"],
            value(r#"[{ when = { final = "passed" }, to = "landing" }]"#),
            "{stage}"
        );
    }

    let landing = &states["landing"];
    assert_eq!(landing["final"].as_bool(), Some(true));
    assert_eq!(
        landing["transitions"],
        value(r#"[{ when = { ev = "place.submission", is = "failed" }, to = "fix" }]"#)
    );
}
