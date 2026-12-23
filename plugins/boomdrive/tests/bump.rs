//! The bump's logic, with no process: the parameters it reads, the plan it
//! makes from a reading of the checkout, and the end it gives.

use std::path::PathBuf;

use headwater_boomdrive::bump::{
    asks, hold_to_heads, plan, End, Ended, Head, Outcome, Params, Planned, Release, Steps, Verdict,
};
use headwater_core::config::{CommitType, Config, DependencyChannel};
use headwater_core::declaration::{Declaration, Dependency, Deps, Pin};
use headwater_core::{Identity, Reading, RepositoryState, Rules, TagScheme};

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
        revision: None,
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
            rules: Rules::Semver,
            steps: Steps::Unread,
            verdict: Verdict::Move(vec!["npm install react@19.0.0".into()]),
            commit: CommitType::Chore,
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

/// An outcome of `id`, planned from `pin` to `version` with `steps`.
fn outcome(id: &str, pin: Option<&str>, version: &str, steps: Steps, end: End) -> Outcome {
    let identity = identity(id);
    Outcome {
        planned: Planned {
            name: identity.name().to_string(),
            identity,
            pin: pin.map(str::to_string),
            version: version.into(),
            rules: Rules::Semver,
            steps,
            verdict: match &end {
                End::Moved(moves) => Verdict::Move(moves.clone()),
                End::Met => Verdict::Met,
                End::NotMoved(why) => Verdict::Cannot(why.clone()),
            },
            commit: CommitType::Chore,
        },
        end,
    }
}

fn react_moved(steps: Steps) -> Outcome {
    outcome(
        "pkg:npm/react",
        Some("18.3.1"),
        "19.0.0",
        steps,
        End::Moved(vec!["npm install react@19.0.0".into()]),
    )
}

fn sluice_moved() -> Outcome {
    outcome(
        "pkg:github/boomdrivedev/sluice",
        Some("0.97.2"),
        "0.98.0",
        Steps::Named(vec!["Move queue.toml to sluice.toml on each host.".into()]),
        End::Moved(vec!["mise use github:boomdrivedev/sluice@0.98.0".into()]),
    )
}

fn left_pad_not_moved() -> Outcome {
    outcome(
        "pkg:npm/left-pad",
        None,
        "1.3.0",
        Steps::None,
        End::NotMoved("declared nowhere in the checkout".into()),
    )
}

fn flume_met() -> Outcome {
    outcome(
        "pkg:github/boomdrivedev/flume",
        Some("0.31.0"),
        "0.31.0",
        Steps::None,
        End::Met,
    )
}

/// A line for each dependency, then each step by hand of each moved one
/// and each whose notes are unread, then the count, as design D5 gives
/// them.
#[test]
fn bump_end_lines_name_each_dependency_and_step() {
    let ended = Ended::Ran(vec![
        react_moved(Steps::Unread),
        flume_met(),
        left_pad_not_moved(),
        sluice_moved(),
    ]);
    assert_eq!(
        ended.lines(),
        vec![
            "moved pkg:npm/react from 18.3.1 to 19.0.0: npm install react@19.0.0",
            "met pkg:github/boomdrivedev/flume: the checkout pins 0.31.0",
            "not moved pkg:npm/left-pad 1.3.0: declared nowhere in the checkout",
            "moved pkg:github/boomdrivedev/sluice from 0.97.2 to 0.98.0: mise use github:boomdrivedev/sluice@0.98.0",
            "step by hand for pkg:github/boomdrivedev/sluice 0.98.0: Move queue.toml to sluice.toml on each host.",
            "notes unread for pkg:npm/react 19.0.0: a release since the pin may name a step by hand",
            "headwater bump: 2 moved, 1 met, 1 not moved, 2 with a step by hand",
        ]
    );
}

/// Each exit as the spec's scenarios give them, and the last line's
/// count.
#[test]
fn bump_end_exit_follows_each_end() {
    let zod_moved = outcome(
        "pkg:npm/zod",
        Some("3.22.0"),
        "3.23.8",
        Steps::None,
        End::Moved(vec!["npm install zod@3.23.8".into()]),
    );
    let cases: Vec<(Ended, u8, &str)> = vec![
        (
            Ended::Ran(vec![react_moved(Steps::None), zod_moved]),
            0,
            "headwater bump: 2 moved, 0 met, 0 not moved, 0 with a step by hand",
        ),
        (
            Ended::Ran(vec![react_moved(Steps::None), left_pad_not_moved()]),
            1,
            "headwater bump: 1 moved, 0 met, 1 not moved, 0 with a step by hand",
        ),
        (
            Ended::Refused("params: a list of no releases".into()),
            2,
            "headwater bump: 0 moved, 0 met, 0 not moved, 0 with a step by hand",
        ),
        (
            Ended::Ran(vec![sluice_moved(), flume_met()]),
            3,
            "headwater bump: 1 moved, 1 met, 0 not moved, 1 with a step by hand",
        ),
        (
            Ended::Ran(vec![flume_met()]),
            4,
            "headwater bump: 0 moved, 1 met, 0 not moved, 0 with a step by hand",
        ),
    ];
    for (ended, exit, count) in cases {
        assert_eq!(ended.exit(), exit, "{ended:?}");
        assert_eq!(ended.lines().last().unwrap(), count, "{ended:?}");
    }
    assert_eq!(
        Ended::Refused("params: a list of no releases".into()).lines()[0],
        "refused params: a list of no releases"
    );
}

/// The binding that holds sluice to timber's `stable` and names react on
/// no channel.
const SLUICE_ON_STABLE: &str =
    "[[timber]]\nidentities = [\"pkg:github/boomdrivedev/sluice\"]\nchannel = \"stable\"\n";

fn stable() -> DependencyChannel {
    DependencyChannel::Timber {
        channel: "stable".into(),
        component: None,
    }
}

/// sluice, which mise pins at `pin`, and react, under a binding that holds
/// sluice to timber's `stable`.
fn sluice_and_react(pin: &str) -> headwater_core::Reading {
    let mut reading = reading(vec![
        (
            "pkg:github/boomdrivedev/sluice",
            vec![mise_tool("github:boomdrivedev/sluice", pin, "sluice")],
        ),
        react(),
    ]);
    reading.config = Config::parse(SLUICE_ON_STABLE).unwrap();
    reading
}

const SLUICE_AND_REACT: &str = r#"[{"identity": "pkg:github/boomdrivedev/sluice", "version": "0.98.0", "host-steps": "none"},
    {"identity": "pkg:npm/react", "version": "19.0.0", "host-steps": "none"}]"#;

fn stable_at(head: Result<Option<&str>, &str>) -> Vec<Head> {
    vec![Head {
        identity: identity("pkg:github/boomdrivedev/sluice"),
        channel: stable(),
        head: head.map(|h| h.map(str::to_string)).map_err(str::to_string),
    }]
}

/// The bump asks `stable`'s head of sluice alone, never of react, and a
/// move to that head stands.
#[test]
fn dependency_channel_a_move_to_the_head_stands() {
    let reading = sluice_and_react("0.97.2");
    let planned = plan(&params(SLUICE_AND_REACT), &reading);
    let asked = asks(&planned, &reading);
    assert_eq!(asked.len(), 1);
    assert_eq!(
        asked[0].identity,
        identity("pkg:github/boomdrivedev/sluice")
    );
    assert_eq!(asked[0].channel, stable());
    let held = hold_to_heads(planned.clone(), &stable_at(Ok(Some("0.98.0"))));
    assert_eq!(held, planned);
    assert_eq!(
        held.planned[0].verdict,
        Verdict::Move(vec!["mise use github:boomdrivedev/sluice@0.98.0".into()])
    );
}

/// sluice's declaration states a calendar version, as a watch list's
/// `calendar = true` does, and `stable`'s head spells 2026.12.5 otherwise
/// than the parameters do: by its calendar rules, which the check reads it
/// by, the head is the release, so the move stands.
#[test]
fn dependency_channel_a_calendar_release_spelled_otherwise_than_its_head_stands() {
    let mut reading = sluice_and_react("2026.10.10");
    reading.deps.dependencies[0].declarations[0].tag_scheme = Some(TagScheme {
        prefix: "v".into(),
        calendar: true,
    });
    let planned = plan(
        &params(
            r#"[{"identity": "pkg:github/boomdrivedev/sluice", "version": "2026.12.5", "host-steps": "none"}]"#,
        ),
        &reading,
    );
    assert_eq!(planned.planned[0].rules, Rules::Calendar);
    assert_eq!(
        planned.planned[0].verdict,
        Verdict::Move(vec!["mise use github:boomdrivedev/sluice@2026.12.5".into()])
    );
    for head in ["2026.12.05", "2026.12.5.0"] {
        let held = hold_to_heads(planned.clone(), &stable_at(Ok(Some(head))));
        assert_eq!(held, planned, "the head {head}");
    }
}

/// `stable` moved back to 0.97.5 after the capture: sluice is not moved,
/// naming the head, and react still moves.
#[test]
fn dependency_channel_a_release_behind_a_moved_channel_is_not_moved() {
    let reading = sluice_and_react("0.97.2");
    let held = hold_to_heads(
        plan(&params(SLUICE_AND_REACT), &reading),
        &stable_at(Ok(Some("0.97.5"))),
    );
    assert_eq!(
        held.planned[0].verdict,
        Verdict::Cannot(
            "its dependency channel, timber stable, has its head at 0.97.5, not 0.98.0".into()
        )
    );
    assert!(matches!(held.planned[1].verdict, Verdict::Move(_)));
}

/// Nothing answers at timber's address: sluice is not moved, naming the
/// address, and the bump goes on with react.
#[test]
fn dependency_channel_an_unreached_channel_is_not_moved() {
    let reading = sluice_and_react("0.97.2");
    let down = "timber's serving process at 127.0.0.1:7420 did not answer: connection refused";
    let held = hold_to_heads(
        plan(&params(SLUICE_AND_REACT), &reading),
        &stable_at(Err(down)),
    );
    let Verdict::Cannot(why) = &held.planned[0].verdict else {
        panic!("sluice moves: {:?}", held.planned[0])
    };
    assert!(why.contains("127.0.0.1:7420"), "{why}");
    assert!(matches!(held.planned[1].verdict, Verdict::Move(_)));
}

/// A checkout that pins sluice at 0.98.0 meets the release, and the bump
/// asks no channel about sluice.
#[test]
fn dependency_channel_a_met_dependency_gives_no_move_to_ask_about() {
    let reading = sluice_and_react("0.98.0");
    let planned = plan(&params(SLUICE_AND_REACT), &reading);
    assert_eq!(planned.planned[0].verdict, Verdict::Met);
    assert!(asks(&planned, &reading).is_empty());
}

const SCHEMAS_AT: &str = "3713d3138a934704e357f70c646e2c693f96c8ba";
const STABLE_HEAD: &str = "1a77e0c4d2b3f6a7e8c9d0b1a2f3e4d5c6b7a8f9";

/// The schema sets declared in `devenv.lock`, its lock recording each
/// commit given and `devenv.yaml:15` naming the input at that revision,
/// under a binding that holds schemas to its branch `stable`.
fn schemas_on_stable(commits: &[Option<&str>]) -> Reading {
    let declarations = commits
        .iter()
        .enumerate()
        .map(|(n, commit)| {
            let at = commit.unwrap_or(SCHEMAS_AT);
            Declaration {
                says: format!("github:boomdrivedev/schemas/{at}"),
                pin: Pin::Unknown(format!("the input names the revision {at}, not a tag")),
                claims: vec!["devenv.yaml:15".into()],
                revision: commit.map(str::to_string),
                ..declared(
                    "devenv",
                    &format!(
                        "devenv.lock#/nodes/schemas{}",
                        if n == 0 {
                            String::new()
                        } else {
                            format!("_{n}")
                        }
                    ),
                    at,
                    "schemas",
                )
            }
        })
        .collect();
    let mut reading = reading(vec![("pkg:github/boomdrivedev/schemas", declarations)]);
    reading.config = Config::parse(
        "[[git]]\nidentities = [\"pkg:github/boomdrivedev/schemas\"]\nbranch = \"stable\"\n",
    )
    .unwrap();
    reading
}

fn schemas_at(version: &str) -> Params {
    params(&format!(
        r#"[{{"identity": "pkg:github/boomdrivedev/schemas", "version": "{version}", "host-steps": "none"}}]"#
    ))
}

/// The lock records schemas at the release: the bump meets it, and asks
/// no channel about it.
#[test]
fn branch_pin_plan_meets_schemas_at_the_release() {
    let reading = schemas_on_stable(&[Some(STABLE_HEAD)]);
    let planned = plan(&schemas_at(STABLE_HEAD), &reading);
    assert_eq!(planned.planned[0].verdict, Verdict::Met);
    assert_eq!(planned.planned[0].pin.as_deref(), Some(STABLE_HEAD));
    assert_eq!(planned.planned[0].rules, Rules::None);
    assert!(asks(&planned, &reading).is_empty());
    let met = Ended::Ran(vec![Outcome {
        planned: planned.planned[0].clone(),
        end: End::Met,
    }]);
    assert_eq!(
        met.lines()[0],
        format!("met pkg:github/boomdrivedev/schemas: the checkout pins {STABLE_HEAD}")
    );
}

/// The lock records schemas behind the release: the bump moves it by its
/// devenv move to that commit, asking no order, and asks `stable`'s head.
#[test]
fn branch_pin_plan_moves_schemas_by_its_devenv_move() {
    let reading = schemas_on_stable(&[Some(SCHEMAS_AT)]);
    let planned = plan(&schemas_at(STABLE_HEAD), &reading);
    assert_eq!(planned.planned[0].pin.as_deref(), Some(SCHEMAS_AT));
    assert_eq!(
        planned.planned[0].verdict,
        Verdict::Move(vec![format!(
            r"sed -i.orig -E -e '15s#([/=]){SCHEMAS_AT}([^A-Za-z0-9._@+-]|$)#\1{STABLE_HEAD}\2#' devenv.yaml && rm devenv.yaml.orig && devenv update schemas"
        )])
    );
    let asked = asks(&planned, &reading);
    assert_eq!(asked.len(), 1);
    assert_eq!(
        asked[0].channel,
        DependencyChannel::Git {
            branch: "stable".into()
        }
    );
}

/// Two locks at two commits, or one that records none, leave the pin
/// unknown, and the bump cannot move schemas.
#[test]
fn branch_pin_plan_an_unknown_commit_is_not_moved() {
    for commits in [
        &[Some(SCHEMAS_AT), Some(STABLE_HEAD)][..],
        &[Some(SCHEMAS_AT), None][..],
    ] {
        let reading = schemas_on_stable(commits);
        let planned = plan(&schemas_at(STABLE_HEAD), &reading);
        assert!(
            matches!(&planned.planned[0].verdict, Verdict::Cannot(why) if why.starts_with("its pin is unknown")),
            "{:?}",
            planned.planned[0].verdict
        );
        assert!(asks(&planned, &reading).is_empty());
    }
}

/// `flake.nix` holding each of `lines`' text on its line, and blank lines
/// between.
fn nix_with(lines: &[(usize, String)]) -> String {
    let last = lines.iter().map(|(n, _)| *n).max().unwrap_or(0);
    (1..=last)
        .map(|n| {
            lines
                .iter()
                .find(|(at, _)| *at == n)
                .map_or_else(|| "\n".to_string(), |(_, text)| format!("{text}\n"))
        })
        .collect()
}

/// A `flake.lock` whose root names each of `inputs`, each at the node of
/// its name.
fn lock_of(inputs: &[(&str, serde_json::Value)]) -> String {
    let mut nodes = serde_json::Map::new();
    let mut root = serde_json::Map::new();
    for (name, node) in inputs {
        nodes.insert((*name).to_string(), node.clone());
        root.insert(
            (*name).to_string(),
            serde_json::Value::String((*name).to_string()),
        );
    }
    nodes.insert("root".to_string(), serde_json::json!({"inputs": root}));
    serde_json::json!({"nodes": nodes, "root": "root", "version": 7}).to_string()
}

/// The node of an input on GitHub at `owner/repo`, at the ref `reference`.
fn on_github(owner: &str, repo: &str, reference: &str) -> serde_json::Value {
    serde_json::json!({
        "locked": {"type": "github", "owner": owner, "repo": repo, "rev": "f16039c0a1b2c3d4e5f6a7b8c9d0e1f2a3b4c5d6"},
        "original": {"type": "github", "owner": owner, "repo": repo, "ref": reference}
    })
}

/// The node of a `flake = false` input at the archive `url`.
fn archive(url: &str) -> serde_json::Value {
    serde_json::json!({
        "flake": false,
        "locked": {"narHash": "sha256-AAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAA=", "type": "tarball", "url": url},
        "original": {"type": "tarball", "url": url}
    })
}

/// The address on timber's registry of flume's archive for `system` at
/// `tag`.
fn flume_archive(tag: &str, system: &str) -> String {
    format!("https://registry.timber.dev/boomdrive/boomdrive/boomdrivedev/flume/{tag}/flume-{system}.tar.gz")
}

/// The reading of a checkout whose `flake.lock` and `flake.nix` are
/// `lock` and `nix`, under the binding `binding`, as `read_repository`
/// reads them.
fn flake_reading(lock: &str, nix: &str, binding: &str) -> Reading {
    let config = Config::parse(binding).unwrap();
    let deps = headwater_core::flake::FLAKE
        .read(
            &headwater_core::Files::inline([("flake.lock", lock), ("flake.nix", nix)]),
            &config,
        )
        .unwrap();
    assert!(deps.unread.is_empty(), "{:?}", deps.unread);
    let mut reading = reading(vec![]);
    reading.deps = deps;
    reading.config = config;
    reading.descriptions = vec!["nix-flake".into()];
    reading
}

/// sluice at `v0.97.2`, its URL on line 42 of `flake.nix`, held to
/// `stable`: the bump attests the tag `stable`'s head spells, `v0.97.5`,
/// and asks `stable` about sluice.
#[test]
fn archive_input_plan_moves_a_flake_input_at_a_tag_on_stable() {
    let reading = flake_reading(
        &lock_of(&[("sluice", on_github("boomdrivedev", "sluice", "v0.97.2"))]),
        &nix_with(&[(
            42,
            "    sluice.url = \"github:boomdrivedev/sluice/v0.97.2\";".into(),
        )]),
        SLUICE_ON_STABLE,
    );
    let planned = plan(
        &params(
            r#"[{"identity": "pkg:github/boomdrivedev/sluice", "version": "0.97.5", "host-steps": "none"}]"#,
        ),
        &reading,
    );
    assert_eq!(
        planned.planned[0].verdict,
        Verdict::Move(vec![
            r"sed -i.orig -E -e '42s#([/=])v0\.97\.2([^A-Za-z0-9._@+-]|$)#\1v0.97.5\2#' flake.nix && rm flake.nix.orig && nix flake lock".into()
        ])
    );
    let asked = asks(&planned, &reading);
    assert_eq!(asked.len(), 1);
    assert_eq!(
        asked[0].identity,
        identity("pkg:github/boomdrivedev/sluice")
    );
    assert_eq!(asked[0].channel, stable());
}

/// cli at `v1.2.3`, claimed at `flake.nix:4`, on no channel: no tag is
/// attested, so its input spells no move, and no channel is asked.
#[test]
fn archive_input_plan_a_flake_input_on_no_channel_spells_no_move() {
    let reading = flake_reading(
        &lock_of(&[("cli", on_github("acme", "cli", "v1.2.3"))]),
        &nix_with(&[(4, "    cli.url = \"github:acme/cli/v1.2.3\";".into())]),
        SLUICE_ON_STABLE,
    );
    assert_eq!(
        reading
            .config
            .dependency_channel(&identity("pkg:github/acme/cli")),
        None
    );
    let planned = plan(
        &params(
            r#"[{"identity": "pkg:github/acme/cli", "version": "1.3.0", "host-steps": "none"}]"#,
        ),
        &reading,
    );
    assert_eq!(
        planned.planned[0].verdict,
        Verdict::Cannot("its declaration flake.lock#/nodes/cli spells no move".into())
    );
    assert!(asks(&planned, &reading).is_empty());
}

/// flume's source at `v0.56.0` on line 40 and its archives for three
/// systems on lines 44, 48 and 52, held to `stable` by the family's
/// prefix: the bump moves each input from `v0.56.0` to `v0.57.0`, in the
/// lock's order.
#[test]
fn archive_input_plan_moves_flumes_source_and_archives_in_the_locks_order() {
    let systems = [
        (44, "aarch64-darwin"),
        (48, "aarch64-linux"),
        (52, "x86_64-linux"),
    ];
    let names: Vec<String> = systems.iter().map(|(_, s)| format!("flume-{s}")).collect();
    let mut inputs = vec![("flume", on_github("boomdrivedev", "flume", "v0.56.0"))];
    let mut lines = vec![(
        40,
        "    flume.url = \"github:boomdrivedev/flume/v0.56.0\";".to_string(),
    )];
    for (name, (line, system)) in names.iter().zip(systems) {
        let url = flume_archive("v0.56.0", system);
        inputs.push((name.as_str(), archive(&url)));
        lines.push((line, format!("      url = \"{url}\";")));
    }
    let reading = flake_reading(
        &lock_of(&inputs),
        &nix_with(&lines),
        "[[timber]]\nprefixes = [\"pkg:github/boomdrivedev/\"]\nchannel = \"stable\"\n",
    );
    let planned = plan(
        &params(
            r#"[{"identity": "pkg:github/boomdrivedev/flume", "version": "0.57.0", "host-steps": "none"}]"#,
        ),
        &reading,
    );
    let moves: Vec<String> = [40, 44, 48, 52]
        .iter()
        .map(|line| {
            format!(
                r"sed -i.orig -E -e '{line}s#([/=])v0\.56\.0([^A-Za-z0-9._@+-]|$)#\1v0.57.0\2#' flake.nix && rm flake.nix.orig && nix flake lock"
            )
        })
        .collect();
    assert_eq!(planned.planned[0].pin.as_deref(), Some("0.56.0"));
    assert_eq!(planned.planned[0].verdict, Verdict::Move(moves));
    let asked = asks(&planned, &reading);
    assert_eq!(asked.len(), 1);
    assert_eq!(asked[0].channel, stable());
}

/// The address on timber's registry of the closed `boomdrive` binary for
/// `aarch64-darwin` at `tag`: a file of boomdrive-cloud's component
/// `boomdrive`, named for the component, not the repository.
fn closed_binary(tag: &str) -> String {
    format!("https://registry.timber.dev/boomdrive/boomdrive/boomdrivedev/boomdrive-cloud/{tag}/boomdrive-aarch64-darwin.tar.gz")
}

/// The closed binary at `boomdrive-v1.4.0`, claimed at `flake.nix:60`,
/// held to `stable` of boomdrive-cloud's component `boomdrive`: the bump
/// attests the tag `stable`'s head spells, `boomdrive-v1.5.0`, and asks
/// `stable` of `boomdrive` about boomdrive-cloud.
#[test]
fn component_archive_plan_moves_the_closed_binary_on_stable() {
    let url = closed_binary("boomdrive-v1.4.0");
    let reading = flake_reading(
        &lock_of(&[("boomdrive-aarch64-darwin", archive(&url))]),
        &nix_with(&[(60, format!("      url = \"{url}\";"))]),
        "[[timber]]\nidentities = [\"pkg:github/boomdrivedev/boomdrive-cloud\"]\nchannel = \"stable\"\ncomponent = \"boomdrive\"\n",
    );
    let planned = plan(
        &params(
            r#"[{"identity": "pkg:github/boomdrivedev/boomdrive-cloud", "version": "1.5.0", "host-steps": "none"}]"#,
        ),
        &reading,
    );
    assert_eq!(planned.planned[0].pin.as_deref(), Some("1.4.0"));
    assert_eq!(
        planned.planned[0].verdict,
        Verdict::Move(vec![
            r"sed -i.orig -E -e '60s#([/=])boomdrive-v1\.4\.0([^A-Za-z0-9._@+-]|$)#\1boomdrive-v1.5.0\2#' flake.nix && rm flake.nix.orig && nix flake lock".into()
        ])
    );
    let asked = asks(&planned, &reading);
    assert_eq!(asked.len(), 1);
    assert_eq!(
        asked[0].identity,
        identity("pkg:github/boomdrivedev/boomdrive-cloud")
    );
    assert_eq!(
        asked[0].channel,
        DependencyChannel::Timber {
            channel: "stable".into(),
            component: Some("boomdrive".into()),
        }
    );
}

/// flume's source on line 40 and its archive for `aarch64-darwin` on line
/// 44, held to `stable` by the family's prefix, beside a third party,
/// `pkg:github/acme/cli` at `v1.2.3` on line 4, which no entry names: the
/// bump moves flume's two lines alone, names cli not moved, and asks
/// `stable` about flume alone.
#[test]
fn component_archive_plan_a_third_partys_input_at_a_tag_is_not_moved() {
    let url = flume_archive("v0.56.0", "aarch64-darwin");
    let reading = flake_reading(
        &lock_of(&[
            ("cli", on_github("acme", "cli", "v1.2.3")),
            ("flume", on_github("boomdrivedev", "flume", "v0.56.0")),
            ("flume-aarch64-darwin", archive(&url)),
        ]),
        &nix_with(&[
            (4, "    cli.url = \"github:acme/cli/v1.2.3\";".into()),
            (
                40,
                "    flume.url = \"github:boomdrivedev/flume/v0.56.0\";".into(),
            ),
            (44, format!("      url = \"{url}\";")),
        ]),
        "[[timber]]\nprefixes = [\"pkg:github/boomdrivedev/\"]\nchannel = \"stable\"\n",
    );
    let planned = plan(
        &params(
            r#"[{"identity": "pkg:github/boomdrivedev/flume", "version": "0.57.0", "host-steps": "none"},
                {"identity": "pkg:github/acme/cli", "version": "1.3.0", "host-steps": "none"}]"#,
        ),
        &reading,
    );
    let flume_moves: Vec<String> = [40, 44]
        .iter()
        .map(|line| {
            format!(
                r"sed -i.orig -E -e '{line}s#([/=])v0\.56\.0([^A-Za-z0-9._@+-]|$)#\1v0.57.0\2#' flake.nix && rm flake.nix.orig && nix flake lock"
            )
        })
        .collect();
    assert_eq!(
        summary(&planned.planned),
        vec![
            (
                "pkg:github/boomdrivedev/flume".to_string(),
                "0.57.0",
                &Verdict::Move(flume_moves)
            ),
            (
                "pkg:github/acme/cli".to_string(),
                "1.3.0",
                &Verdict::Cannot("its declaration flake.lock#/nodes/cli spells no move".into())
            ),
        ]
    );
    let asked = asks(&planned, &reading);
    assert_eq!(asked.len(), 1);
    assert_eq!(asked[0].identity, identity("pkg:github/boomdrivedev/flume"));
    assert_eq!(asked[0].channel, stable());
}
