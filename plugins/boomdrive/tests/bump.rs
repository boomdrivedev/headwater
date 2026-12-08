//! The bump's logic, with no process: the parameters it reads, the plan it
//! makes from a reading of the checkout, and the end it gives.

use headwater_boomdrive::bump::{Params, Release, Steps};
use headwater_core::Identity;

fn identity(text: &str) -> Identity {
    Identity::parse(text).unwrap()
}

/// The spec's two releases: react with no step by hand, and sluice, its
/// capture carrying no `host-steps`, with its notes unread. Every other
/// fact is read as nothing.
#[test]
fn bump_params_read_two_releases() {
    let params = Params::read(
        r#"[{"identity": "pkg:npm/react", "version": "19.0.0", "level": "major", "host-steps": "none", "move": "touch pwned"},
            {"identity": "pkg:github/boomdrivedev/sluice", "version": "0.98.0"}]"#,
    )
    .unwrap();
    assert_eq!(
        params,
        Params {
            releases: vec![
                Release {
                    identity: identity("pkg:npm/react"),
                    version: "19.0.0".into(),
                    steps: Steps::None,
                },
                Release {
                    identity: identity("pkg:github/boomdrivedev/sluice"),
                    version: "0.98.0".into(),
                    steps: Steps::Unread,
                },
            ]
        }
    );
}

/// weir spells a fact of one value as the value, so one step by hand
/// comes as its text, and several as a list.
#[test]
fn bump_params_read_one_step_as_its_text() {
    let params = Params::read(
        r#"[{"identity": "pkg:github/boomdrivedev/sluice", "version": "0.98.0", "host-steps": "Move queue.toml to sluice.toml on each host."},
            {"identity": "pkg:github/boomdrivedev/flume", "version": "0.31.0", "host-steps": ["Stop flume.", "Start flume."]},
            {"identity": "pkg:npm/zod", "version": "3.23.8", "host-steps": "unread"}]"#,
    )
    .unwrap();
    let steps: Vec<&Steps> = params.releases.iter().map(|r| &r.steps).collect();
    assert_eq!(
        steps,
        vec![
            &Steps::Named(vec!["Move queue.toml to sluice.toml on each host.".into()]),
            &Steps::Named(vec!["Stop flume.".into(), "Start flume.".into()]),
            &Steps::Unread,
        ]
    );
}

/// Each kind of refusal, its words compared whole
/// (`wrong-input-is-one-table-of-cases-for-each-input`).
#[test]
fn bump_params_refused_each_kind() {
    let react = r#""identity": "pkg:npm/react""#;
    let cases: Vec<(String, &str)> = vec![
        (
            "react@19.0.0".into(),
            "params: not JSON: expected value at line 1 column 1",
        ),
        (
            format!("{{{react}, \"version\": \"19.0.0\"}}"),
            "params: not a list of fact objects, one for each release",
        ),
        ("[]".into(), "params: a list of no releases"),
        ("[3]".into(), "params[0]: not a fact object"),
        (
            r#"[{"version": "19.0.0"}]"#.into(),
            "params[0].identity: absent",
        ),
        (
            r#"[{"identity": 3, "version": "19.0.0"}]"#.into(),
            "params[0].identity: not text",
        ),
        (
            r#"[{"identity": "react", "version": "19.0.0"}]"#.into(),
            "params[0].identity: react is no Package URL headwater reads",
        ),
        (format!("[{{{react}}}]"), "params[0].version: absent"),
        (
            format!("[{{{react}, \"version\": 19}}]"),
            "params[0].version: not text",
        ),
        (
            format!("[{{{react}, \"version\": \"\"}}]"),
            "params[0].version: empty",
        ),
        (
            format!("[{{{react}, \"version\": \"19.0.0\"}}, {{{react}, \"version\": \"1.0.0;rm -rf ~\"}}]"),
            "params[1].version: 1.0.0;rm -rf ~ holds ';', and a version holds only ASCII letters, digits and . + - _ ~",
        ),
        (
            format!("[{{{react}, \"version\": \"19.0.0\", \"host-steps\": 3}}]"),
            "params[0].host-steps: neither none, unread, a step nor a list of steps",
        ),
        (
            format!("[{{{react}, \"version\": \"19.0.0\", \"host-steps\": []}}]"),
            "params[0].host-steps: a list of no steps, where none says there is none",
        ),
        (
            format!("[{{{react}, \"version\": \"19.0.0\", \"host-steps\": [\"Stop it.\", 3]}}]"),
            "params[0].host-steps[1]: not text",
        ),
    ];
    for (text, words) in cases {
        let refused = Params::read(&text).expect_err(&text);
        assert_eq!(refused.to_string(), words, "the parameters {text}");
    }
}
