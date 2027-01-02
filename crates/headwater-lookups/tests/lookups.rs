//! The lookups against their recorded answers: what each sends, which is
//! the identities and versions asked and nothing else of the repository,
//! and what it lists from what it was given.

use std::cell::{Cell, RefCell};
use std::collections::{BTreeMap, VecDeque};
use std::path::Path;

use headwater_core::check::Asked;
use headwater_core::config::DependencyChannel;
use headwater_core::seams::{
    Advisories, Advisory, AdvisoryLookup, AdvisoryQuery, ChannelAnswer, ChannelAnswered,
    ChannelHeld, Listing, NotesAnswer, OnLine, Query, ReleaseLookup, Severity,
};
use headwater_core::{Identity, TagScheme};
use headwater_lookups::cargo_index::CargoIndex;
use headwater_lookups::channels::Channels;
use headwater_lookups::deps_dev::DepsDev;
use headwater_lookups::git::{BranchReleases, Branches};
use headwater_lookups::github::{GitHubReleases, GraphQl};
use headwater_lookups::golang::Go;
use headwater_lookups::mise::Mise;
use headwater_lookups::npm::Npm;
use headwater_lookups::osv::{Osv, OsvApi};
use headwater_lookups::python_index::PythonIndex;
use headwater_lookups::seams::{key, Recorded as Answers};
use headwater_lookups::timber::{ask_held, Bound, Timber, VersionsSource};
use serde_json::{json, Value};

fn answer(name: &str) -> Value {
    let path = format!("{}/tests/answers/{name}", env!("CARGO_MANIFEST_DIR"));
    serde_json::from_str(&std::fs::read_to_string(path).unwrap()).unwrap()
}

/// GraphQL that answers from recorded pages, keeping every query it was
/// sent.
struct Recorded {
    pages: RefCell<VecDeque<Result<Value, String>>>,
    sent: RefCell<Vec<String>>,
}

impl GraphQl for &Recorded {
    fn query(&self, query: &str) -> Result<Value, String> {
        self.sent.borrow_mut().push(query.to_string());
        self.pages
            .borrow_mut()
            .pop_front()
            .expect("no more recorded pages")
    }
}

fn query(owner: &str, repo: &str) -> Query {
    Query::of_identity(Identity::github(owner, repo))
}

/// GitHub's releases, paged; a draft is none; a tag the scheme does not
/// spell is none; GitHub's flag marks a prerelease; a body is the notes
/// whole; a missing repository is unreached with GitHub's words; and the
/// queries name only the repositories and cursors.
#[test]
fn c3_github_lists_every_release_through_its_pages() {
    let recorded = Recorded {
        pages: RefCell::new(VecDeque::from([
            Ok(answer("github-page-1.json")),
            Ok(answer("github-page-2.json")),
        ])),
        sent: RefCell::new(vec![]),
    };
    let lookup = GitHubReleases::new(&recorded);
    let listed = lookup.list_releases(&[query("boomdrivedev", "sluice"), query("acme", "gone")]);

    let Listing::Listed(sluice) = &listed[0].1 else {
        panic!("sluice was not listed: {:?}", listed[0].1)
    };
    let versions: Vec<(&str, Option<bool>)> = sluice
        .iter()
        .map(|r| (r.version.as_str(), r.prerelease))
        .collect();
    assert_eq!(
        versions,
        vec![("0.97.6", Some(false)), ("0.97.5-rc.1", Some(true))]
    );
    assert_eq!(
        sluice[0].notes,
        Some((
            "github-release".to_string(),
            NotesAnswer::Text("## v0.97.6 (2026-11-19)\r\n\r\n### Fixes\r\n\r\n- the key check reads a symlink as moon does\r\n".into())
        ))
    );
    assert_eq!(sluice[0].date.as_deref(), Some("2026-11-19T10:12:00Z"));
    assert_eq!(
        sluice[1].notes.as_ref().unwrap().1,
        NotesAnswer::WroteNothing
    );
    assert!(matches!(&listed[1].1, Listing::Unreached(why) if why.contains("Could not resolve")));

    let sent = recorded.sent.borrow();
    assert_eq!(sent.len(), 2);
    assert!(sent[0].contains("repository(owner: \"boomdrivedev\", name: \"sluice\")"));
    assert!(sent[0].contains("repository(owner: \"acme\", name: \"gone\")"));
    assert!(sent[1].contains("after: \"Y3Vyc29yOjI=\""));
    assert!(!sent[1].contains("acme"));
}

/// A lookup that cannot be reached says so for every identity asked.
#[test]
fn forty_three_github_unreached() {
    let recorded = Recorded {
        pages: RefCell::new(VecDeque::from([Err(
            "gh api graphql failed: HTTP 502".to_string()
        )])),
        sent: RefCell::new(vec![]),
    };
    let listed = GitHubReleases::new(&recorded).list_releases(&[query("a", "b"), query("c", "d")]);
    assert!(listed
        .iter()
        .all(|(_, l)| matches!(l, Listing::Unreached(why) if why.contains("HTTP 502"))));
}

/// Fifty repositories a query.
#[test]
fn c3_fifty_repositories_a_query() {
    let empty = |n: usize| {
        let data: serde_json::Map<String, Value> = (0..n)
            .map(|i| {
                (
                    format!("r{i}"),
                    serde_json::json!({"releases": {"pageInfo": {"hasNextPage": false, "endCursor": null}, "nodes": []}}),
                )
            })
            .collect();
        Ok(serde_json::json!({ "data": data }))
    };
    let recorded = Recorded {
        pages: RefCell::new(VecDeque::from([empty(50), empty(20)])),
        sent: RefCell::new(vec![]),
    };
    let queries: Vec<Query> = (0..70).map(|n| query("o", &format!("r{n}"))).collect();
    let listed = GitHubReleases::new(&recorded).list_releases(&queries);
    assert_eq!(recorded.sent.borrow().len(), 2);
    assert!(listed.iter().all(|(_, l)| *l == Listing::Listed(vec![])));
}

/// timber, whatever it is asked, answering so.
struct Versions(Result<Value, String>);

impl VersionsSource for Versions {
    fn versions(&self, _drive: &str, _owner: &str, _name: &str) -> Result<Value, String> {
        self.0.clone()
    }
}

/// The drive timber is asked about.
fn on_d1() -> Result<String, String> {
    Ok("d1".to_string())
}

fn bound(channel: &str) -> Bound {
    Bound {
        identity: Identity::github("boomdrivedev", "sluice"),
        channel: channel.into(),
        component: None,
    }
}

/// timber's lookup lists the channel's head alone, though a newer version
/// is published, dated by its move, linked to its tag, with the notes that
/// timber gives for it.
#[test]
fn s17_timber_lists_the_channels_head_alone() {
    let lookup = Timber {
        drive: on_d1(),
        source: Versions(Ok(answer("timber-versions.json"))),
        bound: vec![bound("stable")],
    };
    let listed = lookup.list_releases(&[query("boomdrivedev", "sluice")]);
    let Listing::Listed(head) = &listed[0].1 else {
        panic!("not listed: {:?}", listed[0].1)
    };
    assert_eq!(head.len(), 1);
    assert_eq!(head[0].version, "0.22.0");
    assert_eq!(head[0].date.as_deref(), Some("2026-11-18T11:06:40Z"));
    assert_eq!(
        head[0].link,
        "https://github.com/boomdrivedev/sluice/releases/tag/v0.22.0"
    );
    assert_eq!(
        head[0].notes.as_ref().unwrap().1,
        NotesAnswer::Text("## v0.22.0\n\n### Features\n\n- the channel moves\n".into())
    );

    let missing = Timber {
        drive: on_d1(),
        source: Versions(Ok(answer("timber-versions.json"))),
        bound: vec![bound("nightly")],
    };
    assert!(
        matches!(&missing.list_releases(&[query("boomdrivedev", "sluice")])[0].1,
        Listing::Unreached(why) if why.contains("nothing has moved nightly yet"))
    );
}

/// No serving process, or a refusal, is unreached with the reason.
#[test]
fn forty_three_timber_unreached() {
    let down = Timber {
        drive: on_d1(),
        source: Versions(Err("connection refused".into())),
        bound: vec![bound("stable")],
    };
    assert!(
        matches!(&down.list_releases(&[query("boomdrivedev", "sluice")])[0].1,
        Listing::Unreached(why) if why.contains("connection refused"))
    );
    let absent = json!({"answer": "absent", "absent": {"what":
        "repository boomdrivedev/sluice in the drive d1"}});
    let lookup = Timber {
        drive: on_d1(),
        source: Versions(Ok(absent)),
        bound: vec![bound("stable")],
    };
    assert!(
        matches!(&lookup.list_releases(&[query("boomdrivedev", "sluice")])[0].1,
        Listing::Unreached(why) if why.contains("repository boomdrivedev/sluice in the drive d1"))
    );
}

/// Where no drive was taken, timber is asked nothing, and the reason stands
/// for the identity.
#[test]
fn judged_version_answer_no_drive_asks_nothing() {
    struct Unasked;
    impl VersionsSource for Unasked {
        fn versions(&self, drive: &str, owner: &str, name: &str) -> Result<Value, String> {
            panic!("timber was asked about {owner}/{name} in {drive}")
        }
    }
    let lookup = Timber {
        source: Unasked,
        drive: Err("the host lists 2 drives that keep `acme/web`".into()),
        bound: vec![bound("stable")],
    };
    assert!(
        matches!(&lookup.list_releases(&[query("boomdrivedev", "sluice")])[0].1,
        Listing::Unreached(why) if why.contains("2 drives that keep `acme/web`"))
    );
}

fn flume(channel: &str) -> Bound {
    Bound {
        identity: Identity::github("boomdrivedev", "flume"),
        channel: channel.into(),
        component: None,
    }
}

/// flume's `stable`, moved to 0.31.0 and then 0.31.2, held both, with its
/// head at 0.31.2, and not 0.32.0, which `beta` alone holds.
#[test]
fn dependency_channel_timber_answers_every_version_it_held() {
    let ask =
        |file: &str, bound: &Bound| ask_held(&Versions(Ok(answer(file))), &on_d1(), bound).unwrap();
    let held = ask("timber-versions-chain.json", &flume("stable"));
    assert_eq!(held.head.as_deref(), Some("0.31.2"));
    assert_eq!(held.versions, vec!["0.31.0", "0.31.2"]);
    assert_eq!(held.moves, vec!["0.31.0", "0.31.2"]);
    let sluice = ask("timber-versions.json", &bound("stable"));
    assert_eq!(sluice.versions, vec!["0.22.0"]);
}

/// A refusal, an answer of no form that is read, a head that names no
/// version and a move with no moment are each unreached, never a channel
/// that held nothing.
#[test]
fn dependency_channel_timber_a_refused_answer_is_unreached() {
    let ask = |answered: Result<Value, String>| {
        ask_held(&Versions(answered), &on_d1(), &flume("stable")).unwrap_err()
    };
    let refused = json!({"answer": "refused", "refused": {"why": "said", "said": "not a drive"}});
    let why = ask(Ok(refused));
    assert!(
        why.contains("refused") && why.contains("not a drive"),
        "{why}"
    );
    assert_eq!(ask(Err("connection refused".into())), "connection refused");
    for of_no_form in [
        json!("hello"),
        json!({"answer": "ok"}),
        json!({"answer": "ok", "value": {"repositories": []}}),
        json!({"answer": "ok", "value": {"repositories": [{}]}}),
    ] {
        let why = ask(Ok(of_no_form));
        assert!(why.contains("no form headwater reads"), "{why}");
    }

    let recorded = answer("timber-versions-chain.json");
    let without = |at: &str, key: &str| {
        let mut answer = recorded.clone();
        let part = answer.pointer_mut(at).unwrap().as_object_mut().unwrap();
        part.remove(key).expect("the recorded answer gives it");
        ask(Ok(answer))
    };
    let entry = "/value/repositories/0";
    let why = without(&format!("{entry}/channels/1/head/value"), "version");
    assert!(why.contains("a head of stable"), "{why}");
    let why = without(&format!("{entry}/versions/0/moves/0"), "moved_at");
    assert!(why.contains("a move to 0.31.0"), "{why}");
    let why = without(entry, "versions");
    assert!(why.contains("no list of versions"), "{why}");
}

/// A whole answer that is an error in the tools' one form is unreached for
/// a scan and for a bump, with its kind, its message and the command that
/// helps.
#[test]
fn one_form_error_whole_answer_is_unreached() {
    let absent = json!({"error": {"kind": "absent",
        "message": "the drive d1 holds nothing of acme/forge", "next": ["timber policy"]}});
    let forge = Bound {
        identity: Identity::github("acme", "forge"),
        channel: "stable".into(),
        component: None,
    };
    let for_the_bump =
        ask_held(&Versions(Ok(absent.clone())), &on_d1(), &forge).expect_err("forge is answered");
    let lookup = Timber {
        drive: on_d1(),
        source: Versions(Ok(absent)),
        bound: vec![forge],
    };
    let listed = lookup.list_releases(&[query("acme", "forge")]).remove(0).1;
    let Listing::Unreached(for_the_scan) = listed else {
        panic!("forge is listed: {listed:?}")
    };
    for why in [for_the_bump, for_the_scan] {
        for word in [
            "absent",
            "the drive d1 holds nothing of acme/forge",
            "timber policy",
        ] {
            assert!(why.contains(word), "{why}");
        }
    }
}

/// The answers recorded under `tests/answers`.
fn recorded() -> Answers {
    Answers::new(format!("{}/tests/answers", env!("CARGO_MANIFEST_DIR")))
}

/// Answers made for one test: each call's under `<lookup>/<key>.json`.
fn made(answers: &[(&str, &str, Value)]) -> (tempfile::TempDir, Answers) {
    let root = tempfile::tempdir().unwrap();
    for (lookup, call, answer) in answers {
        let dir = root.path().join(lookup);
        std::fs::create_dir_all(&dir).unwrap();
        std::fs::write(dir.join(format!("{}.json", key(call))), answer.to_string()).unwrap();
    }
    let recorded = Answers::new(root.path());
    (root, recorded)
}

const SCHEMAS_HEAD: &str = "1a77e0c4d2b3f6a7e8c9d0b1a2f3e4d5c6b7a8f9";
const BEHIND: &str = "3713d3138a934704e357f70c646e2c693f96c8ba";

/// The branch lookup over the recorded answers, from a checkout it sends
/// nothing of.
fn branches(recorded: &Answers) -> Branches<&Answers> {
    Branches::new(recorded, Path::new("/work/checkout"))
}

fn schemas() -> Identity {
    Identity::github("boomdrivedev", "schemas")
}

#[test]
fn dependency_channel_branch_answers_its_head() {
    let recorded = recorded();
    assert_eq!(
        branches(&recorded)
            .head(&schemas(), "stable")
            .map(|head| head.commit),
        Ok(SCHEMAS_HEAD.to_string())
    );
}

#[test]
fn dependency_channel_branch_a_commit_behind_the_head_is_on_its_line() {
    let recorded = recorded();
    let lookup = branches(&recorded);
    assert_eq!(lookup.on_line(&schemas(), "stable", BEHIND), Ok(true));
}

#[test]
fn dependency_channel_branch_a_diverged_commit_is_off_its_line() {
    let recorded = recorded();
    let lookup = branches(&recorded);
    assert_eq!(
        lookup.on_line(
            &schemas(),
            "stable",
            "9f2c1a07e0b1c2d3e4f5a6b7c8d9e0f1a2b3c4d5"
        ),
        Ok(false)
    );
}

/// A comparison GitHub answers `Not Found`, once the branch was read, is
/// a commit GitHub does not know there.
#[test]
fn dependency_channel_branch_an_unknown_commit_is_off_its_line() {
    let recorded = recorded();
    let lookup = branches(&recorded);
    assert_eq!(
        lookup.on_line(
            &schemas(),
            "stable",
            "c0ffee00c0ffee00c0ffee00c0ffee00c0ffee00"
        ),
        Ok(false)
    );
}

#[test]
fn dependency_channel_branch_no_such_branch_is_unreached() {
    let recorded = recorded();
    let why = branches(&recorded).head(&schemas(), "stabel").unwrap_err();
    assert!(why.contains("stabel"), "{why}");
    assert!(why.contains("Branch not found (HTTP 404)"), "{why}");
}

#[test]
fn dependency_channel_branch_gh_not_signed_in_is_unreached() {
    let recorded = recorded();
    let why = branches(&recorded)
        .head(&Identity::github("boomdrivedev", "flume"), "stable")
        .unwrap_err();
    assert!(why.contains("gh auth login"), "{why}");
}

#[test]
fn dependency_channel_branch_an_npm_identity_is_unreached() {
    let recorded = recorded();
    let left_pad = Identity::parse("pkg:npm/left-pad").unwrap();
    let why = branches(&recorded).head(&left_pad, "stable").unwrap_err();
    assert!(
        why.contains("pkg:npm/left-pad names no repository on GitHub"),
        "{why}"
    );
    assert!(recorded.ran().is_empty());
}

/// GitHub is asked of the owner, the name, the branch and the commit, and
/// of nothing else of the checkout: no environment is added, and the
/// checkout's path is no argument.
#[test]
fn dependency_channel_branch_asks_only_owner_name_branch_and_commit() {
    let recorded = recorded();
    let lookup = branches(&recorded);
    lookup.head(&schemas(), "stable").unwrap();
    lookup.on_line(&schemas(), "stable", BEHIND).unwrap();
    assert_eq!(
        recorded.ran(),
        vec![
            "gh api repos/boomdrivedev/schemas/branches/stable".to_string(),
            format!("gh api repos/boomdrivedev/schemas/compare/stable...{BEHIND}"),
        ]
    );
    assert!(recorded
        .environments
        .lock()
        .unwrap()
        .iter()
        .all(|(_, added)| added.is_empty()));
}

/// What the channel `channel` of `repo` answers, timber's answer about it
/// being the one recorded as `file`.
fn asked_of(repo: &str, file: &str, channel: &str) -> Result<ChannelAnswered, String> {
    let recorded = recorded();
    let channels = Channels {
        timber: Versions(Ok(answer(file))),
        drive: on_d1(),
        branches: branches(&recorded),
    };
    let asked = Asked {
        identity: Identity::github("boomdrivedev", repo),
        channel: DependencyChannel::Timber {
            channel: channel.into(),
            component: None,
        },
        commit: None,
    };
    let mut answers = channels.ask(&[asked]).channels;
    answers.pop_first().expect("one channel was asked").1
}

/// A channel that nothing has moved is one that held nothing where the
/// producer's policy declares it, and a name to check where it does not.
#[test]
fn not_yet_the_producers_policy_tells_a_new_channel_from_a_misspelt_one() {
    let flume = |channel: &str| asked_of("flume", "timber-versions-chain.json", channel);
    let nothing = Ok(ChannelAnswered::Timber(ChannelHeld::default()));
    assert_eq!(flume("nightly"), nothing);
    let why = flume("stabel").unwrap_err();
    for word in [
        "nothing has moved stabel yet",
        "boomdrivedev/flume's .config/timber.toml declares no channel stabel",
    ] {
        assert!(why.contains(word), "{why}");
    }
}

/// Where the policy cannot be read, the channel is unreached with both
/// reasons, and never one that held nothing.
#[test]
fn not_yet_a_policy_that_cannot_be_read_leaves_the_channel_unreached() {
    let why = asked_of("sluice", "timber-versions.json", "nightly").unwrap_err();
    for word in [
        "nothing has moved nightly yet",
        "boomdrivedev/sluice's .config/timber.toml could not be read",
        "gh auth login",
    ] {
        assert!(why.contains(word), "{why}");
    }
}

/// timber's answer about flume, counting each time it is asked.
struct Counting {
    calls: Cell<usize>,
}

impl VersionsSource for Counting {
    fn versions(&self, drive: &str, owner: &str, name: &str) -> Result<Value, String> {
        assert_eq!((drive, owner, name), ("d1", "boomdrivedev", "flume"));
        self.calls.set(self.calls.get() + 1);
        Ok(answer("timber-versions-chain.json"))
    }
}

/// Two pins of flume on `stable` ask timber once, and two pins of schemas
/// at one commit ask GitHub for the branch once and compare the commit
/// once; each pin is given its channel's one answer.
#[test]
fn dependency_channel_one_channel_is_asked_once_for_two_pins() {
    let recorded = recorded();
    let channels = Channels {
        timber: Counting {
            calls: Cell::new(0),
        },
        drive: on_d1(),
        branches: branches(&recorded),
    };
    let stable = DependencyChannel::Timber {
        channel: "stable".into(),
        component: None,
    };
    let branch = DependencyChannel::Git {
        branch: "stable".into(),
    };
    let flume = Identity::github("boomdrivedev", "flume");
    let ask = |identity: &Identity, channel: &DependencyChannel, commit: Option<&str>| Asked {
        identity: identity.clone(),
        channel: channel.clone(),
        commit: commit.map(str::to_string),
    };
    let answers = channels.ask(&[
        ask(&flume, &stable, None),
        ask(
            &flume,
            &stable,
            Some("5b1f0a2e3c4d5e6f7a8b9c0d1e2f3a4b5c6d7e8f"),
        ),
        ask(&schemas(), &branch, Some(BEHIND)),
        ask(&schemas(), &branch, Some(BEHIND)),
    ]);
    assert_eq!(channels.timber.calls.get(), 1);
    assert_eq!(
        recorded.ran(),
        vec![
            "gh api repos/boomdrivedev/schemas/branches/stable".to_string(),
            format!("gh api repos/boomdrivedev/schemas/compare/stable...{BEHIND}"),
        ]
    );
    let held = ChannelHeld {
        head: Some("0.31.2".into()),
        versions: vec!["0.31.0".into(), "0.31.2".into()],
        ..ChannelHeld::default()
    };
    assert_eq!(
        answers.answer(&flume, &stable, None),
        ChannelAnswer::Held(held.clone())
    );
    assert_eq!(
        answers.answer(&flume, &stable, Some("5b1f0a2e")),
        ChannelAnswer::Held(held)
    );
    assert_eq!(answers.head(&flume, &stable), Ok(Some("0.31.2".into())));
    assert_eq!(
        answers.answer(&schemas(), &branch, Some(BEHIND)),
        ChannelAnswer::OnLine(OnLine {
            head: SCHEMAS_HEAD.into(),
            commit: BEHIND.into(),
            on_line: true,
        })
    );
    assert_eq!(
        answers.head(&schemas(), &branch),
        Ok(Some(SCHEMAS_HEAD.into()))
    );
}

fn npm_query(name: &str) -> Query {
    Query::of_identity(Identity::parse(&format!("pkg:npm/{name}")).unwrap())
}

const CHECKOUT: &str = "/work/checkout";

/// npm runs its probe and `npm view` alone, each with the checkout as its
/// working directory.
#[test]
fn sixty_five_npm_runs_read_only_in_the_checkout() {
    let recorded = recorded();
    let npm = Npm::new(&recorded, CHECKOUT);
    npm.list_releases(&[npm_query("react")]);
    assert_eq!(
        recorded.ran(),
        vec!["npm --version", "npm view react time versions --json"]
    );
    assert!(recorded
        .runs
        .lock()
        .unwrap()
        .iter()
        .all(|(_, dir)| dir == std::path::Path::new(CHECKOUT)));
}

/// Each version npm's registry lists, dated by its publish time and linked
/// to its page on npmjs.com.
#[test]
fn c3_npm_lists_each_version_dated_and_linked() {
    let recorded = recorded();
    let npm = Npm::new(&recorded, CHECKOUT);
    let listed = npm.list_releases(&[npm_query("react")]);
    let Listing::Listed(react) = &listed[0].1 else {
        panic!("react was not listed: {:?}", listed[0].1)
    };
    let release = |version: &str| react.iter().find(|r| r.version == version).unwrap();
    assert_eq!(
        release("18.3.1").date.as_deref(),
        Some("2024-04-26T16:42:26.496Z")
    );
    assert_eq!(
        release("18.3.1").link,
        "https://www.npmjs.com/package/react/v/18.3.1"
    );
    assert_eq!(
        release("19.0.0").date.as_deref(),
        Some("2024-12-05T18:10:21.804Z")
    );
    assert_eq!(
        release("19.0.0").link,
        "https://www.npmjs.com/package/react/v/19.0.0"
    );
    assert!(react.iter().all(|r| r.prerelease.is_none() && !r.withdrawn));
}

/// A package npm does not know is unreached with npm's words.
#[test]
fn forty_three_npm_e404_is_unreached() {
    let recorded = recorded();
    let npm = Npm::new(&recorded, CHECKOUT);
    let listed = npm.list_releases(&[npm_query("left-padd"), npm_query("react")]);
    assert!(
        matches!(&listed[0].1, Listing::Unreached(why) if why.contains("E404") && why.contains("left-padd"))
    );
    assert!(matches!(&listed[1].1, Listing::Listed(_)));
}

/// A call stopped at the family's limit is unreached, saying so.
#[test]
fn forty_three_an_npm_call_stopped_is_unreached() {
    let words = "`npm view slow time versions --json` with npm was still going after 30s, the most a try may take, and was stopped";
    let (_root, recorded) = made(&[
        (
            "npm",
            "npm --version",
            json!({"exit": 0, "stdout": "11.19.0\n"}),
        ),
        (
            "npm",
            "npm view slow time versions --json",
            json!({ "stopped": words }),
        ),
    ]);
    let npm = Npm::new(&recorded, CHECKOUT);
    let listed = npm.list_releases(&[npm_query("slow")]);
    assert_eq!(listed[0].1, Listing::Unreached(words.to_string()));
}

/// npm not found on the asker's path runs for no identity.
#[test]
fn c3_npm_not_found_does_not_run() {
    let (_root, recorded) = made(&[("npm", "npm --version", json!({"not_found": true}))]);
    let npm = Npm::new(&recorded, CHECKOUT);
    assert!(!npm.runs());
    let listed = npm.list_releases(&[npm_query("react")]);
    assert!(matches!(&listed[0].1, Listing::Unreached(why) if why.contains("does not run")));
    assert!(recorded.ran().iter().all(|call| call == "npm --version"));
}

/// A probe that fails or is stopped says so, in place of not found, and
/// its lookup asks about no identity.
#[test]
fn sixty_five_a_failed_probe_says_why() {
    let stopped =
        "`go version` with go was still going after 30s, the most a try may take, and was stopped";
    let (_root, recorded) = made(&[
        (
            "npm",
            "npm --version",
            json!({"exit": 1, "stderr": "npm error code MODULE_NOT_FOUND"}),
        ),
        ("go", "go version", json!({ "stopped": stopped })),
    ]);
    let npm = Npm::new(&recorded, CHECKOUT);
    assert!(!npm.runs());
    let listed = npm.list_releases(&[npm_query("react")]);
    let Listing::Unreached(why) = &listed[0].1 else {
        panic!("react was listed: {:?}", listed[0].1)
    };
    assert!(
        why.contains("`npm --version` failed: npm error code MODULE_NOT_FOUND"),
        "{why}"
    );
    assert!(
        why.contains("does not run") && !why.contains("not found on"),
        "{why}"
    );

    let go = Go::new(&recorded, CHECKOUT);
    let cobra = Query::of_identity(Identity::parse("pkg:golang/github.com/spf13/cobra").unwrap());
    let listed = go.list_releases(&[cobra]);
    let Listing::Unreached(why) = &listed[0].1 else {
        panic!("cobra was listed: {:?}", listed[0].1)
    };
    assert!(
        why.contains("probe was stopped") && why.contains(stopped),
        "{why}"
    );
    assert_eq!(recorded.ran(), vec!["npm --version", "go version"]);
}

/// Go lists every version of a module, retracted ones marked withdrawn,
/// each without its `v`, dated and linked to pkg.go.dev.
#[test]
fn c3_go_lists_retracted_versions_withdrawn() {
    let recorded = recorded();
    let go = Go::new(&recorded, CHECKOUT);
    let module =
        |path: &str| Query::of_identity(Identity::parse(&format!("pkg:golang/{path}")).unwrap());
    let listed = go.list_releases(&[
        module("github.com/klauspost/compress"),
        module("github.com/spf13/cobra"),
    ]);
    let Listing::Listed(compress) = &listed[0].1 else {
        panic!("compress was not listed: {:?}", listed[0].1)
    };
    let release = |list: &[headwater_core::seams::Listed], version: &str| {
        list.iter()
            .find(|r| r.version == version)
            .unwrap_or_else(|| panic!("{version} is not listed"))
            .clone()
    };
    let retracted = release(compress, "1.18.1");
    assert!(retracted.withdrawn);
    assert!(retracted.date.is_some());
    assert_eq!(
        retracted.link,
        "https://pkg.go.dev/github.com/klauspost/compress@v1.18.1"
    );
    assert!(release(compress, "1.14.2").withdrawn);
    let next = release(compress, "1.18.2");
    assert!(!next.withdrawn);
    assert_eq!(
        next.link,
        "https://pkg.go.dev/github.com/klauspost/compress@v1.18.2"
    );
    assert!(next.date.is_some());

    let Listing::Listed(cobra) = &listed[1].1 else {
        panic!("cobra was not listed: {:?}", listed[1].1)
    };
    assert_eq!(cobra.len(), 27);
    let fix = release(cobra, "1.8.1");
    assert_eq!(fix.tag, "v1.8.1");
    assert!(!fix.withdrawn);
    assert_eq!(fix.link, "https://pkg.go.dev/github.com/spf13/cobra@v1.8.1");
    assert!(fix.date.is_some());
    assert!(recorded.ran()[0] == "go version");
    assert!(recorded
        .runs
        .lock()
        .unwrap()
        .iter()
        .all(|(_, dir)| dir == std::path::Path::new(CHECKOUT)));
    // Every `go list` runs read-only, `-mod=readonly` among its arguments,
    // and no command is given `GOFLAGS`, so the asker's own stands as given,
    // from the shell or from `go env -w`.
    let environments = recorded.environments.lock().unwrap();
    let listing: Vec<_> = environments
        .iter()
        .filter(|(call, _)| call.starts_with("go list"))
        .collect();
    assert_eq!(listing.len(), 4);
    for (call, _) in listing {
        assert!(call.starts_with("go list -mod=readonly -m "), "{call}");
    }
    for (call, env) in environments.iter() {
        assert!(
            env.iter().all(|(name, _)| name != "GOFLAGS"),
            "{call}: {env:?}"
        );
    }
}

/// mise lists a core tool's versions for the tool as its declaration
/// writes it, with mise's dates, linked to its release.
#[test]
fn c3_mise_lists_a_core_tools_versions() {
    let recorded = recorded();
    let mise = Mise::new(&recorded, CHECKOUT);
    let node = Query {
        tool: Some("node".into()),
        ..Query::of_identity(Identity::github("nodejs", "node"))
    };
    let listed = mise.list_releases(&[node]);
    assert_eq!(listed[0].0.to_string(), "pkg:github/nodejs/node");
    let Listing::Listed(versions) = &listed[0].1 else {
        panic!("node was not listed: {:?}", listed[0].1)
    };
    let release = |version: &str| versions.iter().find(|r| r.version == version).unwrap();
    assert_eq!(
        release("22.11.0").date.as_deref(),
        Some("2024-10-29T00:00:00.0Z")
    );
    assert_eq!(
        release("22.12.0").link,
        "https://github.com/nodejs/node/releases/tag/v22.12.0"
    );
    assert_eq!(
        release("22.11.0").link,
        "https://github.com/nodejs/node/releases/tag/v22.11.0"
    );
    assert!(release("22.12.0").date.is_some());
    assert_eq!(
        recorded.ran(),
        vec!["mise --version", "mise ls-remote --json --prerelease node"]
    );
    assert!(recorded
        .runs
        .lock()
        .unwrap()
        .iter()
        .all(|(_, dir)| dir == std::path::Path::new(CHECKOUT)));
}

fn pypi(name: &str) -> Query {
    Query::of_identity(Identity::parse(&format!("pkg:pypi/{name}")).unwrap())
}

/// PyPI's JSON simple API, each version dated by its first file's upload
/// time, and withdrawn where every file of it is yanked.
#[test]
fn c3_python_index_marks_a_yanked_version_withdrawn() {
    let recorded = recorded();
    let index = PythonIndex {
        http: &recorded,
        environment: None,
    };
    let listed = index.list_releases(&[pypi("requests"), pypi("fastapi")]);
    let Listing::Listed(requests) = &listed[0].1 else {
        panic!("requests was not listed: {:?}", listed[0].1)
    };
    let release = |list: &[headwater_core::seams::Listed], version: &str| {
        list.iter()
            .find(|r| r.version == version)
            .unwrap_or_else(|| panic!("{version} is not listed"))
            .clone()
    };
    let yanked = release(requests, "2.32.0");
    assert!(yanked.withdrawn);
    assert_eq!(yanked.date.as_deref(), Some("2024-05-20T16:08:19.530618Z"));
    let fixed = release(requests, "2.32.2");
    assert!(!fixed.withdrawn);
    assert_eq!(fixed.date.as_deref(), Some("2024-05-21T18:51:29.562156Z"));
    assert_eq!(fixed.link, "https://pypi.org/project/requests/2.32.2/");
    let Listing::Listed(fastapi) = &listed[1].1 else {
        panic!("fastapi was not listed: {:?}", listed[1].1)
    };
    assert!(!release(fastapi, "0.115.4").withdrawn);
    // The two are asked at once, so either may be recorded first.
    let asked = recorded.requests.lock().unwrap().clone();
    let page = asked
        .iter()
        .find(|(url, _)| url == "https://pypi.org/simple/requests/")
        .expect("requests' index page was not asked");
    assert_eq!(
        page.1,
        vec![(
            "Accept".to_string(),
            "application/vnd.pypi.simple.v1+json".to_string()
        )]
    );
}

/// With no index declared, the one the environment names is asked, and no
/// other; its user information alone is the credential.
#[test]
fn c3_python_index_from_the_environment() {
    let page = json!({"status": 200, "body": {"meta": {"api-version": "1.1"}, "name": "fastapi",
        "files": [{"filename": "fastapi-0.115.4-py3-none-any.whl", "upload-time": "2024-10-27T16:11:24Z", "yanked": false}]}});
    let (_root, recorded) = made(&[(
        "python-index",
        "https://pypi.example.com/simple/fastapi/",
        page,
    )]);
    let index = PythonIndex {
        http: &recorded,
        environment: Some("https://pypi.example.com/simple".into()),
    };
    let listed = index.list_releases(&[pypi("fastapi")]);
    assert!(matches!(&listed[0].1, Listing::Listed(l) if l[0].version == "0.115.4"));
    assert_eq!(
        recorded.asked(),
        vec!["https://pypi.example.com/simple/fastapi/"]
    );

    let index = PythonIndex {
        http: &recorded,
        environment: Some("https://me:not-a-secret@pypi.example.com/simple/".into()),
    };
    index.list_releases(&[pypi("fastapi")]);
    let asked = recorded.requests.lock().unwrap().clone();
    assert_eq!(asked[1].0, "https://pypi.example.com/simple/fastapi/");
    assert!(asked[1]
        .1
        .iter()
        .any(|(name, value)| name == "Authorization" && value.starts_with("Basic ")));
}

/// The index a declaration carries is asked before the one the environment
/// names, and the environment's is the first of `UV_DEFAULT_INDEX`,
/// `UV_INDEX_URL` and `PIP_INDEX_URL` that is set.
#[test]
fn c3_python_index_declared_before_the_environment() {
    use headwater_lookups::python_index::environment_index_from;
    let given = |set: &'static [(&'static str, &'static str)]| {
        move |name: &str| {
            set.iter()
                .find(|(n, _)| *n == name)
                .map(|(_, v)| v.to_string())
        }
    };
    assert_eq!(
        environment_index_from(given(&[
            ("PIP_INDEX_URL", "https://pip.example.com/simple"),
            ("UV_INDEX_URL", "https://uv-url.example.com/simple"),
            ("UV_DEFAULT_INDEX", "https://uv.example.com/simple"),
        ])),
        Some("https://uv.example.com/simple".to_string())
    );
    assert_eq!(
        environment_index_from(given(&[
            ("PIP_INDEX_URL", "https://pip.example.com/simple"),
            ("UV_INDEX_URL", "https://uv-url.example.com/simple"),
            ("UV_DEFAULT_INDEX", ""),
        ])),
        Some("https://uv-url.example.com/simple".to_string())
    );
    assert_eq!(
        environment_index_from(given(&[(
            "PIP_INDEX_URL",
            "https://pip.example.com/simple"
        )])),
        Some("https://pip.example.com/simple".to_string())
    );
    assert_eq!(environment_index_from(given(&[])), None);

    let page = json!({"status": 200, "body": {"meta": {"api-version": "1.1"}, "name": "fastapi",
        "files": [{"filename": "fastapi-0.115.4-py3-none-any.whl", "upload-time": "2024-10-27T16:11:24Z", "yanked": false}]}});
    let (_root, recorded) = made(&[(
        "python-index",
        "https://declared.example.com/simple/fastapi/",
        page,
    )]);
    let index = PythonIndex {
        http: &recorded,
        environment: Some("https://me:not-a-secret@pypi.example.com/simple".into()),
    };
    let declared = Query {
        registry: Some("https://declared.example.com/simple".into()),
        ..pypi("fastapi")
    };
    let listed = index.list_releases(&[declared]);
    assert!(matches!(&listed[0].1, Listing::Listed(l) if l[0].version == "0.115.4"));
    let asked = recorded.requests.lock().unwrap().clone();
    assert_eq!(asked.len(), 1);
    assert_eq!(asked[0].0, "https://declared.example.com/simple/fastapi/");
    assert!(asked[0].1.iter().all(|(name, _)| name != "Authorization"));
}

/// A `go list` stopped at the family's limit leaves that identity
/// unreached, saying so, and every other identity answered.
#[test]
fn forty_three_a_go_call_stopped_leaves_the_others_answered() {
    let words = "`go list -mod=readonly -m -versions -retracted -json example.com/slow` with go was still going after 30s, the most a try may take, and was stopped";
    let (_root, recorded) = made(&[
        (
            "go",
            "go version",
            json!({"exit": 0, "stdout": "go version go1.23.4\n"}),
        ),
        (
            "go",
            "go list -mod=readonly -m -versions -retracted -json example.com/slow",
            json!({ "stopped": words }),
        ),
        (
            "go",
            "go list -mod=readonly -m -versions -retracted -json example.com/fast",
            json!({"exit": 0, "stdout": {"Path": "example.com/fast", "Versions": ["v1.0.0"]}}),
        ),
        (
            "go",
            "go list -mod=readonly -m -retracted -json example.com/fast@v1.0.0",
            json!({"exit": 0, "stdout": {"Path": "example.com/fast", "Version": "v1.0.0", "Time": "2026-01-02T03:04:05Z"}}),
        ),
    ]);
    let go = Go::new(&recorded, CHECKOUT);
    let module =
        |path: &str| Query::of_identity(Identity::parse(&format!("pkg:golang/{path}")).unwrap());
    let listed = go.list_releases(&[module("example.com/slow"), module("example.com/fast")]);
    assert_eq!(listed[0].1, Listing::Unreached(words.to_string()));
    let Listing::Listed(fast) = &listed[1].1 else {
        panic!("fast was not listed: {:?}", listed[1].1)
    };
    assert_eq!(fast[0].version, "1.0.0");
    assert_eq!(fast[0].date.as_deref(), Some("2026-01-02T03:04:05Z"));
}

/// A declaration that carries no registry is asked of crates.io's sparse
/// index.
#[test]
fn c3_cargo_index_of_no_registry_is_crates_io() {
    let recorded = recorded();
    let index = CargoIndex { http: &recorded };
    let listed = index.list_releases(&[cargo("serde", None)]);
    assert!(matches!(&listed[0].1, Listing::Listed(l) if !l.is_empty()));
    assert_eq!(
        recorded.asked(),
        vec!["https://index.crates.io/se/rd/serde"]
    );
}

fn cargo(name: &str, registry: Option<&str>) -> Query {
    Query {
        registry: registry.map(str::to_string),
        ..Query::of_identity(Identity::parse(&format!("pkg:cargo/{name}")).unwrap())
    }
}

/// crates.io's sparse index, each version dated by its publish time and
/// withdrawn where yanked, linked to crates.io.
#[test]
fn c3_cargo_index_marks_a_yanked_version_withdrawn() {
    let recorded = recorded();
    let index = CargoIndex { http: &recorded };
    let listed = index.list_releases(&[cargo(
        "serde",
        Some("registry+https://github.com/rust-lang/crates.io-index"),
    )]);
    let Listing::Listed(serde) = &listed[0].1 else {
        panic!("serde was not listed: {:?}", listed[0].1)
    };
    let release = |version: &str| serde.iter().find(|r| r.version == version).unwrap();
    assert!(release("1.0.95").withdrawn);
    let next = release("1.0.96");
    assert!(!next.withdrawn);
    assert!(next.date.is_some());
    assert_eq!(next.link, "https://crates.io/crates/serde/1.0.96");
    assert_eq!(
        release("1.0.215").date.as_deref(),
        Some("2024-11-11T21:04:04Z")
    );
    assert_eq!(
        recorded.asked(),
        vec!["https://index.crates.io/se/rd/serde"]
    );
    assert!(recorded.requests.lock().unwrap()[0].1.is_empty());
}

/// A registry with no sparse index is unreached, and nothing is asked.
#[test]
fn c3_cargo_index_of_a_git_registry_is_unreached() {
    let recorded = recorded();
    let index = CargoIndex { http: &recorded };
    let listed = index.list_releases(&[cargo(
        "serde",
        Some("registry+https://git.example.com/index.git"),
    )]);
    assert!(matches!(&listed[0].1, Listing::Unreached(why) if why.contains("no sparse index")));
    assert!(recorded.asked().is_empty());
}

/// deps.dev is asked by the identity's system and package name alone, with
/// no key and nothing else.
#[test]
fn thirty_seven_deps_dev_is_asked_by_system_and_name_alone() {
    let recorded = recorded();
    let deps_dev = DepsDev { http: &recorded };
    let listed = deps_dev.list_releases(&[npm_query("%40babel/core")]);
    assert!(matches!(&listed[0].1, Listing::Listed(_)));
    let asked = recorded.requests.lock().unwrap().clone();
    assert_eq!(
        asked,
        vec![(
            "https://api.deps.dev/v3/systems/npm/packages/%40babel%2Fcore".to_string(),
            vec![]
        )]
    );
}

/// A type deps.dev does not hold is unreached, and nothing is sent.
#[test]
fn c3_deps_dev_holds_no_github_type() {
    let recorded = recorded();
    let deps_dev = DepsDev { http: &recorded };
    let listed = deps_dev.list_releases(&[query("jdx", "mise")]);
    assert!(
        matches!(&listed[0].1, Listing::Unreached(why) if why.contains("holds no github type"))
    );
    assert!(recorded.asked().is_empty());
}

/// Each version in its normal spelling, dated by deps.dev's publish time,
/// and linked to its page on deps.dev.
#[test]
fn c3_deps_dev_lists_a_version_dated_and_linked() {
    let recorded = recorded();
    let deps_dev = DepsDev { http: &recorded };
    let listed = deps_dev.list_releases(&[pypi("fastapi")]);
    let Listing::Listed(fastapi) = &listed[0].1 else {
        panic!("fastapi was not listed: {:?}", listed[0].1)
    };
    let release = fastapi.iter().find(|r| r.version == "0.115.4").unwrap();
    assert_eq!(release.date.as_deref(), Some("2024-10-27T22:02:00Z"));
    assert_eq!(release.link, "https://deps.dev/pypi/fastapi/0.115.4");
}

/// A package deps.dev does not know is unreached naming the status, and
/// one asked beside it is listed.
#[test]
fn forty_three_deps_dev_404_is_unreached() {
    let recorded = recorded();
    let deps_dev = DepsDev { http: &recorded };
    let listed = deps_dev.list_releases(&[npm_query("left-padd"), npm_query("react")]);
    assert!(matches!(&listed[0].1, Listing::Unreached(why) if why.contains("404")));
    assert!(matches!(&listed[1].1, Listing::Listed(l) if !l.is_empty()));
}

/// A watch-list entry naming an npm package with its upstream on GitHub
/// lists that repository's releases under its identity, by its tag scheme,
/// and the query names the repository alone.
#[test]
fn s11_a_stated_upstream_lists_its_releases() {
    let page = json!({"data": {"r0": {"releases": {"pageInfo": {"hasNextPage": false, "endCursor": null}, "nodes": [
        {"tagName": "cli-v1.3.0", "url": "https://github.com/acme/cli/releases/tag/cli-v1.3.0",
         "publishedAt": "2026-11-02T09:00:00Z", "createdAt": "2026-11-02T09:00:00Z",
         "isPrerelease": false, "isDraft": false, "description": "## cli 1.3.0\n"},
        {"tagName": "lib-v4.0.0", "url": "https://github.com/acme/cli/releases/tag/lib-v4.0.0",
         "publishedAt": "2026-11-01T09:00:00Z", "createdAt": "2026-11-01T09:00:00Z",
         "isPrerelease": false, "isDraft": false, "description": ""}
    ]}}}});
    let recorded = Recorded {
        pages: RefCell::new(VecDeque::from([Ok(page)])),
        sent: RefCell::new(vec![]),
    };
    let entry = Query {
        tag_scheme: TagScheme {
            prefix: "cli-v".into(),
            calendar: false,
        },
        upstream: Some(Identity::github("acme", "cli")),
        ..npm_query("acme-cli")
    };
    let listed = GitHubReleases::new(&recorded).list_releases(&[entry]);
    assert_eq!(listed[0].0.to_string(), "pkg:npm/acme-cli");
    let Listing::Listed(releases) = &listed[0].1 else {
        panic!("acme-cli was not listed: {:?}", listed[0].1)
    };
    assert_eq!(releases.len(), 1);
    assert_eq!(releases[0].version, "1.3.0");
    assert_eq!(
        releases[0].link,
        "https://github.com/acme/cli/releases/tag/cli-v1.3.0"
    );
    let sent = recorded.sent.borrow();
    assert!(sent[0].contains("repository(owner: \"acme\", name: \"cli\")"));
    assert!(!sent[0].contains("acme-cli"));
}

/// A stated upstream's tag is spelled by the identity's rules, so a PyPI
/// identity's `v2.0.0rc1` is PEP 440's `2.0.0rc1`, the spelling the Python
/// index gives the same release.
#[test]
fn c1_a_stated_upstreams_tag_in_pep_440s_spelling() {
    let page = json!({"data": {"r0": {"releases": {"pageInfo": {"hasNextPage": false, "endCursor": null}, "nodes": [
        {"tagName": "v2.0.0rc1", "url": "https://github.com/acme/tool/releases/tag/v2.0.0rc1",
         "publishedAt": "2026-11-02T09:00:00Z", "createdAt": "2026-11-02T09:00:00Z",
         "isPrerelease": true, "isDraft": false, "description": ""},
        {"tagName": "v1.0.0-post1", "url": "https://github.com/acme/tool/releases/tag/v1.0.0-post1",
         "publishedAt": "2026-11-01T09:00:00Z", "createdAt": "2026-11-01T09:00:00Z",
         "isPrerelease": false, "isDraft": false, "description": ""}
    ]}}}});
    let recorded = Recorded {
        pages: RefCell::new(VecDeque::from([Ok(page)])),
        sent: RefCell::new(vec![]),
    };
    let entry = Query {
        upstream: Some(Identity::github("acme", "tool")),
        ..Query::of_identity(Identity::parse("pkg:pypi/acme-tool").unwrap())
    };
    let listed = GitHubReleases::new(&recorded).list_releases(&[entry]);
    let Listing::Listed(releases) = &listed[0].1 else {
        panic!("acme-tool was not listed: {:?}", listed[0].1)
    };
    let versions: Vec<(&str, &str)> = releases
        .iter()
        .map(|r| (r.tag.as_str(), r.version.as_str()))
        .collect();
    assert_eq!(
        versions,
        vec![("v2.0.0rc1", "2.0.0rc1"), ("v1.0.0-post1", "1.0.0.post1")]
    );
}

/// An npm identity with no upstream stated is unreached, and nothing is
/// sent for it.
#[test]
fn forty_three_an_npm_identity_with_no_upstream_is_unreached() {
    let recorded = Recorded {
        pages: RefCell::new(VecDeque::new()),
        sent: RefCell::new(vec![]),
    };
    let listed = GitHubReleases::new(&recorded).list_releases(&[npm_query("react")]);
    assert!(
        matches!(&listed[0].1, Listing::Unreached(why) if why.contains("neither on GitHub nor stated an upstream"))
    );
    assert!(recorded.sent.borrow().is_empty());
}

/// OSV's API answering from recorded answers: each batched request from
/// the next one recorded, each advisory from its own, keeping every
/// request it was sent, its path and its body.
#[derive(Default)]
struct RecordedOsv {
    batches: RefCell<VecDeque<Result<Value, String>>>,
    vulns: BTreeMap<String, Result<Value, String>>,
    sent: RefCell<Vec<(String, Option<Value>)>>,
}

impl RecordedOsv {
    fn new(batches: Vec<Result<Value, String>>, vulns: &[&str]) -> RecordedOsv {
        RecordedOsv {
            batches: RefCell::new(batches.into()),
            vulns: vulns
                .iter()
                .map(|id| (id.to_string(), Ok(answer(&format!("osv-vuln-{id}.json")))))
                .collect(),
            sent: RefCell::new(vec![]),
        }
    }

    fn posts(&self) -> Vec<Value> {
        self.sent
            .borrow()
            .iter()
            .filter_map(|(_, body)| body.clone())
            .collect()
    }

    fn gets(&self) -> Vec<String> {
        self.sent
            .borrow()
            .iter()
            .filter(|(_, body)| body.is_none())
            .map(|(path, _)| path.clone())
            .collect()
    }
}

impl OsvApi for &RecordedOsv {
    fn post(&self, path: &str, body: &Value) -> Result<Value, String> {
        assert_eq!(path, "/v1/querybatch");
        self.sent
            .borrow_mut()
            .push((path.to_string(), Some(body.clone())));
        self.batches
            .borrow_mut()
            .pop_front()
            .expect("no more recorded batches")
    }

    fn get(&self, path: &str) -> Result<Value, String> {
        self.sent.borrow_mut().push((path.to_string(), None));
        let id = path
            .strip_prefix("/v1/vulns/")
            .expect("a path of an advisory");
        self.vulns
            .get(id)
            .cloned()
            .unwrap_or_else(|| panic!("no recorded answer for {id}"))
    }
}

fn asked(purl: &str, version: &str) -> AdvisoryQuery {
    AdvisoryQuery {
        identity: Identity::parse(purl).unwrap(),
        version: version.into(),
    }
}

/// OSV knows the Package URL types whose versions it matches, and no
/// other, a flake's `pkg:github` inputs among them.
#[test]
fn c5_osv_knows_the_types_whose_versions_it_matches() {
    let recorded = RecordedOsv::default();
    let osv = Osv::new(&recorded);
    for purl in [
        "pkg:npm/lodash",
        "pkg:pypi/requests",
        "pkg:cargo/time",
        "pkg:golang/golang.org/x/net",
        "pkg:maven/org.apache.logging.log4j/log4j-core",
        "pkg:nuget/newtonsoft.json",
        "pkg:gem/rails",
    ] {
        assert!(osv.knows(&Identity::parse(purl).unwrap()), "{purl}");
    }
    for purl in [
        "pkg:github/boomdrivedev/sluice",
        "pkg:github/tj-actions/changed-files",
        "pkg:docker/library/alpine",
    ] {
        assert!(!osv.knows(&Identity::parse(purl).unwrap()), "{purl}");
    }
    assert_eq!(osv.name(), "osv");
    assert!(recorded.sent.borrow().is_empty());
}

/// A thousand queries a request; a thousand and one versions are two
/// requests, and each version OSV names no advisory for is read with none.
#[test]
fn c5_osv_queries_a_thousand_a_request() {
    let empty = |n: usize| Ok(json!({ "results": vec![json!({}); n] }));
    let recorded = RecordedOsv::new(vec![empty(1000), empty(1)], &[]);
    let queries: Vec<AdvisoryQuery> = (0..1001)
        .map(|n| asked(&format!("pkg:npm/package-{n}"), "1.0.0"))
        .collect();
    let read = Osv::new(&recorded).read_advisories(&queries);
    let posts = recorded.posts();
    assert_eq!(posts.len(), 2);
    assert_eq!(posts[0]["queries"].as_array().unwrap().len(), 1000);
    assert_eq!(posts[1]["queries"].as_array().unwrap().len(), 1);
    assert_eq!(
        posts[1]["queries"][0]["package"]["purl"],
        "pkg:npm/package-1000"
    );
    assert_eq!(read.len(), 1001);
    assert!(read.iter().all(|(_, a)| *a == Advisories::Read(vec![])));
    assert!(recorded.gets().is_empty());
}

/// A batched request names each identity as its Package URL and its
/// version and nothing else of the repository; each advisory is then asked
/// by its identity alone.
#[test]
fn c5_osv_queries_name_only_identities_and_versions() {
    let recorded = RecordedOsv::new(
        vec![Ok(answer("osv-querybatch-lodash-4.17.20.json"))],
        &[
            "GHSA-29mw-wpgm-hmr9",
            "GHSA-35jh-r3h4-6jhm",
            "GHSA-r5fr-rjxr-66jc",
            "GHSA-xxjr-mmjv-4gpg",
        ],
    );
    Osv::new(&recorded).read_advisories(&[asked("pkg:npm/lodash", "4.17.20")]);
    assert_eq!(
        recorded.posts(),
        vec![json!({"queries":[{"package":{"purl":"pkg:npm/lodash"},"version":"4.17.20"}]})]
    );
    assert_eq!(
        recorded.posts()[0].to_string(),
        r#"{"queries":[{"package":{"purl":"pkg:npm/lodash"},"version":"4.17.20"}]}"#
    );
    assert_eq!(
        recorded.gets(),
        vec![
            "/v1/vulns/GHSA-29mw-wpgm-hmr9",
            "/v1/vulns/GHSA-35jh-r3h4-6jhm",
            "/v1/vulns/GHSA-r5fr-rjxr-66jc",
            "/v1/vulns/GHSA-xxjr-mmjv-4gpg",
        ]
    );
}

/// A query OSV answers with a page token is asked again alone with it, and
/// the advisories of every page are the query's. OSV gave no token for any
/// version recorded here, so the two pages replay its answer for lodash at
/// 4.17.20 in its form, split in two.
#[test]
fn c5_osv_queries_follow_each_page_token() {
    let recorded = RecordedOsv::new(
        vec![
            Ok(answer("osv-querybatch-page-1.json")),
            Ok(answer("osv-querybatch-page-2.json")),
        ],
        &["GHSA-29mw-wpgm-hmr9", "GHSA-35jh-r3h4-6jhm"],
    );
    let read = Osv::new(&recorded).read_advisories(&[
        asked("pkg:npm/lodash", "4.17.20"),
        asked("pkg:cargo/time", "0.3.47"),
    ]);
    let posts = recorded.posts();
    assert_eq!(posts.len(), 2);
    assert_eq!(
        posts[1],
        json!({"queries":[{"package":{"purl":"pkg:npm/lodash"},"version":"4.17.20",
            "page_token":"CiEKGUdIU0EtMzVqaC1yM2g0LTZqaG0QARoCbnB"}]})
    );
    let Advisories::Read(lodash) = &read[0].1 else {
        panic!("lodash was not read: {:?}", read[0].1)
    };
    let ids: Vec<&str> = lodash.iter().map(|a| a.id.as_str()).collect();
    assert_eq!(ids, vec!["GHSA-35jh-r3h4-6jhm", "GHSA-29mw-wpgm-hmr9"]);
    assert_eq!(read[1].1, Advisories::Read(vec![]));
}

/// The advisories of a read answer, or the test fails naming the answer.
fn read_of(answer: &Advisories) -> &[Advisory] {
    match answer {
        Advisories::Read(advisories) => advisories,
        Advisories::Unreached(why) => panic!("unreached: {why}"),
    }
}

/// An advisory two versions name is read once and given for both, with its
/// identity, aliases, summary, its database's severity and its link, each
/// as OSV gave it.
#[test]
fn c5_osv_reads_each_advisory_once() {
    let recorded = RecordedOsv::new(
        vec![Ok(answer("osv-querybatch-lodash-4.17.19-4.17.20.json"))],
        &[
            "GHSA-29mw-wpgm-hmr9",
            "GHSA-35jh-r3h4-6jhm",
            "GHSA-r5fr-rjxr-66jc",
            "GHSA-xxjr-mmjv-4gpg",
        ],
    );
    let read = Osv::new(&recorded).read_advisories(&[
        asked("pkg:npm/lodash", "4.17.19"),
        asked("pkg:npm/lodash", "4.17.20"),
    ]);
    let gets = recorded.gets();
    assert_eq!(gets.len(), 4);
    assert_eq!(
        gets.iter()
            .filter(|p| p.as_str() == "/v1/vulns/GHSA-35jh-r3h4-6jhm")
            .count(),
        1
    );
    for (query, answer) in &read {
        let ghsa = read_of(answer)
            .iter()
            .find(|a| a.id == "GHSA-35jh-r3h4-6jhm")
            .unwrap_or_else(|| panic!("{} names no GHSA-35jh-r3h4-6jhm", query.version));
        assert_eq!(ghsa.aliases, vec!["CVE-2021-23337"]);
        assert_eq!(ghsa.summary.as_deref(), Some("Command Injection in lodash"));
        assert_eq!(ghsa.database_severity.as_deref(), Some("HIGH"));
        assert_eq!(ghsa.withdrawn, None);
        assert_eq!(
            ghsa.link,
            "https://osv.dev/vulnerability/GHSA-35jh-r3h4-6jhm"
        );
    }
    assert_eq!(
        read.iter()
            .map(|(q, _)| q.version.as_str())
            .collect::<Vec<_>>(),
        vec!["4.17.19", "4.17.20"]
    );
}

/// A severity entry is given with its type and vector as OSV gives them,
/// and no score of headwater's own; a database that gives no severity word
/// is given with none.
#[test]
fn c5_osv_reads_a_cvss_vector_as_given() {
    let recorded = RecordedOsv::new(
        vec![Ok(answer("osv-querybatch-time-0.1.0.json"))],
        &["GHSA-wcg3-cvx6-7396", "RUSTSEC-2020-0071"],
    );
    let read = Osv::new(&recorded).read_advisories(&[asked("pkg:cargo/time", "0.1.0")]);
    let rustsec = read_of(&read[0].1)
        .iter()
        .find(|a| a.id == "RUSTSEC-2020-0071")
        .unwrap();
    assert_eq!(
        rustsec.severity,
        vec![Severity {
            kind: "CVSS_V3".into(),
            score: "CVSS:3.1/AV:L/AC:L/PR:N/UI:N/S:U/C:N/I:N/A:H".into(),
        }]
    );
    assert_eq!(rustsec.database_severity, None);
    assert_eq!(
        rustsec.aliases,
        vec!["CVE-2020-26235", "GHSA-wcg3-cvx6-7396"]
    );
    let json = serde_json::to_value(rustsec).unwrap();
    assert_eq!(
        json["severity"],
        json!([{"type": "CVSS_V3", "score": "CVSS:3.1/AV:L/AC:L/PR:N/UI:N/S:U/C:N/I:N/A:H"}])
    );
}

/// A version OSV answers with no advisory is read with none, never
/// unreached, and no advisory is asked after.
#[test]
fn c5_osv_reads_no_advisory_as_none() {
    let recorded = RecordedOsv::new(vec![Ok(answer("osv-querybatch-time-0.3.47.json"))], &[]);
    let read = Osv::new(&recorded).read_advisories(&[asked("pkg:cargo/time", "0.3.47")]);
    assert_eq!(
        read,
        vec![(asked("pkg:cargo/time", "0.3.47"), Advisories::Read(vec![]))]
    );
    assert!(recorded.gets().is_empty());
}

/// OSV answering a batched request with HTTP 503 leaves every version of
/// it unreached naming `HTTP 503`; an answer that does not read leaves
/// them unreached saying so.
#[test]
fn forty_seven_osv_unreached_by_http_503() {
    let recorded = RecordedOsv::new(vec![Err("HTTP 503".into())], &[]);
    let read = Osv::new(&recorded).read_advisories(&[
        asked("pkg:npm/lodash", "4.17.20"),
        asked("pkg:cargo/time", "0.1.0"),
    ]);
    assert_eq!(read.len(), 2);
    assert!(read
        .iter()
        .all(|(_, a)| *a == Advisories::Unreached("HTTP 503".into())));
    assert!(recorded.gets().is_empty());

    let recorded = RecordedOsv::new(vec![Ok(json!({"results": [{}]}))], &[]);
    let read = Osv::new(&recorded).read_advisories(&[
        asked("pkg:npm/lodash", "4.17.20"),
        asked("pkg:cargo/time", "0.1.0"),
    ]);
    assert!(read
        .iter()
        .all(|(_, a)| matches!(a, Advisories::Unreached(why) if why.contains("answered 1 of 2"))));
}

/// An advisory that cannot be read leaves the query naming it unreached,
/// naming the advisory and why, and every other query read.
#[test]
fn forty_seven_osv_unreached_by_an_advisory_that_cannot_be_read() {
    let mut recorded = RecordedOsv::new(
        vec![Ok(answer("osv-querybatch-lodash-4.17.20-time-0.1.0.json"))],
        &[
            "GHSA-29mw-wpgm-hmr9",
            "GHSA-r5fr-rjxr-66jc",
            "GHSA-xxjr-mmjv-4gpg",
            "GHSA-wcg3-cvx6-7396",
            "RUSTSEC-2020-0071",
        ],
    );
    recorded.vulns.insert(
        "GHSA-35jh-r3h4-6jhm".into(),
        Err("https://api.osv.dev did not answer: timeout".into()),
    );
    let read = Osv::new(&recorded).read_advisories(&[
        asked("pkg:npm/lodash", "4.17.20"),
        asked("pkg:cargo/time", "0.1.0"),
    ]);
    assert!(
        matches!(&read[0].1, Advisories::Unreached(why)
            if why.contains("GHSA-35jh-r3h4-6jhm") && why.contains("timeout")),
        "{:?}",
        read[0].1
    );
    let time: Vec<&str> = read_of(&read[1].1).iter().map(|a| a.id.as_str()).collect();
    assert_eq!(time, vec!["GHSA-wcg3-cvx6-7396", "RUSTSEC-2020-0071"]);
}

/// The release lookup `branch` over `recorded`, binding the schema sets to
/// `branch`.
fn branch_releases<'a>(recorded: &'a Answers, branch: &str) -> BranchReleases<&'a Answers> {
    BranchReleases {
        branches: branches(recorded),
        bound: [(schemas(), branch.to_string())].into(),
    }
}

/// The one listing of the schema sets that the lookup `branch` gives.
fn branch_listing(recorded: &Answers, branch: &str) -> Listing {
    let lookup = branch_releases(recorded, branch);
    assert_eq!(lookup.name(), "branch");
    let mut listed = lookup.list_releases(&[Query::of_identity(schemas())]);
    assert_eq!(listed.len(), 1);
    assert_eq!(listed[0].0, schemas());
    listed.remove(0).1
}

/// A branch's head answered with its commit and `message`, dated.
fn head_answer(message: Option<&str>) -> Value {
    let mut commit = json!({"committer": {"date": "2026-12-11T18:04:00Z"}});
    if let Some(message) = message {
        commit["message"] = json!(message);
    }
    json!({"exit": 0, "stdout": {"name": "stable", "commit": {"sha": SCHEMAS_HEAD, "commit": commit}}})
}

#[test]
fn branch_pin_lookup_lists_the_head_as_its_one_release() {
    let recorded = recorded();
    let Listing::Listed(releases) = branch_listing(&recorded, "stable") else {
        panic!("the head was not listed");
    };
    assert_eq!(releases.len(), 1);
    let head = &releases[0];
    assert_eq!(head.version, SCHEMAS_HEAD);
    assert_eq!(head.tag, SCHEMAS_HEAD);
    assert_eq!(head.date.as_deref(), Some("2026-12-11T18:04:00Z"));
    assert_eq!(
        head.link,
        format!("https://github.com/boomdrivedev/schemas/commit/{SCHEMAS_HEAD}")
    );
    assert_eq!(head.prerelease, Some(false));
    assert!(!head.withdrawn);
    // The head, its date and its message are read in one answer.
    assert_eq!(
        recorded.ran(),
        vec!["gh api repos/boomdrivedev/schemas/branches/stable".to_string()]
    );
}

#[test]
fn branch_pin_lookup_gives_the_message_as_notes() {
    let recorded = recorded();
    let Listing::Listed(releases) = branch_listing(&recorded, "stable") else {
        panic!("the head was not listed");
    };
    assert_eq!(
        releases[0].notes,
        Some((
            "branch".to_string(),
            NotesAnswer::Text(
                "control-plane-v1.9.0 (archive sha256:dba0c4f8e1b27a93d5c6e0f1a2b3c4d5e6f708192a3b4c5d6e7f8091a2b3c4d5)"
                    .to_string()
            )
        ))
    );
}

#[test]
fn branch_pin_lookup_an_empty_message_wrote_nothing() {
    let (_root, recorded) = made(&[(
        "git",
        "gh api repos/boomdrivedev/schemas/branches/stable",
        head_answer(Some("")),
    )]);
    let Listing::Listed(releases) = branch_listing(&recorded, "stable") else {
        panic!("the head was not listed");
    };
    assert_eq!(
        releases[0].notes,
        Some(("branch".to_string(), NotesAnswer::WroteNothing))
    );
}

#[test]
fn branch_pin_lookup_an_answer_with_no_message_is_notes_unread() {
    let (_root, recorded) = made(&[(
        "git",
        "gh api repos/boomdrivedev/schemas/branches/stable",
        head_answer(None),
    )]);
    let Listing::Listed(releases) = branch_listing(&recorded, "stable") else {
        panic!("the head was not listed");
    };
    let Some((lookup, NotesAnswer::Unread(why))) = &releases[0].notes else {
        panic!("the notes were read: {:?}", releases[0].notes);
    };
    assert_eq!(lookup, "branch");
    assert!(why.contains("no message"), "{why}");
    assert_eq!(releases[0].version, SCHEMAS_HEAD);
}

#[test]
fn branch_pin_lookup_no_such_branch_is_unreached() {
    let recorded = recorded();
    let Listing::Unreached(why) = branch_listing(&recorded, "stabel") else {
        panic!("a branch GitHub does not know was listed");
    };
    assert!(why.contains("stabel"), "{why}");
    assert!(why.contains("Branch not found (HTTP 404)"), "{why}");
}

/// A channel that moved to 1.3.0, back to 1.2.3 and to 1.3.0 again gives the
/// moment of the last move to each.
#[test]
fn moved_at_is_the_last_move_to_each_version() {
    let moves = |at: &[i64]| -> Vec<Value> {
        at.iter()
            .map(|at| json!({"channel": "stable", "moved_at": at}))
            .collect()
    };
    let version = |version: &str, at: &[i64]| {
        json!({"component": "repository", "version": version, "index": format!("sha256:{version}"),
            "moves": moves(at), "notes": {"answer": "ok", "value": ""}})
    };
    let answer = json!({"answer": "ok", "value": {"repositories": [{
    "repository": {"owner": "acme", "name": "cli"},
    "channels": [{"component": "repository", "channel": "stable", "head": {"answer": "ok",
        "value": {"version": "1.3.0", "index": "sha256:1.3.0", "moved_at": 1_795_000_180}}}],
    "versions": [
        version("1.2.3", &[1_795_000_000, 1_795_000_120]),
        version("1.3.0", &[1_795_000_060, 1_795_000_180])
    ]}]}});
    let cli = Bound {
        identity: Identity::github("acme", "cli"),
        channel: "stable".into(),
        component: None,
    };
    let held = ask_held(&Versions(Ok(answer)), &on_d1(), &cli).unwrap();
    assert_eq!(held.moves, ["1.2.3", "1.3.0", "1.2.3", "1.3.0"]);
    let moved_at: Vec<(&str, &str)> = held
        .moved_at
        .iter()
        .map(|(version, at)| (version.as_str(), at.as_str()))
        .collect();
    assert_eq!(
        moved_at,
        [
            ("1.2.3", "2026-11-18T11:08:40Z"),
            ("1.3.0", "2026-11-18T11:09:40Z")
        ]
    );
}
