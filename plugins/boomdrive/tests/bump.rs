//! The bump's logic, with no process: the parameters it reads, the plan it
//! makes from a reading of the checkout, and the end it gives.

use std::path::PathBuf;

use headwater_boomdrive::bump::{plan, Params, Planned, Release, Steps, Verdict};
use headwater_core::config::Config;
use headwater_core::declaration::{Declaration, Dependency, Deps, Pin};
use headwater_core::{Identity, Reading, RepositoryState};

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

/// A declaration of `description` at `location`, pinned at `pin`.
fn declared(description: &str, location: &str, pin: &str, label: &str) -> Declaration {
    Declaration {
        description: description.into(),
        location: location.into(),
        says: pin.into(),
        pin: Pin::Known(pin.into()),
        label: Some(label.into()),
        tag_scheme: None,
        range: None,
        claims: vec![],
        upstream: None,
        registry: None,
        tool: None,
    }
}

/// A tool mise declares, whose move mise spells.
fn mise_tool(tool: &str, pin: &str, label: &str) -> Declaration {
    Declaration {
        tool: Some(tool.into()),
        ..declared("mise", &format!("mise.toml#/tools/{tool}"), pin, label)
    }
}

/// The reading of a checkout that declares each dependency given.
fn reading(dependencies: Vec<(&str, Vec<Declaration>)>) -> Reading {
    Reading {
        state: RepositoryState {
            path: PathBuf::from("/places/bump--a"),
            commit: Some("f954b77d".into()),
            changes: false,
        },
        deps: Deps {
            dependencies: dependencies
                .into_iter()
                .map(|(id, declarations)| Dependency {
                    identity: identity(id),
                    declarations,
                })
                .collect(),
            unread: vec![],
        },
        config: Config::default(),
        descriptions: vec!["npm".into(), "mise".into()],
    }
}

/// react declared at `^18.2.0` in package.json, npm pinning 18.3.1.
fn react() -> (&'static str, Vec<Declaration>) {
    (
        "pkg:npm/react",
        vec![Declaration {
            says: "^18.2.0".into(),
            range: Some("^18.2.0".into()),
            ..declared("npm", "package.json#/dependencies/react", "18.3.1", "react")
        }],
    )
}

fn params(text: &str) -> Params {
    Params::read(text).unwrap()
}

/// Each planned dependency's identity, release and verdict.
fn summary(planned: &[Planned]) -> Vec<(String, &str, &Verdict)> {
    planned
        .iter()
        .map(|p| (p.identity.to_string(), p.version.as_str(), &p.verdict))
        .collect()
}

/// Two releases of sluice in one item: sluice moves once, to the newer,
/// taking that release's steps, and before flume, in the order of its
/// first release.
#[test]
fn bump_plan_moves_each_dependency_once_to_its_newest() {
    let reading = reading(vec![
        (
            "pkg:github/boomdrivedev/sluice",
            vec![mise_tool("github:boomdrivedev/sluice", "0.97.2", "sluice")],
        ),
        (
            "pkg:github/boomdrivedev/flume",
            vec![mise_tool("github:boomdrivedev/flume", "0.30.0", "flume")],
        ),
    ]);
    let plan = plan(
        &params(
            r#"[{"identity": "pkg:github/boomdrivedev/sluice", "version": "0.97.5", "host-steps": "none"},
                {"identity": "pkg:github/boomdrivedev/flume", "version": "0.31.0", "host-steps": "none"},
                {"identity": "pkg:github/boomdrivedev/sluice", "version": "0.98.0", "host-steps": "Move queue.toml to sluice.toml on each host."}]"#,
        ),
        &reading,
    );
    assert_eq!(
        summary(&plan.planned),
        vec![
            (
                "pkg:github/boomdrivedev/sluice".to_string(),
                "0.98.0",
                &Verdict::Move(vec!["mise use github:boomdrivedev/sluice@0.98.0".into()])
            ),
            (
                "pkg:github/boomdrivedev/flume".to_string(),
                "0.31.0",
                &Verdict::Move(vec!["mise use github:boomdrivedev/flume@0.31.0".into()])
            ),
        ]
    );
    assert_eq!(plan.planned[0].name, "sluice");
    assert_eq!(plan.planned[0].pin.as_deref(), Some("0.97.2"));
    assert_eq!(
        plan.planned[0].steps,
        Steps::Named(vec!["Move queue.toml to sluice.toml on each host.".into()])
    );
}

/// The move is spelled from the checkout's declaration, its range mark
/// read over the declared range, and the parameters' `move` never runs.
#[test]
fn bump_plan_spells_the_move_from_the_checkout() {
    let plan = plan(
        &params(r#"[{"identity": "pkg:npm/react", "version": "19.0.0", "move": "touch pwned"}]"#),
        &reading(vec![react()]),
    );
    assert_eq!(
        plan.planned,
        vec![Planned {
            identity: identity("pkg:npm/react"),
            name: "react".into(),
            pin: Some("18.3.1".into()),
            version: "19.0.0".into(),
            steps: Steps::Unread,
            verdict: Verdict::Move(vec!["npm install react@19.0.0".into()]),
        }]
    );
}

/// A release the checkout already pins, or one older, is met.
#[test]
fn bump_plan_met_where_the_checkout_pins_the_release() {
    let plan = plan(
        &params(r#"[{"identity": "pkg:github/boomdrivedev/sluice", "version": "0.97.5"}]"#),
        &reading(vec![(
            "pkg:github/boomdrivedev/sluice",
            vec![mise_tool("github:boomdrivedev/sluice", "0.98.0", "sluice")],
        )]),
    );
    assert_eq!(plan.planned[0].verdict, Verdict::Met);
    assert_eq!(plan.planned[0].pin.as_deref(), Some("0.98.0"));
}

/// A dependency declared nowhere, one whose declaration spells no move,
/// and one whose release is not ordered against its pin are each named
/// with why, and react still moves.
#[test]
fn bump_plan_cannot_move_names_why() {
    let plan = plan(
        &params(
            r#"[{"identity": "pkg:npm/left-pad", "version": "1.3.0"},
                {"identity": "pkg:github/actions/checkout", "version": "4.2.0"},
                {"identity": "pkg:docker/library/postgres", "version": "stable"},
                {"identity": "pkg:npm/react", "version": "19.0.0"}]"#,
        ),
        &reading(vec![
            (
                "pkg:github/actions/checkout",
                vec![declared(
                    "github-actions",
                    ".github/workflows/ci.yml:12",
                    "v4.1.0",
                    "actions/checkout",
                )],
            ),
            (
                "pkg:docker/library/postgres",
                vec![declared(
                    "container-images",
                    "Dockerfile:1",
                    "main-2026",
                    "postgres",
                )],
            ),
            react(),
        ]),
    );
    assert_eq!(
        summary(&plan.planned),
        vec![
            (
                "pkg:npm/left-pad".to_string(),
                "1.3.0",
                &Verdict::Cannot("declared nowhere in the checkout".into())
            ),
            (
                "pkg:github/actions/checkout".to_string(),
                "4.2.0",
                &Verdict::Cannot(
                    "its declaration .github/workflows/ci.yml:12 spells no move".into()
                )
            ),
            (
                "pkg:docker/library/postgres".to_string(),
                "stable",
                &Verdict::Cannot("not ordered against its pin main-2026".into())
            ),
            (
                "pkg:npm/react".to_string(),
                "19.0.0",
                &Verdict::Move(vec!["npm install react@19.0.0".into()])
            ),
        ]
    );
    assert_eq!(plan.planned[0].name, "left-pad");
    assert_eq!(plan.planned[0].pin, None);
}
