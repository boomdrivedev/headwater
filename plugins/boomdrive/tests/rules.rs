//! The plugin's default rules, read as millpond reads a policy, and the
//! first rule each capture of headwater's matches.

use std::collections::BTreeMap;

use headwater_core::config::Config;
use headwater_core::declaration::{Declaration, Dependency, Deps, Pin};
use headwater_core::drive::RepositoryReport;
use headwater_core::report::{
    AdvisoriesReport, AdvisoriesStatus, AdvisoryAnswered, Answered, NamedAdvisory,
};
use headwater_core::seams::{Advisories, BreakingVersion, Listed, Listing, NotesAnswer};
use headwater_core::version::Rules;
use headwater_core::{derive, Identity, Options, Reading, RepositoryState, RunAccount, TagScheme};
use serde_json::{json, Value};
use weir_policy::{Answer, Facts, Outcome, People, Policy, Priority, Rule, Soaks, Stated};

mod support;

use support::{advisory, flake, Repo, DAY_AGO, NOW};

fn policy() -> Policy {
    let text =
        std::fs::read_to_string(format!("{}/rules.toml", env!("CARGO_MANIFEST_DIR"))).unwrap();
    Policy::read(&text).unwrap_or_else(|error| panic!("{error}"))
}

/// Each rule holds a table under `match`, and none a condition under `when`
/// (every-condition-is-a-match-in-one-form).
#[test]
fn default_rules_hold_their_condition_under_match() {
    let text = include_str!("../rules.toml");
    let file: toml::Table = text.parse().unwrap();
    let rules = file["rules"].as_array().unwrap();
    assert_eq!(rules.len(), 5);
    for rule in rules {
        assert!(rule["match"].is_table(), "{}", rule["name"]);
        assert!(rule.get("when").is_none(), "{}", rule["name"]);
    }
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
match = { all = [] }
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

/// A report of `status` for each status there is, naming no advisory, each
/// reached from the one before it. The match has no wildcard, so a status
/// added to headwater does not compile here until this list holds it.
fn each_status() -> Vec<AdvisoriesReport> {
    let next = |status: &AdvisoriesStatus| match status {
        AdvisoriesStatus::Read { .. } => Some(AdvisoriesStatus::Unread {
            reason: "OSV did not answer".into(),
        }),
        AdvisoriesStatus::Unread { .. } => Some(AdvisoriesStatus::KnownToNoLookup),
        AdvisoriesStatus::KnownToNoLookup => Some(AdvisoriesStatus::PinUnknown),
        AdvisoriesStatus::PinUnknown => None,
    };
    let first = AdvisoriesStatus::Read { affected: false };
    std::iter::successors(Some(first), next)
        .map(|status| AdvisoriesReport {
            status,
            lookups: vec![],
            named: vec![],
        })
        .collect()
}

/// The `advisories` fact of each capture headwater can make: a list where
/// the release fixes an advisory, and the word of each status where none
/// does.
fn each_advisories_fact() -> Vec<Value> {
    let named = AdvisoriesReport {
        status: AdvisoriesStatus::Read { affected: true },
        lookups: vec![],
        named: vec![NamedAdvisory {
            advisory: "GHSA-35jh-r3h4-6jhm".into(),
            aliases: vec![],
            summary: None,
            severity: vec![],
            database_severity: None,
            withdrawn: None,
            link: Default::default(),
            lookup: "osv".into(),
            pins: vec!["1.0.0".into()],
        }],
    };
    let released = [AdvisoryAnswered {
        lookup: "osv".into(),
        version: "1.0.1".into(),
        answer: Advisories::Read(vec![]),
    }];
    let facts: Vec<Value> = std::iter::once(named)
        .chain(each_status())
        .map(|report| report.fact("1.0.1", Rules::Semver, &released))
        .collect();
    assert!(facts[0].is_array());
    assert!(facts[1..].iter().all(Value::is_string), "{facts:?}");
    facts
}

/// Every level a capture can hold, with every form of its advisories and
/// a lookup that is timber or another, matches one rule, and the first
/// launches the bump only for a patch or a minor (`a-rule-over-every-input-is-one-property-test`).
#[test]
fn default_rules_send_every_capture() {
    let policy = policy();
    let levels = ["patch", "minor", "major", "prerelease", "undecided"];
    let advisories = each_advisories_fact();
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

/// The facts of the capture that the plugin makes of sluice 0.98.0, a minor
/// by its number, on timber's `stable`, for `acme/web-app`, which pins
/// 0.97.2, where timber says that 0.98.0 holds a breaking change.
fn facts_of_a_break() -> Value {
    let identity = Identity::github("boomdrivedev", "sluice");
    let declaration = Declaration {
        description: "nix-flake".into(),
        location: "flake.lock#/nodes/sluice".into(),
        says: "github:boomdrivedev/sluice/v0.97.2".into(),
        pin: Pin::Known("0.97.2".into()),
        label: Some("sluice".into()),
        tag_scheme: Some(TagScheme::default()),
        range: None,
        claims: vec![],
        upstream: None,
        registry: None,
        tool: None,
        revision: None,
    };
    let notes = NotesAnswer::Text("### Breaking changes\n- Drop --all\n".into());
    let listed = Listed {
        tag: "v0.98.0".into(),
        version: "0.98.0".into(),
        date: Some("2026-11-19T10:12:00Z".into()),
        link: "https://github.com/boomdrivedev/sluice/releases/tag/v0.98.0".into(),
        prerelease: Some(false),
        withdrawn: false,
        notes: Some(("timber".into(), notes.clone())),
        upstream_facts: BTreeMap::new(),
        breaking: vec![BreakingVersion {
            version: "0.98.0".into(),
            notes: Some(notes),
        }],
        breaking_unread: vec![],
    };
    let answered = Answered {
        lookup: "timber".into(),
        notes_lookup: Some("timber".into()),
        asked_at: "2026-11-19T12:00:00Z".into(),
        held: None,
        listing: Listing::Listed(vec![listed]),
    };
    let reading = Reading {
        state: RepositoryState {
            path: "/work/web-app".into(),
            commit: None,
            changes: false,
        },
        deps: Deps {
            dependencies: vec![Dependency {
                identity: identity.clone(),
                declarations: vec![declaration],
            }],
            unread: vec![],
        },
        config: Config::default(),
        descriptions: vec!["nix-flake".into()],
    };
    let report = derive(
        &reading,
        &BTreeMap::from([(identity, vec![answered])]),
        &BTreeMap::new(),
        &RunAccount::default(),
        &Options {
            notes_bytes: None,
            asked_at: "2026-11-19T12:00:00Z".into(),
            headwater: "9c1786a960ddfa50f30e8739c1130313336b0c18".into(),
            disregard_acknowledgements: false,
        },
    );
    let run = headwater_boomdrive::run(&[RepositoryReport {
        repository: "acme/web-app".into(),
        report,
    }]);
    run.captures[0].offer.facts.to_json()
}

#[test]
fn breaking_rule_sends_a_break_from_timber_to_a_person() {
    let facts = facts_of_a_break();
    assert_eq!(facts["lookup"], "timber");
    let policy = policy();
    let rule = first(&policy, "release", facts).unwrap();
    assert_eq!(rule.name, "release-to-a-person");
}

/// The facts of the capture that the plugin makes of app 0.98.1, a patch by
/// its number, held back since `first_unread_at`, where an advisory lookup
/// answered `advised`.
fn facts_held_back(first_unread_at: &'static str, advised: Option<Advisories>) -> Value {
    let mut repo = Repo::new("acme/web-app", vec![flake("0.98.0")], first_unread_at);
    repo.version = "0.98.1";
    repo.unread[0].version = "0.98.1".into();
    repo.advised = advised;
    let run = headwater_boomdrive::run(&[repo.report()]);
    assert_eq!(run.captures.len(), 1);
    let facts = run.captures[0].offer.facts.to_json();
    assert_eq!(facts["lookup"], "timber");
    facts
}

/// At the first run, whatever part of the version changed.
#[test]
fn held_back_rule_an_advisory_goes_to_a_person_at_high() {
    let facts = facts_held_back(NOW, Some(Advisories::Read(vec![advisory()])));
    let policy = policy();
    let rule = first(&policy, "release", facts).unwrap();
    assert_eq!(rule.name, "release-advisory");
    assert_eq!(rule.priority, Some(Priority::High));
    assert!(matches!(rule.outcome, Outcome::Person(_)));
}

#[test]
fn held_back_rule_any_other_goes_to_a_person() {
    let policy = policy();
    for (advised, word) in [
        (Some(Advisories::Read(vec![])), "none"),
        (Some(Advisories::Unreached("HTTP 502".into())), "unread"),
        (None, "known to no lookup"),
    ] {
        let facts = facts_held_back(DAY_AGO, advised);
        assert_eq!(facts["advisories"], word);
        let rule = first(&policy, "release", facts).unwrap();
        assert_eq!(rule.name, "release-to-a-person", "{word}");
        assert!(matches!(rule.outcome, Outcome::Person(_)));
    }
}
