//! The plugin's default rules, read as millpond reads a policy, and the
//! first rule each capture of headwater's matches.

use serde_json::{json, Value};
use weir_policy::{Answer, Facts, Outcome, People, Policy, Priority, Rule, Soaks, Stated};

fn policy() -> Policy {
    let text =
        std::fs::read_to_string(format!("{}/rules.toml", env!("CARGO_MANIFEST_DIR"))).unwrap();
    Policy::read(&text).unwrap_or_else(|error| panic!("{error}"))
}

/// The first rule whose match holds for a capture of `source` stating
/// `facts`, as it lands. No default rule names a soak, so a rule that
/// answers moves at once and never waits.
fn first<'a>(policy: &'a Policy, source: &str, facts: Value) -> Option<&'a Rule> {
    let facts = Facts::stated(&facts).unwrap();
    let capture = Stated {
        facts: &facts,
        source,
        title: None,
        event_at: "2026-11-19T10:12:00Z",
        soaks: &Soaks::new(),
    };
    let answer = policy.for_capture(
        &capture,
        &People::default(),
        "2026-11-19T12:00:00Z".parse().unwrap(),
    )?;
    match answer {
        Answer::Moves(rule) => Some(rule),
        Answer::Waits { rule, until } => panic!("{} waits until {until}", rule.name),
    }
}

#[test]
fn default_rules_read_as_a_policy() {
    let policy = policy();
    let rules = policy.rules();
    let names: Vec<&str> = rules.iter().map(|r| r.name.as_str()).collect();
    assert_eq!(
        names,
        vec![
            "release-advisory-bump",
            "release-advisory",
            "release-channel-bump",
            "release-bump",
            "release-to-a-person"
        ]
    );
    let bump = Outcome::Launch {
        kind: "headwater/bump".into(),
        repository: Some("<repository>".into()),
    };
    assert_eq!(rules[0].outcome, bump);
    assert!(matches!(rules[1].outcome, Outcome::Person(_)));
    assert_eq!(
        rules[2].outcome,
        Outcome::Launch {
            kind: "headwater/bump".into(),
            repository: None,
        }
    );
    assert_eq!(rules[3].outcome, bump);
    assert!(matches!(rules[4].outcome, Outcome::Person(_)));
    let priorities: Vec<Option<Priority>> = rules.iter().map(|r| r.priority).collect();
    assert_eq!(
        priorities,
        vec![
            Some(Priority::High),
            Some(Priority::High),
            Some(Priority::Normal),
            Some(Priority::Low),
            Some(Priority::Normal)
        ]
    );

    // weir reads a window into a schedule, so release-bump's is compared
    // with the one weir reads from `0 6 * * *`.
    let daily = Policy::read(
        r#"[[rules]]
name = "daily"
when = { all = [] }
person = "a look"
priority = "low"
window = "0 6 * * *"
"#,
    )
    .unwrap();
    let windows: Vec<bool> = rules.iter().map(|r| r.window.is_some()).collect();
    assert_eq!(windows, vec![false, false, false, true, false]);
    assert_eq!(rules[3].window, daily.rules()[0].window);
}

#[test]
fn default_rules_pass_another_sources_capture_by() {
    let policy = policy();
    let rule = first(
        &policy,
        "meeting",
        json!({"level": "patch", "advisories": "none"}),
    );
    assert_eq!(rule, None);
}

/// Every level a capture can hold, with every form of its advisories and
/// a lookup that is timber or another, matches one rule, and the first
/// launches the bump only for a patch or a minor (`a-rule-over-every-input-is-one-property-test`).
#[test]
fn default_rules_send_every_capture() {
    let policy = policy();
    let levels = ["patch", "minor", "major", "prerelease", "undecided"];
    let advisories = [
        json!(["GHSA-35jh-r3h4-6jhm"]),
        json!("none"),
        json!("unread"),
        json!("known to no lookup"),
        json!("pin unknown"),
    ];
    let lookups = [
        (json!("timber"), true),
        (json!("npm"), false),
        (json!(["github-releases", "timber"]), true),
    ];
    for level in levels {
        for advisory in &advisories {
            for (lookup, on_channel) in &lookups {
                let named = advisory.is_array();
                let small = matches!(level, "patch" | "minor");
                let expected = match (named, small) {
                    (true, true) => "release-advisory-bump",
                    (true, false) => "release-advisory",
                    (false, true) if *on_channel => "release-channel-bump",
                    (false, true) => "release-bump",
                    (false, false) => "release-to-a-person",
                };
                let rule = first(
                    &policy,
                    "release",
                    json!({"level": level, "advisories": advisory, "lookup": lookup}),
                );
                assert_eq!(
                    rule.map(|r| r.name.as_str()),
                    Some(expected),
                    "level {level}, advisories {advisory}, lookup {lookup}"
                );
            }
        }
    }
}

/// A minor of a tool on `stable`, which no advisory lookup knows, offered
/// to two repositories: its bump starts at once, in each of the two.
#[test]
fn timber_at_once_rule_launches_in_each_repository_offered() {
    let policy = policy();
    let facts = json!({
        "level": "minor",
        "advisories": "known to no lookup",
        "lookup": "timber",
        "offered_to": ["boomdrivedev/boomdrive", "boomdrivedev/crew"],
    });
    let rule = first(&policy, "release", facts.clone()).unwrap();
    assert_eq!(rule.name, "release-channel-bump");
    assert_eq!(rule.window, None);
    assert_eq!(rule.priority, Some(Priority::Normal));
    assert_eq!(
        rule.outcome.repositories(&Facts::stated(&facts).unwrap()),
        vec!["boomdrivedev/boomdrive", "boomdrivedev/crew"]
    );
}

/// A major of a tool on `stable` goes to a person, as any other major does.
#[test]
fn timber_at_once_rule_leaves_a_major_to_a_person() {
    let policy = policy();
    let rule = first(
        &policy,
        "release",
        json!({"level": "major", "advisories": "none", "lookup": "timber"}),
    )
    .unwrap();
    assert_eq!(rule.name, "release-to-a-person");
    assert!(matches!(rule.outcome, Outcome::Person(_)));
}
