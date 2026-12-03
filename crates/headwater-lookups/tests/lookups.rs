//! The lookups against their recorded answers (37): what each sends, and
//! what it lists from what it was given.

use std::cell::RefCell;
use std::collections::{BTreeMap, VecDeque};

use headwater_core::seams::{
    Advisories, Advisory, AdvisoryLookup, AdvisoryQuery, Listing, NotesAnswer, Query,
    ReleaseLookup, Severity,
};
use headwater_core::{Identity, TagScheme};
use headwater_lookups::github::{GitHubReleases, GraphQl};
use headwater_lookups::osv::{Osv, OsvApi};
use headwater_lookups::timber::{Bound, StatusSource, Timber};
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
    Query {
        identity: Identity::github(owner, repo),
        tag_scheme: TagScheme::default(),
    }
}

/// C.3, 43, 37: GitHub's releases, paged; a draft is none; a tag the
/// scheme does not spell is none; GitHub's flag marks a prerelease; a body
/// is the notes whole; a missing repository is unreached with GitHub's
/// words; and the queries name only the repositories and cursors.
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

/// 43: a lookup that cannot be reached says so for every identity asked.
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

/// 37, C.3: fifty repositories a query.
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

struct Status(Result<Value, String>);

impl StatusSource for Status {
    fn status(&self, _owner: &str, _name: &str) -> Result<Value, String> {
        self.0.clone()
    }
}

fn bound(channel: &str) -> Bound {
    Bound {
        identity: Identity::github("boomdrivedev", "sluice"),
        channel: channel.into(),
        component: None,
    }
}

/// C.3, C.4, S17: timber's lookup lists the channel's head alone, dated by
/// its promotion, linked to its tag, with the notes its index carries.
#[test]
fn s17_timber_lists_the_channels_head_alone() {
    let lookup = Timber {
        source: Status(Ok(answer("timber-status.json"))),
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

    let empty = Timber {
        source: Status(Ok(answer("timber-status.json"))),
        bound: vec![bound("beta")],
    };
    assert_eq!(
        empty.list_releases(&[query("boomdrivedev", "sluice")])[0].1,
        Listing::Listed(vec![])
    );

    let missing = Timber {
        source: Status(Ok(answer("timber-status.json"))),
        bound: vec![bound("nightly")],
    };
    assert!(
        matches!(&missing.list_releases(&[query("boomdrivedev", "sluice")])[0].1,
        Listing::Unreached(why) if why.contains("no channel nightly"))
    );
}

/// 43: no serving process, or a refusal, is unreached with the reason.
#[test]
fn forty_three_timber_unreached() {
    let down = Timber {
        source: Status(Err("connection refused".into())),
        bound: vec![bound("stable")],
    };
    assert!(
        matches!(&down.list_releases(&[query("boomdrivedev", "sluice")])[0].1,
        Listing::Unreached(why) if why.contains("connection refused"))
    );
    let refused = serde_json::json!({"answer": "ok", "value": {"channels": {"answer": "refused",
        "refused": {"why": {"not_landed": {"branch": "main"}}}}}});
    let lookup = Timber {
        source: Status(Ok(refused)),
        bound: vec![bound("stable")],
    };
    assert!(
        matches!(&lookup.list_releases(&[query("boomdrivedev", "sluice")])[0].1,
        Listing::Unreached(why) if why.contains("not_landed"))
    );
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

/// C.5, 51: OSV knows the Package URL types whose versions it matches, and
/// no other, a flake's `pkg:github` inputs among them.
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

/// C.5: a thousand queries a request; a thousand and one versions are two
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

/// 37, 38, C.5: a batched request names each identity as its Package URL
/// and its version and nothing else of the repository; each advisory is
/// then asked by its identity alone.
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

/// 47: a query OSV answers with a page token is asked again alone with
/// it, and the advisories of every page are the query's. OSV gave no token
/// for any version recorded here, so the two pages replay its answer for
/// lodash at 4.17.20 in its form, split in two.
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

/// 47, 11, C.5: an advisory two versions name is read once and given for
/// both, with its identity, aliases, summary, its database's severity and
/// its link, each as OSV gave it.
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

/// 11, 47: a severity entry is given with its type and vector as OSV
/// gives them, and no score of headwater's own; a database that gives no
/// severity word is given with none.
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

/// 47: a version OSV answers with no advisory is read with none, never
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

/// 47: OSV answering a batched request with HTTP 503 leaves every version
/// of it unreached naming `HTTP 503`; an answer that does not read leaves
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

/// 47: an advisory that cannot be read leaves the query naming it
/// unreached, naming the advisory and why, and every other query read.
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
