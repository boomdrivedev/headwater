//! The bump's logic, with no process: the parameters it reads, the plan it
//! makes from a reading of the checkout, and the end it gives.

use std::collections::BTreeMap;
use std::path::{Component, Path, PathBuf};

use headwater_boomdrive::bump::{
    self, asks, End, Ended, Head, Outcome, Params, Plan, Planned, Release, Steps, Verdict,
};
use headwater_core::config::{CommitType, Config, DependencyChannel};
use headwater_core::declaration::{Declaration, Dependency, Deps, Pin};
use headwater_core::release_files::{FileAnswer, FileAnswers};
use headwater_core::seams::{ComponentNotes, NotesAnswer};
use headwater_core::{Identity, Reading, RepositoryState, Rules, TagScheme};
use proptest::prelude::*;

/// The time of each plan here.
const NOW: &str = "2026-12-24T09:02:00Z";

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
            ],
            folder: None,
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

/// Each release names the one folder that the bump is for, or none does.
#[test]
fn folder_params_read_one_folder() {
    let both = params(
        r#"[{"identity": "pkg:github/acme/forge", "version": "1.5.0", "folder": "playgrounds/next"},
            {"identity": "pkg:github/acme/anvil", "version": "2.1.0", "folder": "playgrounds/next"}]"#,
    );
    assert_eq!(both.releases.len(), 2);
    assert_eq!(both.folder.as_deref(), Some("playgrounds/next"));
    let none = params(r#"[{"identity": "pkg:github/acme/forge", "version": "1.5.0"}]"#);
    assert_eq!(none.folder, None);
}

proptest! {
    /// Whatever text a launch gives as its folder, one that is read is a path
    /// down from the checkout, spelled with nothing to normalise.
    #[test]
    fn folder_params_never_leave_the_checkout(
        parts in prop::collection::vec(
            prop::sample::select(vec!["..", ".", "", "/", "\n", "playgrounds", "next"]),
            0..6,
        ),
        between in prop::sample::select(vec!["/", ""]),
    ) {
        let text = parts.join(between);
        let given = serde_json::json!([
            {"identity": "pkg:github/acme/forge", "version": "1.5.0", "folder": text}
        ]);
        if let Ok(params) = Params::read(&given.to_string()) {
            let folder = params.folder.unwrap();
            prop_assert_eq!(&folder, &text);
            prop_assert!(!folder.contains(char::is_control));
            let names: Option<Vec<&str>> = Path::new(&folder)
                .components()
                .map(|part| match part {
                    Component::Normal(name) => name.to_str(),
                    _ => None,
                })
                .collect();
            prop_assert_eq!(names.map(|names| names.join("/")), Some(folder.clone()));
        }
    }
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
        (in_folders(&["3"]), "params[0].folder: not text"),
        (
            in_folders(&[r#""""#]),
            r#"params[0].folder: "" is no path of a folder inside the checkout, such as playgrounds/next"#,
        ),
        (
            in_folders(&[r#""playgrounds//next""#]),
            r#"params[0].folder: "playgrounds//next" is no path of a folder inside the checkout, such as playgrounds/next"#,
        ),
        (
            in_folders(&[r#""./next""#]),
            r#"params[0].folder: "./next" is no path of a folder inside the checkout, such as playgrounds/next"#,
        ),
        (
            in_folders(&[r#""../next""#]),
            r#"params[0].folder: "../next" is no path of a folder inside the checkout, such as playgrounds/next"#,
        ),
        (
            in_folders(&[r#""/playgrounds/next""#]),
            r#"params[0].folder: "/playgrounds/next" is no path of a folder inside the checkout, such as playgrounds/next"#,
        ),
        (
            in_folders(&[r#""playgrounds/next/""#]),
            r#"params[0].folder: "playgrounds/next/" is no path of a folder inside the checkout, such as playgrounds/next"#,
        ),
        (
            in_folders(&[r#""playgrounds\nnext""#]),
            r#"params[0].folder: "playgrounds\nnext" is no path of a folder inside the checkout, such as playgrounds/next"#,
        ),
        (
            in_folders(&[r#""playgrounds/next""#, r#""playgrounds/beta""#]),
            r#"params[1].folder: "playgrounds/beta", and params[0] names "playgrounds/next": a bump is for one folder"#,
        ),
        (
            in_folders(&[r#""playgrounds/next""#, ""]),
            r#"params[1].folder: absent, and params[0] names "playgrounds/next": a bump is for one folder"#,
        ),
        (
            in_folders(&["", r#""playgrounds/beta""#]),
            r#"params[1].folder: "playgrounds/beta", and params[0] names none: a bump is for one folder"#,
        ),
    ];
    for (text, words) in cases {
        let refused = Params::read(&text).expect_err(&text);
        assert_eq!(refused.to_string(), words, "the parameters {text}");
    }
}

/// The parameters of one release for each of `folders`, the JSON of the
/// `folder` that it names, or an empty text where it names none.
fn in_folders(folders: &[&str]) -> String {
    let releases: Vec<String> = folders
        .iter()
        .map(|folder| {
            let named = if folder.is_empty() {
                String::new()
            } else {
                format!(r#", "folder": {folder}"#)
            };
            format!(r#"{{"identity": "pkg:npm/react", "version": "19.0.0"{named}}}"#)
        })
        .collect();
    format!("[{}]", releases.join(","))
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

/// The plan where no channel was asked.
fn plan(params: &Params, reading: &Reading) -> Plan {
    bump::plan(params, reading, &[], NOW)
}

/// `channel` of `id`, moved once, to `at`, whose notes wrote nothing.
fn head_of(id: &str, channel: DependencyChannel, at: &str) -> Head {
    Head {
        identity: identity(id),
        channel,
        head: Ok(Some(at.into())),
        moves: vec![at.into()],
        moved_at: BTreeMap::new(),
        notes: ComponentNotes {
            versions: vec![(at.into(), NotesAnswer::WroteNothing)],
            refused: vec![],
        },
    }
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
            files: vec![],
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
                End::Moved { moves, .. } => Verdict::Move(moves.clone()),
                End::Met => Verdict::Met,
                End::NotMoved(why) => Verdict::Cannot(why.clone()),
                End::Out(_) => panic!("planned by its own verdict"),
            },
            files: vec![],
            commit: CommitType::Chore,
        },
        end,
    }
}

/// The end of a dependency moved by `moves`, whose commit is what they made.
fn moved(moves: Vec<String>) -> End {
    End::Moved { moves, hook: None }
}

fn react_moved(steps: Steps) -> Outcome {
    outcome(
        "pkg:npm/react",
        Some("18.3.1"),
        "19.0.0",
        steps,
        moved(vec!["npm install react@19.0.0".into()]),
    )
}

fn sluice_moved() -> Outcome {
    outcome(
        "pkg:github/boomdrivedev/sluice",
        Some("0.97.2"),
        "0.98.0",
        Steps::Named(vec!["Move queue.toml to sluice.toml on each host.".into()]),
        moved(vec!["mise use github:boomdrivedev/sluice@0.98.0".into()]),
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
        moved(vec!["npm install zod@3.23.8".into()]),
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

/// How a run ends for forge, named at 1.5.0 and with nothing left to do by
/// `verdict`.
fn forge_out(verdict: Verdict) -> Outcome {
    let met = outcome(
        "pkg:github/acme/forge",
        Some("1.3.0"),
        "1.5.0",
        Steps::None,
        End::Met,
    );
    let planned = Planned {
        verdict,
        ..met.planned
    };
    let end = End::Out(planned.nothing_left().expect("nothing is left to do"));
    Outcome { planned, end }
}

fn forge_moved_back(head: &str) -> Outcome {
    forge_out(Verdict::MovedBack {
        channel: stable(),
        version: "1.5.0".into(),
        to: "1.4.0".into(),
        head: head.into(),
    })
}

/// Each case's line, and the line of a bump with nothing left to do, each
/// whole.
#[test]
fn nothing_left_end_lines_of_each_case() {
    let ended = Ended::Ran(vec![
        flume_met(),
        forge_moved_back("1.4.0"),
        forge_moved_back("1.5.1"),
        forge_out(Verdict::MovedOn {
            channel: on_branch_stable(),
            head: MOVED_ON.into(),
        }),
    ]);
    assert_eq!(
        ended.lines(),
        vec![
            "met pkg:github/boomdrivedev/flume: the checkout pins 0.31.0",
            "not moved pkg:github/acme/forge 1.5.0: its dependency channel, timber stable, moved back from 1.5.0 to 1.4.0, so nothing is left to do for it",
            "not moved pkg:github/acme/forge 1.5.0: its dependency channel, timber stable, moved back from 1.5.0 to 1.4.0, and its head is 1.5.1, so nothing is left to do for it",
            "not moved pkg:github/acme/forge 1.5.0: its dependency channel, branch stable, has its head at c0ffee00c0ffee00c0ffee00c0ffee00c0ffee00 now, so nothing is left to do for it",
            "nothing left to do: each version named is in the checkout already, its channel has left it, or a file of it is not there yet",
            "headwater bump: 0 moved, 1 met, 3 not moved, 0 with a step by hand",
        ]
    );
}

/// A dependency with nothing left to do holds back no other: the exit is
/// the one the others give, and 4 where there are none. Only at 4 does the
/// bump say that nothing is left to do.
#[test]
fn nothing_left_end_exit_beside_each_other_end() {
    for (beside, exit, count) in [
        (None, 4, "0 moved, 0 met, 1 not moved, 0"),
        (Some(flume_met()), 4, "0 moved, 1 met, 1 not moved, 0"),
        (
            Some(react_moved(Steps::None)),
            0,
            "1 moved, 0 met, 1 not moved, 0",
        ),
        (Some(sluice_moved()), 3, "1 moved, 0 met, 1 not moved, 1"),
        (
            Some(left_pad_not_moved()),
            1,
            "0 moved, 0 met, 2 not moved, 0",
        ),
    ] {
        let ended = Ended::Ran(
            beside
                .into_iter()
                .chain([forge_moved_back("1.4.0")])
                .collect(),
        );
        assert_eq!(ended.exit(), exit, "{ended:?}");
        let lines = ended.lines();
        assert_eq!(
            lines.last().unwrap(),
            &format!("headwater bump: {count} with a step by hand")
        );
        let says = lines.iter().any(|l| l.starts_with("nothing left to do: "));
        assert_eq!(says, exit == 4, "{lines:?}");
    }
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

const SLUICE: &str = "pkg:github/boomdrivedev/sluice";

/// `stable`'s answer of sluice, moved to each of `moves` in turn, the
/// notes of each having written nothing.
fn stable_moved(moves: &[&str]) -> Vec<Head> {
    let at = moves.last().expect("stable moved");
    vec![Head {
        moves: moves.iter().map(|v| v.to_string()).collect(),
        moved_at: BTreeMap::new(),
        notes: ComponentNotes {
            versions: moves
                .iter()
                .map(|v| (v.to_string(), NotesAnswer::WroteNothing))
                .collect(),
            refused: vec![],
        },
        ..head_of(SLUICE, stable(), at)
    }]
}

/// `stable`'s answer of sluice where it gives no head: it is empty, or why
/// it was not reached.
fn stable_without(head: Result<Option<String>, String>) -> Vec<Head> {
    vec![Head {
        identity: identity(SLUICE),
        channel: stable(),
        head,
        moves: vec![],
        moved_at: BTreeMap::new(),
        notes: ComponentNotes::default(),
    }]
}

/// What the plan says of sluice, pinned at `pin` on `stable`, which
/// answered `heads`, the parameters naming each of `versions` of it in
/// turn, and react.
fn sluice_named(pin: &str, versions: &[&str], heads: &[Head]) -> Planned {
    let named: Vec<serde_json::Value> = versions
        .iter()
        .map(|version| (SLUICE, *version))
        .chain([("pkg:npm/react", "19.0.0")])
        .map(|(id, version)| {
            serde_json::json!({"identity": id, "version": version, "host-steps": "none"})
        })
        .collect();
    let params = params(&serde_json::Value::from(named).to_string());
    let mut plan = bump::plan(&params, &sluice_and_react(pin), heads, NOW);
    assert!(matches!(plan.planned[1].verdict, Verdict::Move(_)));
    plan.planned.remove(0)
}

/// Why the plan does not move sluice.
fn why_not(sluice: &Planned) -> &str {
    let Verdict::Cannot(why) = &sluice.verdict else {
        panic!("sluice is not refused: {sluice:?}")
    };
    why
}

fn sluice_moves_to(version: &str) -> Verdict {
    Verdict::Move(vec![format!(
        "mise use github:boomdrivedev/sluice@{version}"
    )])
}

/// The bump asks `stable` about sluice alone, never about react, and moves
/// sluice to the version named, which is its head.
#[test]
fn dependency_channel_a_move_to_the_head_stands() {
    let asked = asks(&params(SLUICE_AND_REACT), &sluice_and_react("0.97.2"));
    assert_eq!(asked.len(), 1);
    assert_eq!(asked[0].identity, identity(SLUICE));
    assert_eq!(asked[0].channel, stable());
    let sluice = sluice_named("0.97.2", &["0.98.0"], &stable_moved(&["0.97.2", "0.98.0"]));
    assert_eq!(sluice.version, "0.98.0");
    assert_eq!(sluice.verdict, sluice_moves_to("0.98.0"));
    assert_eq!(sluice.steps, Steps::None);
}

/// sluice's declaration states a calendar version, as a watch list's
/// `calendar = true` does, and `stable` spells the version named otherwise
/// than the parameters do: by its calendar rules, which the check reads it
/// by, `stable` holds it, and the move is spelled as the parameters spell
/// it.
#[test]
fn dependency_channel_a_calendar_version_spelled_otherwise_is_held() {
    let mut reading = sluice_and_react("2026.12.1");
    reading.deps.dependencies[0].declarations[0].tag_scheme = Some(TagScheme {
        prefix: "v".into(),
        calendar: true,
    });
    for held in ["2026.12.05", "2026.12.5.0"] {
        let plan = bump::plan(
            &params(
                r#"[{"identity": "pkg:github/boomdrivedev/sluice", "version": "2026.12.5", "host-steps": "none"}]"#,
            ),
            &reading,
            &stable_moved(&[held]),
            NOW,
        );
        assert_eq!(plan.planned[0].rules, Rules::Calendar);
        assert_eq!(
            plan.planned[0].verdict,
            sluice_moves_to("2026.12.5"),
            "stable holds {held}"
        );
    }
}

/// `stable` holds no version: sluice is not moved, saying so, and the bump
/// goes on with react.
#[test]
fn dependency_channel_an_empty_channel_is_not_moved() {
    let sluice = sluice_named("0.97.2", &["0.98.0"], &stable_without(Ok(None)));
    assert_eq!(sluice.version, "0.98.0");
    assert!(why_not(&sluice).contains("holds no version"), "{sluice:?}");
}

/// Whichever version `stable` is at, a pin at the version that the bump
/// would move to, or past it, is met: nothing moves back.
#[test]
fn timber_at_once_plan_never_moves_back() {
    for (pin, named, moves) in [
        ("0.98.0", &["0.98.0"][..], &["0.98.0", "0.97.5"][..]),
        ("0.98.1", &["0.98.0"], &["0.98.0", "0.98.1"]),
        (
            "0.97.6",
            &["0.97.5", "0.98.0"],
            &["0.97.5", "0.98.0", "0.97.5"],
        ),
    ] {
        let sluice = sluice_named(pin, named, &stable_moved(moves));
        assert_eq!(sluice.verdict, Verdict::Met, "{moves:?} over the pin {pin}");
        assert_eq!(sluice.pin.as_deref(), Some(pin));
    }
}

/// A minor started a bump at once, and `stable` has moved on to a major:
/// the bump moves sluice to the minor, which a rule judged, and never to
/// the major.
#[test]
fn judged_version_plan_a_major_above_an_instant_bumps_minor() {
    let heads = stable_moved(&["0.97.2", "0.98.0", "1.0.0"]);
    let sluice = sluice_named("0.97.2", &["0.98.0"], &heads);
    assert_eq!(sluice.version, "0.98.0");
    assert_eq!(sluice.verdict, sluice_moves_to("0.98.0"));
}

/// The daily bump gathered a patch and a minor, and `stable` has moved on
/// to a major: the bump moves sluice once, to the minor.
#[test]
fn judged_version_plan_a_major_above_the_daily_bumps_minor() {
    let heads = stable_moved(&["0.97.2", "0.97.5", "0.98.0", "1.0.0"]);
    for named in [["0.97.5", "0.98.0"], ["0.98.0", "0.97.5"]] {
        let sluice = sluice_named("0.97.2", &named, &heads);
        assert_eq!(sluice.version, "0.98.0");
        assert_eq!(sluice.verdict, sluice_moves_to("0.98.0"));
    }
}

/// `stable` has moved on to another minor, which has a capture of its own.
#[test]
fn judged_version_plan_a_newer_minor_on_the_channel() {
    let sluice = sluice_named("0.97.2", &["0.98.0"], &stable_moved(&["0.98.0", "0.99.0"]));
    assert_eq!(sluice.version, "0.98.0");
    assert_eq!(sluice.verdict, sluice_moves_to("0.98.0"));
}

/// What a move back of `stable` leaves of sluice, named at 0.98.0.
fn moved_back(to: &str, head: &str) -> Verdict {
    Verdict::MovedBack {
        channel: stable(),
        version: "0.98.0".into(),
        to: to.into(),
        head: head.into(),
    }
}

/// `stable` moved to the version named and then back: sluice is not moved,
/// and nothing older is moved to in its place.
#[test]
fn judged_version_plan_moved_back_from() {
    let heads = stable_moved(&["0.98.0", "0.97.5"]);
    let sluice = sluice_named("0.97.2", &["0.98.0"], &heads);
    assert_eq!(sluice.version, "0.98.0");
    assert_eq!(sluice.steps, Steps::None);
    assert_eq!(sluice.verdict, moved_back("0.97.5", "0.97.5"));
}

/// Of the two versions named, `stable` holds the older alone.
#[test]
fn judged_version_plan_an_older_version_named_that_is_held() {
    let heads = stable_moved(&["0.97.5", "0.98.0", "0.97.5"]);
    let sluice = sluice_named("0.97.2", &["0.97.5", "0.98.0"], &heads);
    assert_eq!(sluice.version, "0.97.5");
    assert_eq!(sluice.verdict, sluice_moves_to("0.97.5"));
}

/// `stable` took the version again after it moved back from it.
#[test]
fn judged_version_plan_taken_again() {
    let heads = stable_moved(&["0.98.0", "0.97.5", "0.98.0", "0.99.0"]);
    let sluice = sluice_named("0.97.2", &["0.98.0"], &heads);
    assert_eq!(sluice.verdict, sluice_moves_to("0.98.0"));
}

/// `stable` moved back from the version, and then on to a fix past it: it
/// never took the version again, so the version stays left out.
#[test]
fn judged_version_plan_a_fix_after_a_move_back() {
    let heads = stable_moved(&["0.98.0", "0.97.5", "0.98.1"]);
    let sluice = sluice_named("0.97.2", &["0.98.0"], &heads);
    assert_eq!(sluice.verdict, moved_back("0.97.5", "0.98.1"));
}

/// Only another channel held the version named.
#[test]
fn judged_version_plan_never_held() {
    let sluice = sluice_named("0.97.2", &["0.98.0"], &stable_moved(&["0.97.5"]));
    assert_eq!(sluice.version, "0.98.0");
    assert_eq!(
        why_not(&sluice),
        "its dependency channel, timber stable, never held 0.98.0; its head is 0.97.5"
    );
}

/// A pin at the newest version named, or past it, is met, and no channel is
/// asked about it; one older is asked about.
#[test]
fn judged_version_plan_met_asks_nothing() {
    for pin in ["0.98.0", "0.98.1"] {
        assert!(asks(&params(SLUICE_AND_REACT), &sluice_and_react(pin)).is_empty());
        let sluice = sluice_named(pin, &["0.98.0"], &[]);
        assert_eq!(sluice.verdict, Verdict::Met, "{pin}");
        assert_eq!(sluice.pin.as_deref(), Some(pin));
    }
    let older = sluice_and_react("0.97.5");
    assert_eq!(asks(&params(SLUICE_AND_REACT), &older).len(), 1);
}

/// The first case: the checkout pins the version named, or a newer one.
#[test]
fn nothing_left_plan_pin_at_the_version_or_newer() {
    for pin in ["0.98.0", "0.98.1"] {
        let sluice = sluice_named(pin, &["0.98.0"], &[]);
        assert_eq!(
            sluice.nothing_left(),
            Some(format!("the checkout pins {pin}"))
        );
    }
}

/// The second case: `stable` moved back from the version, and is there; and
/// from each of two versions named, the words naming the newest.
#[test]
fn nothing_left_plan_moved_back() {
    for (named, moves) in [
        (&["0.98.0"][..], &["0.98.0", "0.97.5"][..]),
        (&["0.97.6", "0.98.0"], &["0.97.6", "0.98.0", "0.97.5"]),
        // One the pin is past is no part of the question.
        (&["0.97.1", "0.98.0"], &["0.98.0", "0.97.5"]),
    ] {
        let sluice = sluice_named("0.97.2", named, &stable_moved(moves));
        assert_eq!(
            sluice.nothing_left().as_deref(),
            Some("its dependency channel, timber stable, moved back from 0.98.0 to 0.97.5"),
            "{named:?}"
        );
    }
}

/// `stable` moved back from the version, and then on to a newer one, which
/// has a capture of its own.
#[test]
fn nothing_left_plan_moved_back_and_on_to_a_newer_one() {
    let heads = stable_moved(&["0.98.0", "0.97.5", "0.98.1"]);
    let sluice = sluice_named("0.97.2", &["0.98.0"], &heads);
    assert_eq!(
        sluice.nothing_left().as_deref(),
        Some("its dependency channel, timber stable, moved back from 0.98.0 to 0.97.5, and its head is 0.98.1")
    );
}

/// `stable` took the version again: the bump has its work back.
#[test]
fn nothing_left_plan_taken_again_moves() {
    let heads = stable_moved(&["0.98.0", "0.97.5", "0.98.0"]);
    let sluice = sluice_named("0.97.2", &["0.98.0"], &heads);
    assert_eq!(sluice.nothing_left(), None);
    assert_eq!(sluice.verdict, sluice_moves_to("0.98.0"));
}

/// `stable` never held the version, so no capture offered it, and someone
/// looks.
#[test]
fn nothing_left_plan_never_held_is_not_one() {
    let sluice = sluice_named("0.97.2", &["0.98.0"], &stable_moved(&["0.97.5"]));
    assert_eq!(sluice.nothing_left(), None);
}

/// `stable` moved back from one version named, and never held the other:
/// the bump names the other, whichever of the two is newer.
#[test]
fn nothing_left_plan_one_left_and_one_never_held_is_not_one() {
    for (left, never) in [("0.98.0", "0.97.6"), ("0.97.6", "0.98.0")] {
        let heads = stable_moved(&[left, "0.97.5"]);
        let sluice = sluice_named("0.97.2", &["0.97.6", "0.98.0"], &heads);
        assert_eq!(sluice.nothing_left(), None);
        assert_eq!(
            why_not(&sluice),
            format!(
                "its dependency channel, timber stable, never held {never}; its head is 0.97.5"
            )
        );
    }
}

/// The older version named is in place and `stable` holds it, and `stable`
/// never held the newer: the bump names the newer, in either order of the
/// two.
#[test]
fn nothing_left_plan_never_held_above_one_in_place_is_not_one() {
    let heads = stable_moved(&["0.97.5"]);
    for named in [["0.97.5", "0.98.0"], ["0.98.0", "0.97.5"]] {
        let sluice = sluice_named("0.97.5", &named, &heads);
        assert_eq!(sluice.nothing_left(), None, "{named:?}");
        assert_eq!(sluice.version, "0.98.0");
        assert_eq!(
            why_not(&sluice),
            "its dependency channel, timber stable, never held 0.98.0; its head is 0.97.5"
        );
    }
}

/// The older version named is in place, and `stable` held the newer once and
/// then left it: nothing is left to do.
#[test]
fn nothing_left_plan_left_above_one_in_place_is_met() {
    let heads = stable_moved(&["0.97.5", "0.98.0", "0.97.5"]);
    let sluice = sluice_named("0.97.5", &["0.97.5", "0.98.0"], &heads);
    assert_eq!(sluice.verdict, Verdict::Met);
    assert_eq!(
        sluice.nothing_left().as_deref(),
        Some("the checkout pins 0.97.5")
    );
}

/// `stable` never held a version named that the rules cannot order against
/// the pin, beside one in place: nothing says that the pin reached it, so the
/// bump names it.
#[test]
fn nothing_left_plan_never_held_and_unordered_is_not_one() {
    let heads = stable_moved(&["0.97.5"]);
    let sluice = sluice_named("0.97.5", &["0.97.5", "nightly"], &heads);
    assert_eq!(sluice.nothing_left(), None);
    assert_eq!(
        why_not(&sluice),
        "its dependency channel, timber stable, never held nightly; its head is 0.97.5"
    );
}

/// Nothing answers on timber's socket: a pin older than the version named
/// is not moved, naming the socket, and one at it is met.
#[test]
fn judged_version_plan_timber_down() {
    let down = "timber's serving process at /state/timber/drive-store.sock did not answer";
    let heads = stable_without(Err(down.to_string()));
    let sluice = sluice_named("0.97.2", &["0.98.0"], &heads);
    assert_eq!(sluice.version, "0.98.0");
    assert!(why_not(&sluice).contains(down), "{sluice:?}");
    let met = sluice_named("0.98.0", &["0.98.0"], &heads);
    assert_eq!(met.verdict, Verdict::Met);
}

const STEP: &str = "Move queue.toml to sluice.toml on each host.";

/// Notes that name each of `steps` under `Moving a host`.
fn asking(steps: &[&str]) -> NotesAnswer {
    let items: String = steps.iter().map(|step| format!("- {step}\n")).collect();
    NotesAnswer::Text(format!("## Moving a host\n\n{items}"))
}

/// The steps by hand of sluice's move from `pin` to the version named,
/// 0.98.0, where sluice published each version with the notes given,
/// and `refused` says why each channel that was refused was. The parameters
/// say `none`, which the bump reads as nothing.
fn steps_from(pin: &str, versions: &[(&str, NotesAnswer)], refused: &[&str]) -> Steps {
    let mut heads = stable_moved(&["0.98.0"]);
    heads[0].notes = ComponentNotes {
        versions: versions
            .iter()
            .map(|(version, notes)| (version.to_string(), notes.clone()))
            .collect(),
        refused: refused.iter().map(|why| why.to_string()).collect(),
    };
    let plan = bump::plan(
        &params(SLUICE_AND_REACT),
        &sluice_and_react(pin),
        &heads,
        NOW,
    );
    assert_eq!(plan.planned[0].verdict, sluice_moves_to("0.98.0"));
    plan.planned[0].steps.clone()
}

/// 0.97.5, between the pin and the version named, names a step that the
/// version's own notes do not: the move names it.
#[test]
fn timber_at_once_steps_of_a_version_between() {
    let held = [
        ("0.97.5", asking(&[STEP])),
        ("0.98.0", NotesAnswer::Text("## Features\n".into())),
    ];
    assert_eq!(
        steps_from("0.97.2", &held, &[]),
        Steps::Named(vec![STEP.into()])
    );
}

/// `stable` went from 0.97.2 to 0.98.0, and `beta` held 0.97.4 and 0.97.5
/// between, given after `stable`'s and newest first: the move names the
/// steps of each, the oldest version's first and each step once, and none of
/// 0.98.1, which `beta` holds past the version named.
#[test]
fn timber_at_once_steps_of_a_version_stable_passed_over() {
    let held = [
        ("0.97.2", asking(&["A step of the pin."])),
        ("0.98.0", asking(&["Restart sluice."])),
        ("0.98.1", asking(&["A step past the version named."])),
        ("0.97.5", asking(&[STEP, "Stop sluice."])),
        ("0.97.4", asking(&["Stop sluice."])),
    ];
    assert_eq!(
        steps_from("0.97.2", &held, &[]),
        Steps::Named(vec![
            "Stop sluice.".into(),
            STEP.into(),
            "Restart sluice.".into()
        ])
    );
}

/// The notes of a version between are unread, another channel was refused,
/// or the version's own notes are not given: the steps are unread, though what
/// was read names one.
#[test]
fn timber_at_once_steps_unread_where_any_notes_are() {
    let head = ("0.98.0", asking(&[STEP]));
    let unread = ("0.97.5", NotesAnswer::Unread("no tag v0.97.5".into()));
    assert_eq!(
        steps_from("0.97.2", &[unread, head.clone()], &[]),
        Steps::Unread
    );
    assert_eq!(
        steps_from("0.97.2", &[head], &["the channel beta: a broken chain"]),
        Steps::Unread
    );
    assert_eq!(steps_from("0.97.2", &[], &[]), Steps::Unread);
}

/// The pin is 0.97.5, whose notes name the step and whose predecessor's are
/// unread: the move names no step.
#[test]
fn timber_at_once_steps_the_pin_is_past_are_none() {
    let held = [
        ("0.97.4", NotesAnswer::Unread("no tag v0.97.4".into())),
        ("0.97.5", asking(&[STEP])),
        ("0.98.0", NotesAnswer::WroteNothing),
    ];
    assert_eq!(steps_from("0.97.5", &held, &[]), Steps::None);
}

/// 0.97.5, to which no channel moved, names a step: what a host needs
/// changed with it all the same.
#[test]
fn judged_version_steps_of_a_version_no_channel_held() {
    let published = [
        ("0.97.5", asking(&[STEP])),
        ("0.98.0", NotesAnswer::WroteNothing),
    ];
    // `stable`, as `steps_from` gives it, moved to 0.98.0 alone.
    assert_eq!(
        steps_from("0.97.2", &published, &[]),
        Steps::Named(vec![STEP.into()])
    );
}

/// `stable` has moved on to 0.98.1, whose notes alone name a step, or are
/// not read: the move to 0.98.0 names none.
#[test]
fn judged_version_steps_none_past_the_version_named() {
    for past in [asking(&[STEP]), NotesAnswer::Unread("no tag".into())] {
        let mut heads = stable_moved(&["0.98.0", "0.98.1"]);
        heads[0].notes.versions[1].1 = past;
        let sluice = sluice_named("0.97.2", &["0.98.0"], &heads);
        assert_eq!(sluice.verdict, sluice_moves_to("0.98.0"));
        assert_eq!(sluice.steps, Steps::None);
    }
}

/// The steps of a move to 0.98.0, whose notes name no step, past 0.97.5
/// with the notes given.
fn steps_past(notes: NotesAnswer) -> Steps {
    let text = NotesAnswer::Text("## Features\n".into());
    steps_from("0.97.2", &[("0.97.5", notes), ("0.98.0", text)], &[])
}

#[test]
fn judged_version_steps_none_from_an_empty_text() {
    assert_eq!(steps_past(NotesAnswer::WroteNothing), Steps::None);
}

/// Notes that timber does not hold, as the lookup reads them, are no notes
/// that name no step.
#[test]
fn judged_version_steps_unread_from_absent_notes() {
    let absent = "timber holds no notes of it: absent: the notes of sluice 0.97.5";
    assert_eq!(
        steps_past(NotesAnswer::Unread(absent.into())),
        Steps::Unread
    );
}

#[test]
fn judged_version_steps_unread_from_unreadable_notes() {
    let unreadable = "timber could not give them: unreadable: the notes of sluice 0.97.5";
    assert_eq!(
        steps_past(NotesAnswer::Unread(unreadable.into())),
        Steps::Unread
    );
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

fn on_branch_stable() -> DependencyChannel {
    DependencyChannel::Git {
        branch: "stable".into(),
    }
}

/// The branch `stable` of schemas, its head at `at`.
fn branch_at(at: &str) -> Vec<Head> {
    vec![Head {
        notes: ComponentNotes::default(),
        ..head_of("pkg:github/boomdrivedev/schemas", on_branch_stable(), at)
    }]
}

const MOVED_ON: &str = "c0ffee00c0ffee00c0ffee00c0ffee00c0ffee00";

/// The one planned dependency of a plan, and the plan's own word on it: the
/// two answer alike.
fn only(plan: Plan) -> Planned {
    let [planned] = &plan.planned[..] else {
        panic!("one dependency: {plan:?}")
    };
    assert_eq!(plan.nothing_left(), planned.nothing_left().is_some());
    planned.clone()
}

/// The words for a branch `stable` that is at another commit than the one
/// named.
fn branch_moved_on() -> Option<String> {
    Some(format!(
        "its dependency channel, branch stable, has its head at {MOVED_ON} now"
    ))
}

/// A late bump of a branch: the lock records the head, and the launch names
/// an older commit. Nothing is left to do, and nothing moves back.
#[test]
fn nothing_left_plan_a_late_bump_of_a_branch() {
    let reading = schemas_on_stable(&[Some(MOVED_ON)]);
    let late = only(bump::plan(
        &schemas_at(STABLE_HEAD),
        &reading,
        &branch_at(MOVED_ON),
        NOW,
    ));
    assert_eq!(late.version, STABLE_HEAD);
    assert_eq!(
        late.verdict,
        Verdict::MovedOn {
            channel: on_branch_stable(),
            head: MOVED_ON.into(),
        }
    );
    assert_eq!(late.nothing_left(), branch_moved_on());
}

/// The branch moved on after the capture, and the pin is behind both
/// commits: the head has a capture of its own, so nothing is left to do. A
/// commit at the head, or at the pin, is told apart.
#[test]
fn nothing_left_plan_a_branch_past_a_pin_behind_both() {
    let reading = schemas_on_stable(&[Some(SCHEMAS_AT)]);
    let at = |version: &str, head: &str| {
        only(bump::plan(
            &schemas_at(version),
            &reading,
            &branch_at(head),
            NOW,
        ))
    };
    assert_eq!(at(STABLE_HEAD, MOVED_ON).nothing_left(), branch_moved_on());
    assert_eq!(at(STABLE_HEAD, STABLE_HEAD).nothing_left(), None);
    assert_eq!(
        at(SCHEMAS_AT, MOVED_ON).nothing_left(),
        Some(format!("the checkout pins {SCHEMAS_AT}"))
    );
}

/// The launch names the branch's head and then another commit: that head has
/// no other bump, so someone looks.
#[test]
fn nothing_left_plan_a_head_named_and_not_last_is_not_one() {
    let reading = schemas_on_stable(&[Some(SCHEMAS_AT)]);
    let named = params(&format!(
        r#"[{{"identity": "pkg:github/boomdrivedev/schemas", "version": "{MOVED_ON}"}},
            {{"identity": "pkg:github/boomdrivedev/schemas", "version": "{STABLE_HEAD}"}}]"#
    ));
    let schemas = only(bump::plan(&named, &reading, &branch_at(MOVED_ON), NOW));
    assert_eq!(schemas.nothing_left(), None);
    assert_eq!(
        schemas.verdict,
        Verdict::Cannot(format!(
            "its dependency channel, branch stable, has its head at {MOVED_ON}, not {STABLE_HEAD}"
        ))
    );
}

/// A channel that was not asked, or not reached, or that holds nothing says
/// nothing of the version, so someone looks: on a branch and on timber.
#[test]
fn nothing_left_plan_an_unreached_channel_is_not_one() {
    let reading = schemas_on_stable(&[Some(SCHEMAS_AT)]);
    let without = |head: Result<Option<String>, String>| {
        vec![Head {
            head,
            ..branch_at(MOVED_ON).remove(0)
        }]
    };
    for heads in [
        vec![],
        without(Ok(None)),
        without(Err("gh exited 1".into())),
    ] {
        let schemas = only(bump::plan(&schemas_at(STABLE_HEAD), &reading, &heads, NOW));
        assert_eq!(schemas.nothing_left(), None, "{heads:?}");
        assert!(matches!(schemas.verdict, Verdict::Cannot(_)), "{heads:?}");
    }
    for heads in [
        vec![],
        stable_without(Ok(None)),
        stable_without(Err("no socket".into())),
    ] {
        let sluice = sluice_named("0.97.2", &["0.98.0"], &heads);
        assert_eq!(sluice.nothing_left(), None, "{heads:?}");
    }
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
    assert!(asks(&schemas_at(STABLE_HEAD), &reading).is_empty());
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
    let planned = bump::plan(
        &schemas_at(STABLE_HEAD),
        &reading,
        &branch_at(STABLE_HEAD),
        NOW,
    );
    assert_eq!(planned.planned[0].pin.as_deref(), Some(SCHEMAS_AT));
    assert_eq!(
        planned.planned[0].verdict,
        Verdict::Move(vec![format!(
            r"sed -i.orig -E -e '15s#([/=]){SCHEMAS_AT}([^A-Za-z0-9._@+-]|$)#\1{STABLE_HEAD}\2#' devenv.yaml && rm devenv.yaml.orig && devenv update schemas"
        )])
    );
    let asked = asks(&schemas_at(STABLE_HEAD), &reading);
    assert_eq!(asked.len(), 1);
    assert_eq!(asked[0].channel, on_branch_stable());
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
        assert!(asks(&schemas_at(STABLE_HEAD), &reading).is_empty());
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
/// `stable`: the bump attests the tag that the version named spells,
/// `v0.97.5`, once `stable` holds it, and asks `stable` about sluice.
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
    let params = params(
        r#"[{"identity": "pkg:github/boomdrivedev/sluice", "version": "0.97.5", "host-steps": "none"}]"#,
    );
    let planned = bump::plan(
        &params,
        &reading,
        &[head_of(SLUICE, stable(), "0.97.5")],
        NOW,
    );
    assert_eq!(
        planned.planned[0].verdict,
        Verdict::Move(vec![
            r"sed -i.orig -E -e '42s#([/=])v0\.97\.2([^A-Za-z0-9._@+-]|$)#\1v0.97.5\2#' flake.nix && rm flake.nix.orig && nix flake lock".into()
        ])
    );
    let asked = asks(&params, &reading);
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
    let params = params(
        r#"[{"identity": "pkg:github/acme/cli", "version": "1.3.0", "host-steps": "none"}]"#,
    );
    let planned = bump::plan(&params, &reading, &[], NOW);
    assert_eq!(
        planned.planned[0].verdict,
        Verdict::Cannot("its declaration flake.lock#/nodes/cli spells no move".into())
    );
    assert!(asks(&params, &reading).is_empty());
}

/// flume's source at `v0.56.0` on line 40 and its archives for three
/// systems on lines 44, 48 and 52, held to `stable` by the family's
/// prefix: the bump moves them from `v0.56.0` to `v0.57.0` by one command,
/// its edits in the lock's order.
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
    let params = params(
        r#"[{"identity": "pkg:github/boomdrivedev/flume", "version": "0.57.0", "host-steps": "none"}]"#,
    );
    let planned = bump::plan(
        &params,
        &reading,
        &[head_of("pkg:github/boomdrivedev/flume", stable(), "0.57.0")],
        NOW,
    );
    let edits: Vec<String> = [40, 44, 48, 52]
        .iter()
        .map(|line| format!(r"-e '{line}s#([/=])v0\.56\.0([^A-Za-z0-9._@+-]|$)#\1v0.57.0\2#'"))
        .collect();
    let moves = vec![format!(
        "sed -i.orig -E {} flake.nix && rm flake.nix.orig && nix flake lock",
        edits.join(" ")
    )];
    assert_eq!(planned.planned[0].pin.as_deref(), Some("0.56.0"));
    assert_eq!(planned.planned[0].verdict, Verdict::Move(moves));
    let asked = asks(&params, &reading);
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
/// attests the tag that the version named spells, `boomdrive-v1.5.0`, and asks
/// `stable` of `boomdrive` about boomdrive-cloud.
#[test]
fn component_archive_plan_moves_the_closed_binary_on_stable() {
    let url = closed_binary("boomdrive-v1.4.0");
    let reading = flake_reading(
        &lock_of(&[("boomdrive-aarch64-darwin", archive(&url))]),
        &nix_with(&[(60, format!("      url = \"{url}\";"))]),
        "[[timber]]\nidentities = [\"pkg:github/boomdrivedev/boomdrive-cloud\"]\nchannel = \"stable\"\ncomponent = \"boomdrive\"\n",
    );
    let params = params(
        r#"[{"identity": "pkg:github/boomdrivedev/boomdrive-cloud", "version": "1.5.0", "host-steps": "none"}]"#,
    );
    let on_component = DependencyChannel::Timber {
        channel: "stable".into(),
        component: Some("boomdrive".into()),
    };
    let planned = bump::plan(
        &params,
        &reading,
        &[head_of(
            "pkg:github/boomdrivedev/boomdrive-cloud",
            on_component,
            "1.5.0",
        )],
        NOW,
    );
    assert_eq!(planned.planned[0].pin.as_deref(), Some("1.4.0"));
    assert_eq!(
        planned.planned[0].verdict,
        Verdict::Move(vec![
            r"sed -i.orig -E -e '60s#([/=])boomdrive-v1\.4\.0([^A-Za-z0-9._@+-]|$)#\1boomdrive-v1.5.0\2#' flake.nix && rm flake.nix.orig && nix flake lock".into()
        ])
    );
    let asked = asks(&params, &reading);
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
    let params = params(
        r#"[{"identity": "pkg:github/boomdrivedev/flume", "version": "0.57.0", "host-steps": "none"},
                {"identity": "pkg:github/acme/cli", "version": "1.3.0", "host-steps": "none"}]"#,
    );
    let planned = bump::plan(
        &params,
        &reading,
        &[head_of("pkg:github/boomdrivedev/flume", stable(), "0.57.0")],
        NOW,
    );
    let flume_moves = vec![
        r"sed -i.orig -E -e '40s#([/=])v0\.56\.0([^A-Za-z0-9._@+-]|$)#\1v0.57.0\2#' -e '44s#([/=])v0\.56\.0([^A-Za-z0-9._@+-]|$)#\1v0.57.0\2#' flake.nix && rm flake.nix.orig && nix flake lock"
            .to_string(),
    ];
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
    let asked = asks(&params, &reading);
    assert_eq!(asked.len(), 1);
    assert_eq!(asked[0].identity, identity("pkg:github/boomdrivedev/flume"));
    assert_eq!(asked[0].channel, stable());
}

const CLI: &str = "pkg:github/acme/cli";

/// The address of cli's file for `system` at `v<version>`.
fn cli_file(version: &str, system: &str) -> String {
    format!("https://github.com/acme/cli/releases/download/v{version}/cli-{system}.tar.gz")
}

/// The plan at `now` of a flake that takes cli's source and its files for
/// `systems` at `v1.2.3`, and react, to cli 1.3.0, where `stable` moved to
/// it at 09:00, and to react 19.0.0 where `react_too`.
fn cli_plan(systems: &[&str], react_too: bool, now: &str) -> Plan {
    let names: Vec<String> = systems.iter().map(|s| format!("cli-{s}")).collect();
    let mut inputs = vec![("cli", on_github("acme", "cli", "v1.2.3"))];
    let mut lines = vec![(4, "    cli.url = \"github:acme/cli/v1.2.3\";".to_string())];
    for (n, (name, system)) in names.iter().zip(systems).enumerate() {
        let url = cli_file("1.2.3", system);
        inputs.push((name.as_str(), archive(&url)));
        lines.push((7 + 4 * n, format!("      url = \"{url}\";")));
    }
    let mut reading = flake_reading(
        &lock_of(&inputs),
        &nix_with(&lines),
        "[[timber]]\nidentities = [\"pkg:github/acme/cli\"]\nchannel = \"stable\"\n",
    );
    let mut named = vec![serde_json::json!(
        {"identity": CLI, "version": "1.3.0", "host-steps": "none"}
    )];
    if react_too {
        let (id, declarations) = react();
        reading.deps.dependencies.push(Dependency {
            identity: identity(id),
            declarations,
        });
        named.push(serde_json::json!(
            {"identity": id, "version": "19.0.0", "host-steps": "none"}
        ));
    }
    let moved_at = BTreeMap::from([("1.3.0".to_string(), "2026-12-24T09:00:00Z".to_string())]);
    let stable = Head {
        moved_at,
        ..head_of(CLI, stable(), "1.3.0")
    };
    let named = params(&serde_json::Value::from(named).to_string());
    bump::plan(&named, &reading, &[stable], now)
}

const THREE: [&str; 3] = ["aarch64-darwin", "aarch64-linux", "x86_64-linux"];

/// What was answered of cli 1.3.0's files: `answer` of the one for
/// `x86_64-linux`, and that each other is there.
fn answers(answer: FileAnswer) -> FileAnswers {
    let mut answers: FileAnswers = THREE
        .iter()
        .map(|system| (cli_file("1.3.0", system), FileAnswer::There))
        .collect();
    answers.insert(cli_file("1.3.0", "x86_64-linux"), answer);
    answers
}

fn not_there() -> FileAnswers {
    answers(FileAnswer::NotThere("HTTP 404".into()))
}

#[test]
fn not_yet_plan_moves_none_of_four() {
    let plan = cli_plan(&THREE, false, NOW);
    assert_eq!(plan.files(), THREE.map(|system| cli_file("1.3.0", system)));
    assert!(!plan.nothing_left());
    let plan = plan.with_files(&not_there());
    assert_eq!(
        plan.planned[0].verdict,
        Verdict::NotYet {
            files: vec![cli_file("1.3.0", "x86_64-linux")]
        }
    );
    assert!(plan.nothing_left());
}

#[test]
fn not_yet_plan_moves_where_a_file_is_not_known() {
    let plan = cli_plan(&THREE, false, NOW);
    for answer in [FileAnswer::There, FileAnswer::NotKnown("HTTP 503".into())] {
        assert_eq!(plan.clone().with_files(&answers(answer)), plan);
    }
    assert!(matches!(&plan.planned[0].verdict, Verdict::Move(moves) if moves.len() == 1));
}

#[test]
fn not_yet_plan_asks_for_none_after_the_hour() {
    let plan = cli_plan(&THREE, false, "2026-12-24T10:00:00Z");
    assert!(plan.files().is_empty());
    assert!(matches!(plan.planned[0].verdict, Verdict::Move(_)));
}

/// How a run ends whose one dependency it moves is react, where `react_too`,
/// and whose cli waits for a file.
fn ended_not_yet(react_too: bool) -> Ended {
    let plan = cli_plan(&["x86_64-linux"], react_too, NOW).with_files(&not_there());
    let end = |planned: &Planned| match &planned.verdict {
        Verdict::Move(moves) => moved(moves.clone()),
        _ => End::Out(planned.nothing_left().unwrap()),
    };
    Ended::Ran(
        plan.planned
            .into_iter()
            .map(|planned| Outcome {
                end: end(&planned),
                planned,
            })
            .collect(),
    )
}

#[test]
fn not_yet_lines_name_the_file() {
    assert_eq!(
        ended_not_yet(false).lines(),
        [
            "not moved pkg:github/acme/cli 1.3.0: https://github.com/acme/cli/releases/download/v1.3.0/cli-x86_64-linux.tar.gz is not there yet, so its pin stays, and a later bump moves it",
            "nothing left to do: each version named is in the checkout already, its channel has left it, or a file of it is not there yet",
            "headwater bump: 0 moved, 0 met, 1 not moved, 0 with a step by hand",
        ]
    );
}

#[test]
fn not_yet_exit_beside_a_dependency_that_moves() {
    assert_eq!(ended_not_yet(false).exit(), 4);
    assert_eq!(ended_not_yet(true).exit(), 0);
}
