//! A scan from the command line's own code, over a checkout on disk or a
//! reading built here, and recorded lookups: the binding gives each
//! identity its lookup (51; C.3), every known pin is asked of OSV (59),
//! and the binary's capture of a repository no lookup is asked about.

use std::cell::RefCell;
use std::path::{Path, PathBuf};
use std::process::Command;

use headwater::render;
use headwater::scan::{report, scan, Lookups};
use headwater_core::config::Config;
use headwater_core::declaration::{Declaration, Dependency, Deps, Pin};
use headwater_core::report::{AdvisoriesStatus, Status};
use headwater_core::{Identity, Options, Reading, RepositoryState, TagScheme};
use headwater_lookups::github::GraphQl;
use headwater_lookups::osv::OsvApi;
use headwater_lookups::timber::StatusSource;
use serde_json::{json, Value};

const LOCK: &str = r#"{"nodes": {
  "sluice": {"original": {"type": "github", "owner": "boomdrivedev", "repo": "sluice", "ref": "v0.21.2"}},
  "worktrunk": {"original": {"type": "github", "owner": "max-sixty", "repo": "worktrunk", "ref": "v0.80.0"}},
  "root": {"inputs": {"sluice": "sluice", "worktrunk": "worktrunk"}}}, "root": "root", "version": 7}"#;

const CONFIG: &str = r#"
[tiers.family]
prefixes = ["pkg:github/boomdrivedev/"]

[[timber]]
identities = ["pkg:github/boomdrivedev/sluice"]
channel = "stable"
"#;

fn checkout(dir: &Path, lock: &str, config: Option<&str>) {
    std::fs::write(dir.join("flake.lock"), lock).unwrap();
    if let Some(config) = config {
        std::fs::create_dir_all(dir.join(".config")).unwrap();
        std::fs::write(dir.join(".config/headwater.toml"), config).unwrap();
    }
}

/// GitHub's answer for worktrunk alone; a query naming sluice fails the test.
struct GitHub;

impl GraphQl for GitHub {
    fn query(&self, query: &str) -> Result<Value, String> {
        assert!(
            !query.contains("sluice"),
            "GitHub was asked of an identity timber answers for (C.3)"
        );
        assert!(query.contains("name: \"worktrunk\""));
        Ok(
            json!({"data": {"r0": {"releases": {"pageInfo": {"hasNextPage": false, "endCursor": null}, "nodes": [
                {"tagName": "v0.82.0", "url": "https://github.com/max-sixty/worktrunk/releases/tag/v0.82.0",
                 "publishedAt": "2026-11-14T00:00:00Z", "createdAt": "2026-11-14T00:00:00Z",
                 "isPrerelease": false, "isDraft": false, "description": "## Release Notes\n"}
            ]}}}}),
        )
    }
}

/// timber's status of sluice: the stable channel at 0.22.0, though 0.22.1
/// is published (S17).
struct TimberHost;

impl StatusSource for TimberHost {
    fn status(&self, owner: &str, name: &str) -> Result<Value, String> {
        assert_eq!((owner, name), ("boomdrivedev", "sluice"));
        Ok(
            json!({"answer": "ok", "value": {"channels": {"answer": "ok", "value": {"channels": [
                {"channel": {"component": null, "name": "stable"},
                 "at": {"answer": "ok", "value": {"state": "at", "read": "source",
                        "head": {"to": {"version": "0.22.0", "index": "sha256:1"}, "at": 1795000000}, "chain": []}},
                 "notes": [{"version": "0.22.0", "index": "sha256:1", "notes": {"answer": "ok", "value": "## v0.22.0\n"}}]}
            ]}}}}),
        )
    }
}

/// OSV, asked of nothing: a scan of a flake's inputs alone never reaches
/// it, since it knows no `pkg:github` identity (C.5).
struct NoOsv;

impl OsvApi for NoOsv {
    fn post(&self, _: &str, body: &Value) -> Result<Value, String> {
        panic!("OSV was asked {body}")
    }
    fn get(&self, path: &str) -> Result<Value, String> {
        panic!("OSV was asked {path}")
    }
}

/// OSV answering every batched request with `batch` and GHSA-35jh-r3h4-6jhm
/// as it gives it, keeping each request's body.
struct RecordedOsv {
    batch: Value,
    sent: RefCell<Vec<Value>>,
}

impl OsvApi for &RecordedOsv {
    fn post(&self, path: &str, body: &Value) -> Result<Value, String> {
        assert_eq!(path, "/v1/querybatch");
        self.sent.borrow_mut().push(body.clone());
        Ok(self.batch.clone())
    }
    fn get(&self, path: &str) -> Result<Value, String> {
        assert_eq!(path, "/v1/vulns/GHSA-35jh-r3h4-6jhm");
        Ok(
            json!({"id": "GHSA-35jh-r3h4-6jhm", "summary": "Command Injection in lodash",
            "aliases": ["CVE-2021-23337"], "database_specific": {"severity": "HIGH"},
            "severity": [{"type": "CVSS_V3", "score": "CVSS:3.1/AV:N/AC:L/PR:H/UI:N/S:U/C:H/I:H/A:H"}]}),
        )
    }
}

/// OSV, answering every batched request with HTTP 503.
struct Unavailable;

impl OsvApi for Unavailable {
    fn post(&self, _: &str, _: &Value) -> Result<Value, String> {
        Err("HTTP 503".into())
    }
    fn get(&self, path: &str) -> Result<Value, String> {
        panic!("OSV was asked {path} after it answered HTTP 503")
    }
}

/// GitHub, answering every repository asked with no release.
struct NoReleases;

impl GraphQl for NoReleases {
    fn query(&self, query: &str) -> Result<Value, String> {
        let empty = json!({"releases": {"pageInfo": {"hasNextPage": false, "endCursor": null}, "nodes": []}});
        let n = query.matches("repository(").count();
        let data: serde_json::Map<String, Value> =
            (0..n).map(|i| (format!("r{i}"), empty.clone())).collect();
        Ok(json!({ "data": data }))
    }
}

/// timber, never asked: the readings built here bind it nothing.
struct NoTimber;

impl StatusSource for NoTimber {
    fn status(&self, owner: &str, name: &str) -> Result<Value, String> {
        panic!("timber was asked of {owner}/{name}")
    }
}

fn declared(location: &str, pin: Pin) -> Declaration {
    Declaration {
        description: "fixture".into(),
        location: location.into(),
        says: String::new(),
        pin,
        label: None,
        tag_scheme: Some(TagScheme::default()),
        range: None,
        claims: vec![],
        upstream: None,
    }
}

/// A reading of lodash at 4.17.20 and 4.17.21, named alike by two tiers;
/// left-pad at an unknown pin; and sluice on GitHub at 0.97.2.
fn npm_reading(config: &str) -> Reading {
    let npm = |name: &str, declarations| Dependency {
        identity: Identity::parse(&format!("pkg:npm/{name}")).unwrap(),
        declarations,
    };
    Reading {
        state: RepositoryState {
            path: PathBuf::from("/work/fixture"),
            commit: Some("4f2e9c1".into()),
            changes: false,
        },
        deps: Deps {
            dependencies: vec![
                npm(
                    "lodash",
                    vec![
                        declared(
                            "package-lock.json#/packages/a",
                            Pin::Known("4.17.20".into()),
                        ),
                        declared(
                            "package-lock.json#/packages/b",
                            Pin::Known("4.17.21".into()),
                        ),
                        declared(
                            "apps/package-lock.json#/packages/a",
                            Pin::Known("4.17.20".into()),
                        ),
                    ],
                ),
                npm(
                    "left-pad",
                    vec![declared(
                        "package.json#/dependencies/left-pad",
                        Pin::Unknown("a git branch".into()),
                    )],
                ),
                Dependency {
                    identity: Identity::github("boomdrivedev", "sluice"),
                    declarations: vec![declared(
                        "flake.lock#/nodes/sluice",
                        Pin::Known("0.97.2".into()),
                    )],
                },
            ],
            unread: vec![],
        },
        config: Config::parse(config).unwrap(),
        descriptions: vec!["fixture".into()],
    }
}

const ALIKE: &str = r#"
[tiers.a]
identities = ["pkg:npm/lodash"]

[tiers.b]
identities = ["pkg:npm/lodash"]
"#;

fn options() -> Options {
    Options {
        notes_bytes: None,
        asked_at: "2026-11-19T12:00:00Z".into(),
        headwater: "0.0.0".into(),
    }
}

/// S17, C.3, C.7: a flake's tool bound to timber's stable channel reports
/// the channel's head alone, at level minor; every other GitHub input is
/// GitHub's.
#[test]
fn s17_the_binding_gives_each_identity_its_lookup() {
    let dir = tempfile::tempdir().unwrap();
    checkout(dir.path(), LOCK, Some(CONFIG));
    let report = scan(
        dir.path(),
        Lookups {
            github: GitHub,
            timber: TimberHost,
            osv: NoOsv,
        },
        &options(),
    );

    let family = report.tiers.iter().find(|t| t.name == "family").unwrap();
    let sluice = &family.dependencies[0];
    assert_eq!(sluice.status, Status::Read);
    let newer = sluice.newer.as_ref().unwrap();
    assert_eq!(newer.len(), 1);
    assert_eq!(
        (newer[0].version.as_str(), newer[0].level.as_str()),
        ("0.22.0", "minor")
    );
    assert_eq!(newer[0].attested[0].lookup, "timber");

    let default = report.tiers.iter().find(|t| t.name == "default").unwrap();
    let worktrunk = &default.dependencies[0];
    assert_eq!(
        worktrunk.newer.as_ref().unwrap()[0].release,
        "pkg:github/max-sixty/worktrunk@0.82.0"
    );
    assert_eq!(
        report.binding.release_lookups,
        vec!["github-releases", "timber"]
    );
}

/// 51: a binding that names only GitHub's lookup leaves timber unasked.
#[test]
fn fifty_one_the_binding_names_its_lookups() {
    struct Nobody;
    impl StatusSource for Nobody {
        fn status(&self, _: &str, _: &str) -> Result<Value, String> {
            panic!("timber was asked though the binding names only GitHub's lookup")
        }
    }
    struct Both;
    impl GraphQl for Both {
        fn query(&self, _: &str) -> Result<Value, String> {
            let empty = json!({"releases": {"pageInfo": {"hasNextPage": false, "endCursor": null}, "nodes": []}});
            Ok(json!({"data": {"r0": empty.clone(), "r1": empty}}))
        }
    }
    let dir = tempfile::tempdir().unwrap();
    let config = format!("{CONFIG}\n[binding]\nrelease_lookups = [\"github-releases\"]\n");
    checkout(dir.path(), LOCK, Some(&config));
    let report = scan(
        dir.path(),
        Lookups {
            github: Both,
            timber: Nobody,
            osv: NoOsv,
        },
        &options(),
    );
    assert_eq!(report.binding.release_lookups, vec!["github-releases"]);
}

/// 59, 18: OSV is asked about each distinct known pin of every dependency
/// it knows, whichever tier names it, and about no unknown pin and no
/// identity it does not know; and the unplaced lodash carries its
/// advisories.
#[test]
fn fifty_nine_every_known_pin_is_asked_of_osv() {
    let recorded = RecordedOsv {
        batch: json!({"results": [
            {"vulns": [{"id": "GHSA-35jh-r3h4-6jhm", "modified": "2026-10-17T02:55:38.085813Z"}]},
            {}
        ]}),
        sent: RefCell::new(vec![]),
    };
    let report = report(
        &npm_reading(ALIKE),
        Lookups {
            github: NoReleases,
            timber: NoTimber,
            osv: &recorded,
        },
        &options(),
    );
    assert_eq!(
        *recorded.sent.borrow(),
        vec![json!({"queries": [
            {"package": {"purl": "pkg:npm/lodash"}, "version": "4.17.20"},
            {"package": {"purl": "pkg:npm/lodash"}, "version": "4.17.21"}
        ]})]
    );
    let lodash = &report.unplaced[0];
    assert_eq!(lodash.identity.to_string(), "pkg:npm/lodash");
    assert_eq!(
        lodash.advisories.status,
        AdvisoriesStatus::Read { affected: true }
    );
    assert_eq!(lodash.advisories.named[0].advisory, "GHSA-35jh-r3h4-6jhm");
    assert_eq!(lodash.advisories.named[0].pins, vec!["4.17.20"]);
    assert_eq!(report.binding.advisory_lookups, vec!["osv"]);
}

/// 51, C.7: `[binding] advisory_lookups = []` binds no advisory lookup:
/// OSV is asked nothing, though it knows lodash, and the report's binding
/// names no advisory lookup.
#[test]
fn fifty_one_the_binding_names_its_advisory_lookups() {
    let config = format!("{ALIKE}\n[binding]\nadvisory_lookups = []\n");
    let report = report(
        &npm_reading(&config),
        Lookups {
            github: NoReleases,
            timber: NoTimber,
            osv: NoOsv,
        },
        &options(),
    );
    assert!(report.binding.advisory_lookups.is_empty());
    assert_eq!(
        report.unplaced[0].advisories.status,
        AdvisoriesStatus::KnownToNoLookup
    );
}

/// The lines of the text under the dependency `identity`, up to the next.
fn under(text: &str, identity: &str) -> String {
    text.split("\n\n")
        .find(|block| block.lines().next().is_some_and(|l| l.contains(identity)))
        .unwrap_or_else(|| panic!("{identity} is not in the text:\n{text}"))
        .to_string()
}

/// 35, 18: the text gives, under an affected dependency, each advisory
/// with its identity, aliases, severity, the pins it names, its summary
/// and link; and says where a dependency's advisories are unread, and why.
#[test]
fn thirty_five_the_text_gives_each_advisory() {
    let recorded = RecordedOsv {
        batch: json!({"results": [
            {"vulns": [{"id": "GHSA-35jh-r3h4-6jhm", "modified": "2026-10-17T02:55:38.085813Z"}]},
            {}
        ]}),
        sent: RefCell::new(vec![]),
    };
    let affected = report(
        &npm_reading(""),
        Lookups {
            github: NoReleases,
            timber: NoTimber,
            osv: &recorded,
        },
        &options(),
    );
    let lodash = under(&render::text(&affected), "pkg:npm/lodash");
    for said in [
        "GHSA-35jh-r3h4-6jhm",
        "CVE-2021-23337",
        "HIGH",
        "names 4.17.20 ",
        "Command Injection in lodash",
        "https://osv.dev/vulnerability/GHSA-35jh-r3h4-6jhm",
    ] {
        assert!(
            lodash.contains(said),
            "{said} is not under lodash:\n{lodash}"
        );
    }
    assert!(!lodash.contains("4.17.21 "), "{lodash}");

    let unread = report(
        &npm_reading(""),
        Lookups {
            github: NoReleases,
            timber: NoTimber,
            osv: Unavailable,
        },
        &options(),
    );
    let lodash = under(&render::text(&unread), "pkg:npm/lodash");
    assert!(
        lodash.contains("advisories unread: osv: HTTP 503"),
        "{lodash}"
    );
    assert!(!lodash.contains("advisory GHSA"), "{lodash}");
}

/// The binary says its version, revision and build, as the family's do.
#[test]
fn the_binary_names_its_version_and_revision() {
    let out = Command::new(env!("CARGO_BIN_EXE_headwater"))
        .arg("--version")
        .output()
        .unwrap();
    let said = String::from_utf8(out.stdout).unwrap();
    assert!(said.starts_with("headwater 0.0.0, revision "), "{said}");
    assert!(said.contains(", built by rustc "), "{said}");
}

/// Section 9, millpond C.1: the binary's capture of a repository whose one
/// input no lookup reads ends in a completion naming it, and passes the
/// pack, reaching no network.
#[test]
fn c1_the_binarys_capture_passes_the_pack() {
    let dir = tempfile::tempdir().unwrap();
    let raw = tempfile::tempdir().unwrap();
    checkout(
        dir.path(),
        r#"{"nodes": {"rex": {"original": {"type": "tarball", "url": "https://example.invalid/rex.tar.gz"}},
           "root": {"inputs": {"rex": "rex"}}}, "root": "root", "version": 7}"#,
        None,
    );
    let config = dir.path().join("capture.json");
    std::fs::write(&config, json!({"repository": dir.path()}).to_string()).unwrap();
    let out = Command::new(env!("CARGO_BIN_EXE_headwater"))
        .args(["capture", "--raw-dir"])
        .arg(raw.path())
        .env("CAPTURE_CONFIG", &config)
        .output()
        .unwrap();
    assert!(out.status.success());
    let text = String::from_utf8(out.stdout).unwrap();
    let lines: Vec<&str> = text.lines().collect();
    assert!(
        weir_pack::check_lines(&lines, weir_pack::RawPlace::Folder(raw.path()), true).is_empty()
    );
    assert_eq!(lines.len(), 1);
    assert!(lines[0].contains("type tarball"));
}
