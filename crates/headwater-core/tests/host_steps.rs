//! The steps that a release's notes name, held for every notes text by
//! one property test (`a-rule-over-every-input-is-one-property-test`).
//! Each test gives its notes as a Rust string (`no-task-reads-markdown`).

use headwater_core::host_steps::{steps_named, HostSteps, NamedStep, UnreadNotes};
use proptest::prelude::*;
use serde_json::json;

/// A line of the notes: a list item with no indent, or any other line.
#[derive(Clone, Debug)]
enum Line {
    Item {
        marker: char,
        step: String,
        trailing: String,
    },
    Other(String),
}

impl Line {
    fn text(&self) -> String {
        match self {
            Line::Item {
                marker,
                step,
                trailing,
            } => format!("{marker} {step}{trailing}"),
            Line::Other(text) => text.clone(),
        }
    }
}

/// A heading and the lines up to the next one.
#[derive(Clone, Debug)]
struct Section {
    moving: bool,
    heading: String,
    lines: Vec<Line>,
}

/// A step's words: one line, starting with no whitespace and ending with
/// none, as the family prints it.
fn step() -> impl Strategy<Value = String> {
    "[A-Za-z0-9`(\\[][^\r\n]{0,60}".prop_map(|s| s.trim_end().to_string())
}

/// Every line that names no step: blank and whitespace lines, the
/// family's prose that a host takes no step, an indented item, a marker
/// with no space after it, lines that look like a heading and are not,
/// and any prose.
fn other_line() -> impl Strategy<Value = String> {
    prop_oneof![
        Just(String::new()),
        "[ \t]{1,4}",
        Just("A host takes no step by hand to move to this release.".to_string()),
        ("[ \t]{1,4}", "[-*+]", step())
            .prop_map(|(indent, marker, s)| format!("{indent}{marker} {s}")),
        ("[-*+]", step()).prop_map(|(marker, s)| format!("{marker}{s}")),
        Just("#Moving a host".to_string()),
        Just("####### Moving a host".to_string()),
        "[A-Za-z][^\r\n]{0,60}",
    ]
}

fn line() -> impl Strategy<Value = Line> {
    prop_oneof![
        (
            prop_oneof![Just('-'), Just('*'), Just('+')],
            step(),
            "[ \t]{0,3}"
        )
            .prop_map(|(marker, step, trailing)| Line::Item {
                marker,
                step,
                trailing
            }),
        other_line().prop_map(Line::Other),
    ]
}

/// `Moving a host` at a level of one to six, in any ASCII case, with
/// whitespace about it.
fn moving_heading() -> impl Strategy<Value = String> {
    (
        1..=6usize,
        prop::collection::vec(any::<bool>(), 13),
        "[ \t]{0,2}",
        "[ \t]{0,2}",
    )
        .prop_map(|(level, upper, before, after)| {
            let text: String = "Moving a host"
                .chars()
                .zip(upper)
                .map(|(c, up)| {
                    if up {
                        c.to_ascii_uppercase()
                    } else {
                        c.to_ascii_lowercase()
                    }
                })
                .collect();
            format!("{} {before}{text}{after}", "#".repeat(level))
        })
}

/// Any other heading, near misses among them.
fn other_heading() -> impl Strategy<Value = String> {
    let text = prop_oneof![
        Just("Tools".to_string()),
        Just("Bug Fixes".to_string()),
        Just("Moving hosts".to_string()),
        Just("Moving a host, later".to_string()),
        Just("Not moving a host".to_string()),
        "[A-Za-z][^\r\n]{0,30}",
    ]
    .prop_filter("another heading", |t| {
        !t.trim().eq_ignore_ascii_case("Moving a host")
    });
    (1..=6usize, text).prop_map(|(level, text)| format!("{} {text}", "#".repeat(level)))
}

fn section() -> impl Strategy<Value = Section> {
    let lines = || prop::collection::vec(line(), 0..6);
    prop_oneof![
        (moving_heading(), lines()).prop_map(|(heading, lines)| Section {
            moving: true,
            heading,
            lines
        }),
        (other_heading(), lines()).prop_map(|(heading, lines)| Section {
            moving: false,
            heading,
            lines
        }),
    ]
}

proptest! {
    /// Each item with no indent under a heading `Moving a host`, of any
    /// level and case, up to the next heading, is one step, given as it is
    /// written, in its order, from every such section; lines before any
    /// heading, other sections, prose and indented lines name none, with
    /// LF or CRLF line ends alike.
    #[test]
    fn moving_a_host_names_each_item_as_a_step(
        preamble in prop::collection::vec(line(), 0..4),
        sections in prop::collection::vec(section(), 0..5),
        crlf in any::<bool>(),
        final_end in any::<bool>(),
    ) {
        let mut lines: Vec<String> = preamble.iter().map(Line::text).collect();
        let mut expected = Vec::new();
        for section in &sections {
            lines.push(section.heading.clone());
            for line in &section.lines {
                lines.push(line.text());
                if let (true, Line::Item { step, .. }) = (section.moving, line) {
                    expected.push(step.clone());
                }
            }
        }
        let end = if crlf { "\r\n" } else { "\n" };
        let mut notes = lines.join(end);
        if final_end {
            notes.push_str(end);
        }
        prop_assert_eq!(steps_named(&notes), expected);
    }
}

fn named(version: &str, step: &str) -> NamedStep {
    NamedStep {
        version: version.into(),
        lookup: "github-release".into(),
        step: step.into(),
    }
}

/// The fact is `unread` where any notes in the span are unread, even
/// beside a step; else each step once, in its order, though two releases
/// name it; else `none`, never a list of no values.
#[test]
fn the_host_steps_fact_is_unread_first_then_the_steps_then_none() {
    let move_queue = "Move queue.toml to sluice.toml on each host.";
    let unread_beside_a_step = HostSteps {
        releases: vec!["0.97.5".into(), "0.98.0".into()],
        named: vec![named("0.98.0", move_queue)],
        unread: vec![UnreadNotes {
            version: "0.97.5".into(),
            lookup: "github-release".into(),
            reason: "HTTP 502".into(),
        }],
    };
    assert_eq!(unread_beside_a_step.fact(), json!("unread"));

    let one_step_twice = HostSteps {
        releases: vec!["0.97.5".into(), "0.97.6".into(), "0.98.0".into()],
        named: vec![
            named("0.97.5", move_queue),
            named("0.97.6", "Link each drive on each host."),
            named("0.98.0", move_queue),
        ],
        unread: vec![],
    };
    assert_eq!(
        one_step_twice.fact(),
        json!([move_queue, "Link each drive on each host."])
    );

    let neither = HostSteps {
        releases: vec!["0.98.0".into()],
        named: vec![],
        unread: vec![],
    };
    assert_eq!(neither.fact(), json!("none"));
}
