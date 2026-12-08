//! A scan from the command line's own code, over a checkout on disk or a
//! reading built here, and recorded lookups: the binding gives each
//! identity its lookup, every known pin is asked of OSV, and the binary's
//! capture of a repository no lookup is asked about.

use std::cell::RefCell;
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::process::Command;

use headwater::render;
use headwater::scan::{report, scan, Lookups};
use headwater_core::config::Config;
use headwater_core::declaration::{Declaration, Dependency, Deps, Pin};
use headwater_core::held::{HeldAnswer, TierScans};
use headwater_core::report::{AdvisoriesStatus, Answered, DependencyReport, HeldReport, Status};
use headwater_core::seams::{Listed, Listing};
use headwater_core::store::{GitDirectory, Memory};
use headwater_core::{
    derive, Identity, Options, Reading, Report, RepositoryState, RunAccount, TagScheme,
};
use headwater_lookups::github::GraphQl;
use headwater_lookups::osv::OsvApi;
use headwater_lookups::seams::{key, Answer, Http, Ran, Recorded, Run};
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

/// A checkout whose git tracks `flake.lock`, and the tiers declaration
/// where one is given: a description reads only what git tracks.
fn checkout(dir: &Path, lock: &str, config: Option<&str>) {
    std::fs::write(dir.join("flake.lock"), lock).unwrap();
    if let Some(config) = config {
        std::fs::create_dir_all(dir.join(".config")).unwrap();
        std::fs::write(dir.join(".config/headwater.toml"), config).unwrap();
    }
    for args in [&["init", "-q"][..], &["add", "."][..]] {
        let status = Command::new("git")
            .arg("-C")
            .arg(dir)
            .args(args)
            .status()
            .unwrap();
        assert!(status.success(), "git {args:?}");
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
/// is published.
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

/// OSV, asked of nothing: a scan of identities it does not know, a
/// flake's inputs among them, never reaches it.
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

/// OSV, naming no advisory of any version it is asked about.
struct QuietOsv;

impl OsvApi for QuietOsv {
    fn post(&self, _: &str, body: &Value) -> Result<Value, String> {
        let asked = body["queries"].as_array().map_or(0, Vec::len);
        Ok(json!({"results": vec![json!({}); asked]}))
    }
    fn get(&self, path: &str) -> Result<Value, String> {
        panic!("OSV was asked {path}, though it named no advisory")
    }
}

/// A host with no package manager on its path, whose every request is
/// unreached: the readings built here are of no checkout.
struct Offline;

impl Run for Offline {
    fn run(&self, _: &str, _: &[&str], _: &Path, _: &[(&str, &str)]) -> Ran {
        Ran::NotFound
    }
}

impl Http for Offline {
    fn get(&self, url: &str, _: &[(&str, &str)]) -> Result<Answer, String> {
        Err(format!("{url} is not reached here"))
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

/// timber, never asked.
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
        registry: None,
        tool: None,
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

/// A flake's tool bound to timber's stable channel reports the channel's
/// head alone, at level minor; every other GitHub input is GitHub's.
#[test]
fn s17_the_binding_gives_each_identity_its_lookup() {
    let dir = tempfile::tempdir().unwrap();
    checkout(dir.path(), LOCK, Some(CONFIG));
    let report = scan(
        dir.path(),
        Lookups {
            github: GitHub,
            timber: TimberHost,
            run: &answers(),
            http: &answers(),
            python_index: None,
            osv: NoOsv,
        },
        &Memory::default(),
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

/// A binding that names only GitHub's lookup leaves timber unasked.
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
            run: &answers(),
            http: &answers(),
            python_index: None,
            osv: NoOsv,
        },
        &Memory::default(),
        &options(),
    );
    assert_eq!(report.binding.release_lookups, vec!["github-releases"]);
}

/// OSV is asked about each distinct known pin of every dependency it
/// knows, whichever tier names it, and about no unknown pin and no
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
            run: Offline,
            http: Offline,
            python_index: None,
            osv: &recorded,
        },
        &Memory::default(),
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

/// `[binding] advisory_lookups = []` binds no advisory lookup: OSV is
/// asked nothing, though it knows lodash, and the report's binding names
/// no advisory lookup.
#[test]
fn fifty_one_the_binding_names_its_advisory_lookups() {
    let config = format!("{ALIKE}\n[binding]\nadvisory_lookups = []\n");
    let report = report(
        &npm_reading(&config),
        Lookups {
            github: NoReleases,
            timber: NoTimber,
            run: Offline,
            http: Offline,
            python_index: None,
            osv: NoOsv,
        },
        &Memory::default(),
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

/// The text gives, under an affected dependency, each advisory with its
/// identity, aliases, severity, the pins it names, its summary and link;
/// and says where a dependency's advisories are unread, and why.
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
            run: Offline,
            http: Offline,
            python_index: None,
            osv: &recorded,
        },
        &Memory::default(),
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
            run: Offline,
            http: Offline,
            python_index: None,
            osv: Unavailable,
        },
        &Memory::default(),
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

/// The binary's capture of a repository whose one input no lookup reads
/// ends in a completion naming it, and passes the pack, reaching no
/// network; and it writes the held state of the checkout it read.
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
    // The run wrote the held state of the checkout CAPTURE_CONFIG names.
    assert!(dir.path().join(".git/headwater/held.json").is_file());
}

/// The lookups' answers recorded under headwater-lookups' `tests/answers`.
fn answers() -> Recorded {
    Recorded::new(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../headwater-lookups/tests/answers"
    ))
}

/// A checkout whose git tracks each file given.
fn tracked(dir: &Path, files: &[(&str, &str)]) {
    for (path, text) in files {
        let file = dir.join(path);
        std::fs::create_dir_all(file.parent().unwrap()).unwrap();
        std::fs::write(file, text).unwrap();
    }
    for args in [&["init", "-q"][..], &["add", "."][..]] {
        let status = Command::new("git")
            .arg("-C")
            .arg(dir)
            .args(args)
            .status()
            .unwrap();
        assert!(status.success(), "git {args:?}");
    }
}

/// GitHub that is never asked.
struct NoGitHub;

impl GraphQl for NoGitHub {
    fn query(&self, query: &str) -> Result<Value, String> {
        panic!("GitHub was asked: {query}")
    }
}

fn dependency<'a>(report: &'a Report, identity: &str) -> &'a DependencyReport {
    report
        .tiers
        .iter()
        .flat_map(|t| t.dependencies.iter())
        .find(|d| d.identity.to_string() == identity)
        .unwrap_or_else(|| panic!("{identity} is not in the report"))
}

fn asked_of(report: &Report, identity: &str) -> Vec<String> {
    dependency(report, identity)
        .lookups
        .iter()
        .map(|l| l.lookup.clone())
        .collect()
}

const PACKAGE_JSON: &str = r#"{"dependencies": {"react": "^18.2.0"}}"#;
const PACKAGE_LOCK: &str =
    r#"{"lockfileVersion": 3, "packages": {"node_modules/react": {"version": "18.3.1"}}}"#;

/// Each identity is asked of its own ecosystem's package manager where it
/// runs, and deps.dev of none.
#[test]
fn c3_a_package_manager_first() {
    let dir = tempfile::tempdir().unwrap();
    tracked(
        dir.path(),
        &[
            ("package.json", PACKAGE_JSON),
            ("package-lock.json", PACKAGE_LOCK),
            ("pyproject.toml", "[project]\nname = \"app\"\ndependencies = [\"fastapi>=0.110\"]\n"),
            (
                "uv.lock",
                "version = 1\n\n[[package]]\nname = \"fastapi\"\nversion = \"0.115.4\"\nsource = { registry = \"https://pypi.org/simple\" }\n",
            ),
            ("Cargo.toml", "[package]\nname = \"app\"\nversion = \"0.1.0\"\n\n[dependencies]\nserde = \"1\"\n"),
            (
                "Cargo.lock",
                "version = 4\n\n[[package]]\nname = \"app\"\nversion = \"0.1.0\"\ndependencies = [\"serde\"]\n\n[[package]]\nname = \"serde\"\nversion = \"1.0.215\"\nsource = \"registry+https://github.com/rust-lang/crates.io-index\"\n",
            ),
            ("go.mod", "module example.com/app\n\nrequire github.com/spf13/cobra v1.8.1\n"),
        ],
    );
    let recorded = answers();
    let report = scan(
        dir.path(),
        Lookups {
            github: NoGitHub,
            timber: NoTimber,
            run: &recorded,
            http: &recorded,
            python_index: None,
            osv: QuietOsv,
        },
        &Memory::default(),
        &options(),
    );
    assert_eq!(asked_of(&report, "pkg:npm/react"), vec!["npm"]);
    assert_eq!(asked_of(&report, "pkg:pypi/fastapi"), vec!["python-index"]);
    assert_eq!(asked_of(&report, "pkg:cargo/serde"), vec!["cargo-index"]);
    assert_eq!(
        asked_of(&report, "pkg:golang/github.com/spf13/cobra"),
        vec!["go"]
    );
    assert!(recorded.asked().iter().all(|url| !url.contains("deps.dev")));
    assert_eq!(
        report.binding.release_lookups,
        vec!["cargo-index", "go", "npm", "python-index"]
    );
    let react = dependency(&report, "pkg:npm/react");
    assert!(react
        .newer
        .as_ref()
        .unwrap()
        .iter()
        .any(|r| r.version == "19.0.0"));
    // Each package manager was probed once.
    let ran = recorded.ran();
    assert_eq!(ran.iter().filter(|c| *c == "npm --version").count(), 1);
    assert_eq!(ran.iter().filter(|c| *c == "go version").count(), 1);
}

/// With no Go on the asker's path, deps.dev answers for a Go module, and
/// the Go lookup is asked about nothing.
#[test]
fn c3_deps_dev_where_no_package_manager_runs() {
    let root = tempfile::tempdir().unwrap();
    let url = "https://api.deps.dev/v3/systems/go/packages/github.com%2Fspf13%2Fcobra";
    let name = format!("{}.json", key(url));
    std::fs::create_dir_all(root.path().join("deps-dev")).unwrap();
    std::fs::copy(
        format!(
            "{}/../headwater-lookups/tests/answers/deps-dev/{name}",
            env!("CARGO_MANIFEST_DIR")
        ),
        root.path().join("deps-dev").join(&name),
    )
    .unwrap();
    std::fs::create_dir_all(root.path().join("go")).unwrap();
    std::fs::write(
        root.path()
            .join("go")
            .join(format!("{}.json", key("go version"))),
        json!({"not_found": true}).to_string(),
    )
    .unwrap();
    let dir = tempfile::tempdir().unwrap();
    tracked(
        dir.path(),
        &[(
            "go.mod",
            "module example.com/app\n\nrequire github.com/spf13/cobra v1.8.1\n",
        )],
    );
    let recorded = Recorded::new(root.path());
    let report = scan(
        dir.path(),
        Lookups {
            github: NoGitHub,
            timber: NoTimber,
            run: &recorded,
            http: &recorded,
            python_index: None,
            osv: QuietOsv,
        },
        &Memory::default(),
        &options(),
    );
    let cobra = "pkg:golang/github.com/spf13/cobra";
    assert_eq!(asked_of(&report, cobra), vec!["deps-dev"]);
    assert_eq!(recorded.ran(), vec!["go version"]);
    assert!(dependency(&report, cobra)
        .newer
        .as_ref()
        .unwrap()
        .iter()
        .any(|r| r.version == "1.10.2"));
}

/// A binding of deps.dev alone asks deps.dev, and runs npm for no
/// identity.
#[test]
fn fifty_one_a_binding_of_deps_dev_alone() {
    let dir = tempfile::tempdir().unwrap();
    tracked(
        dir.path(),
        &[
            ("package.json", PACKAGE_JSON),
            ("package-lock.json", PACKAGE_LOCK),
            (
                ".config/headwater.toml",
                "[binding]\nrelease_lookups = [\"deps-dev\"]\n",
            ),
        ],
    );
    let recorded = answers();
    let report = scan(
        dir.path(),
        Lookups {
            github: NoGitHub,
            timber: NoTimber,
            run: &recorded,
            http: &recorded,
            python_index: None,
            osv: QuietOsv,
        },
        &Memory::default(),
        &options(),
    );
    assert_eq!(asked_of(&report, "pkg:npm/react"), vec!["deps-dev"]);
    assert!(recorded.ran().is_empty());
    assert_eq!(report.binding.release_lookups, vec!["deps-dev"]);
}

/// A mise core tool is asked of mise and of GitHub's releases, and a
/// release both list carries each account.
#[test]
fn thirty_nine_a_mise_tool_carries_both_accounts() {
    struct Node;
    impl GraphQl for Node {
        fn query(&self, query: &str) -> Result<Value, String> {
            assert!(query.contains("repository(owner: \"nodejs\", name: \"node\")"));
            Ok(
                json!({"data": {"r0": {"releases": {"pageInfo": {"hasNextPage": false, "endCursor": null}, "nodes": [
                    {"tagName": "v22.12.0", "url": "https://github.com/nodejs/node/releases/tag/v22.12.0",
                     "publishedAt": "2024-12-03T15:19:31Z", "createdAt": "2024-12-03T15:19:31Z",
                     "isPrerelease": false, "isDraft": false, "description": "## 2024-12-03, Version 22.12.0\n"}
                ]}}}}),
            )
        }
    }
    let dir = tempfile::tempdir().unwrap();
    tracked(
        dir.path(),
        &[("mise.toml", "[tools]\nnode = \"22.11.0\"\n")],
    );
    let recorded = answers();
    let report = scan(
        dir.path(),
        Lookups {
            github: Node,
            timber: NoTimber,
            run: &recorded,
            http: &recorded,
            python_index: None,
            osv: NoOsv,
        },
        &Memory::default(),
        &options(),
    );
    let node = "pkg:github/nodejs/node";
    assert_eq!(asked_of(&report, node), vec!["mise", "github-releases"]);
    let release = dependency(&report, node)
        .newer
        .as_ref()
        .unwrap()
        .iter()
        .find(|r| r.version == "22.12.0")
        .unwrap()
        .clone();
    let accounts: Vec<&str> = release.attested.iter().map(|a| a.lookup.as_str()).collect();
    assert_eq!(accounts, vec!["mise", "github-releases"]);
}

/// An identity the binding names for timber, while timber is not bound, is
/// asked of its package manager, whose probe runs for it.
#[test]
fn fifty_one_timbers_identity_unbound_asks_its_package_manager() {
    struct Sluice;
    impl GraphQl for Sluice {
        fn query(&self, query: &str) -> Result<Value, String> {
            assert!(query.contains("repository(owner: \"boomdrivedev\", name: \"sluice\")"));
            Ok(
                json!({"data": {"r0": {"releases": {"pageInfo": {"hasNextPage": false, "endCursor": null}, "nodes": []}}}}),
            )
        }
    }
    let dir = tempfile::tempdir().unwrap();
    tracked(
        dir.path(),
        &[
            (
                "mise.toml",
                "[tools]\n\"github:boomdrivedev/sluice\" = \"0.21.2\"\n",
            ),
            (
                ".config/headwater.toml",
                "[binding]\nrelease_lookups = [\"github-releases\", \"mise\"]\n\n[[timber]]\nidentities = [\"pkg:github/boomdrivedev/sluice\"]\nchannel = \"stable\"\n",
            ),
        ],
    );
    let answers = tempfile::tempdir().unwrap();
    let mise = answers.path().join("mise");
    std::fs::create_dir_all(&mise).unwrap();
    for (call, answer) in [
        (
            "mise --version",
            json!({"exit": 0, "stdout": "2026.10.10\n"}),
        ),
        (
            "mise ls-remote --json --prerelease github:boomdrivedev/sluice",
            json!({"exit": 0, "stdout": [{"version": "0.21.2"}, {"version": "0.22.0"}]}),
        ),
    ] {
        std::fs::write(mise.join(format!("{}.json", key(call))), answer.to_string()).unwrap();
    }
    let recorded = Recorded::new(answers.path());
    let report = scan(
        dir.path(),
        Lookups {
            github: Sluice,
            timber: NoTimber,
            run: &recorded,
            http: &recorded,
            python_index: None,
            osv: NoOsv,
        },
        &Memory::default(),
        &options(),
    );
    let sluice = "pkg:github/boomdrivedev/sluice";
    assert_eq!(asked_of(&report, sluice), vec!["mise", "github-releases"]);
    assert_eq!(
        recorded.ran(),
        vec![
            "mise --version",
            "mise ls-remote --json --prerelease github:boomdrivedev/sluice"
        ]
    );
}

/// An npm and a PyPI identity whose declaration states an upstream on
/// GitHub are asked of GitHub's releases, the stated repository named in
/// the query and the identity in neither.
#[test]
fn sixty_eight_a_stated_upstream_is_asked_of_github() {
    struct Upstreams;
    impl GraphQl for Upstreams {
        fn query(&self, query: &str) -> Result<Value, String> {
            assert!(query.contains("repository(owner: \"acme\", name: \"cli\")"));
            assert!(query.contains("repository(owner: \"acme\", name: \"tool\")"));
            assert!(!query.contains("acme-cli") && !query.contains("acme-tool"));
            let empty = json!({"releases": {"pageInfo": {"hasNextPage": false, "endCursor": null}, "nodes": []}});
            Ok(json!({"data": {"r0": empty, "r1": empty}}))
        }
    }
    let dir = tempfile::tempdir().unwrap();
    tracked(
        dir.path(),
        &[
            (
                ".config/headwater-watch.toml",
                "[[entry]]\nname = \"acme-cli\"\npurl = \"pkg:npm/acme-cli\"\npin = \"1.2.0\"\nupstream = \"acme/cli\"\n\n[[entry]]\nname = \"acme-tool\"\npurl = \"pkg:pypi/acme-tool\"\npin = \"2.0.0\"\nupstream = \"acme/tool\"\n",
            ),
            (
                ".config/headwater.toml",
                "[binding]\nrelease_lookups = [\"github-releases\"]\n",
            ),
        ],
    );
    let recorded = answers();
    let report = scan(
        dir.path(),
        Lookups {
            github: Upstreams,
            timber: NoTimber,
            run: &recorded,
            http: &recorded,
            python_index: None,
            osv: QuietOsv,
        },
        &Memory::default(),
        &options(),
    );
    assert_eq!(
        asked_of(&report, "pkg:npm/acme-cli"),
        vec!["github-releases"]
    );
    assert_eq!(
        asked_of(&report, "pkg:pypi/acme-tool"),
        vec!["github-releases"]
    );
    assert!(recorded.ran().is_empty());
    assert!(recorded.asked().is_empty());
}

/// A container image is known to no lookup, and none is asked.
#[test]
fn fifty_eight_a_container_image_is_known_to_no_lookup() {
    let dir = tempfile::tempdir().unwrap();
    tracked(dir.path(), &[("Dockerfile", "FROM node:22.11.0\n")]);
    let recorded = answers();
    let report = scan(
        dir.path(),
        Lookups {
            github: NoGitHub,
            timber: NoTimber,
            run: &recorded,
            http: &recorded,
            python_index: None,
            osv: NoOsv,
        },
        &Memory::default(),
        &options(),
    );
    assert_eq!(
        dependency(&report, "pkg:docker/library/node").status,
        Status::KnownToNoLookup
    );
    assert!(recorded.ran().is_empty() && recorded.asked().is_empty());
}

/// GitHub listing one release, 1.0.0, of each repository asked, and
/// keeping each repository asked.
#[derive(Default)]
struct OneRelease {
    asked: RefCell<Vec<String>>,
}

impl GraphQl for &OneRelease {
    fn query(&self, query: &str) -> Result<Value, String> {
        let release = json!({"releases": {"pageInfo": {"hasNextPage": false, "endCursor": null}, "nodes": [
            {"tagName": "v1.0.0", "url": "https://example.invalid/v1.0.0",
             "publishedAt": "2026-11-14T00:00:00Z", "createdAt": "2026-11-14T00:00:00Z",
             "isPrerelease": false, "isDraft": false, "description": "## 1.0.0\n"}
        ]}});
        let mut data = serde_json::Map::new();
        for (i, part) in query.split("repository(").skip(1).enumerate() {
            let named = part.split(')').next().unwrap_or_default();
            self.asked.borrow_mut().push(named.to_string());
            data.insert(format!("r{i}"), release.clone());
        }
        Ok(json!({ "data": data }))
    }
}

/// A reading of each GitHub repository, pinned at 0.1.0, under the tiers
/// declaration `config`.
fn github_reading(config: &str, repositories: &[&str]) -> Reading {
    Reading {
        state: RepositoryState {
            path: PathBuf::from("/work/fixture"),
            commit: Some("4f2e9c1".into()),
            changes: false,
        },
        deps: Deps {
            dependencies: repositories
                .iter()
                .map(|repository| {
                    let (owner, repo) = repository.split_once('/').unwrap();
                    Dependency {
                        identity: Identity::github(owner, repo),
                        declarations: vec![declared(
                            &format!("flake.lock#/nodes/{repo}"),
                            Pin::Known("0.1.0".into()),
                        )],
                    }
                })
                .collect(),
            unread: vec![],
        },
        config: Config::parse(config).unwrap(),
        descriptions: vec!["fixture".into()],
    }
}

/// The lookups of a scan of GitHub repositories alone: `github`, and no
/// other lookup reached.
fn github_alone<G: GraphQl>(github: G) -> Lookups<G, NoTimber, Offline, Offline, NoOsv> {
    Lookups {
        github,
        timber: NoTimber,
        run: Offline,
        http: Offline,
        python_index: None,
        osv: NoOsv,
    }
}

/// Options asked at `at`.
fn at(at: &str) -> Options {
    Options {
        asked_at: at.into(),
        ..options()
    }
}

fn tier<'a>(report: &'a Report, name: &str) -> &'a headwater_core::report::TierReport {
    report
        .tiers
        .iter()
        .find(|t| t.name == name)
        .unwrap_or_else(|| panic!("the tier {name} is not in the report"))
}

/// The tiers declaration naming sluice a favorite of cadence `1d`.
const FAVORITES: &str =
    "[tiers.favorites]\ncadence = \"1d\"\nidentities = [\"pkg:github/boomdrivedev/sluice\"]\n";

/// `favorites`, of cadence `1d`, was scanned an hour before and `default`
/// never: the run asks the release lookups of `default`'s dependencies
/// alone, and reports sluice from GitHub's answer of an hour before.
#[test]
fn fifteen_a_run_asks_only_the_due_tiers() {
    let store = Memory::default();
    let first = OneRelease::default();
    report(
        &github_reading(FAVORITES, &["boomdrivedev/sluice"]),
        github_alone(&first),
        &store,
        &at("2026-12-08T09:00:00Z"),
    );
    assert_eq!(first.asked.borrow().len(), 1);

    let second = OneRelease::default();
    let later = report(
        &github_reading(FAVORITES, &["boomdrivedev/sluice", "max-sixty/worktrunk"]),
        github_alone(&second),
        &store,
        &at("2026-12-08T10:00:00Z"),
    );
    assert_eq!(
        *second.asked.borrow(),
        vec!["owner: \"max-sixty\", name: \"worktrunk\""]
    );
    let favorites = tier(&later, "favorites");
    assert!(!favorites.asked && !favorites.due);
    assert!(tier(&later, "default").asked);
    let sluice = dependency(&later, "pkg:github/boomdrivedev/sluice");
    assert_eq!(sluice.status, Status::Read);
    assert_eq!(sluice.newer.as_ref().unwrap()[0].version, "1.0.0");
    assert_eq!(sluice.lookups[0].asked_at, "2026-12-08T09:00:00Z");
}

/// A run an hour after one that answered for every tier, every cadence a
/// day or longer, reaches no release lookup and reports the same newer
/// releases.
#[test]
fn fifteen_a_run_within_every_cadence_asks_no_release_lookup() {
    let store = Memory::default();
    let reading = github_reading(FAVORITES, &["boomdrivedev/sluice", "max-sixty/worktrunk"]);
    let first = OneRelease::default();
    let before = report(
        &reading,
        github_alone(&first),
        &store,
        &at("2026-12-08T09:00:00Z"),
    );
    assert_eq!(first.asked.borrow().len(), 2);
    let after = report(
        &reading,
        github_alone(NoGitHub),
        &store,
        &at("2026-12-08T10:00:00Z"),
    );
    let newer = |report: &Report| -> Vec<(String, Vec<String>)> {
        report
            .tiers
            .iter()
            .flat_map(|t| t.dependencies.iter())
            .map(|d| {
                (
                    d.identity.to_string(),
                    d.newer
                        .iter()
                        .flatten()
                        .map(|r| r.release.clone())
                        .collect(),
                )
            })
            .collect()
    };
    assert_eq!(newer(&after), newer(&before));
    assert!(after.tiers.iter().all(|t| !t.asked && !t.due));
}

/// npm on the asker's path, listing 4.17.21 and 19.0.0 beside each
/// package's pin, unreached with `HTTP 502` for the package `failing`
/// names, and keeping each package asked.
struct NpmHost {
    failing: Option<&'static str>,
    asked: std::sync::Mutex<Vec<String>>,
}

impl NpmHost {
    fn failing(failing: Option<&'static str>) -> NpmHost {
        NpmHost {
            failing,
            asked: std::sync::Mutex::new(vec![]),
        }
    }

    /// Each package asked, in name order, since npm is asked of them at
    /// once.
    fn asked(&self) -> Vec<String> {
        let mut asked = self.asked.lock().unwrap().clone();
        asked.sort();
        asked
    }
}

impl Run for NpmHost {
    fn run(&self, program: &str, args: &[&str], _: &Path, _: &[(&str, &str)]) -> Ran {
        assert_eq!(program, "npm");
        let ended = |success: bool, stdout: Value, stderr: &str| Ran::Ended {
            success,
            stdout: stdout.to_string().into_bytes(),
            stderr: stderr.as_bytes().to_vec(),
        };
        match args {
            ["--version"] => ended(true, json!("10.9.0"), ""),
            ["view", name, "time", "versions", "--json"] => {
                self.asked.lock().unwrap().push(name.to_string());
                if self.failing == Some(*name) {
                    return ended(false, json!({}), "HTTP 502");
                }
                ended(
                    true,
                    json!({"time": {"4.17.21": "2021-02-20T15:42:16.891Z", "19.0.0": "2024-12-05T18:10:24.505Z"},
                           "versions": ["4.17.20", "4.17.21", "18.3.1", "19.0.0"]}),
                    "",
                )
            }
            _ => panic!("npm was run with {args:?}"),
        }
    }
}

/// OSV naming GHSA-35jh-r3h4-6jhm of lodash and nothing of any other
/// package, and unreached for the advisory itself: lodash's advisories
/// are unread, and every other package's read.
struct OsvFailsForLodash;

impl OsvApi for OsvFailsForLodash {
    fn post(&self, _: &str, body: &Value) -> Result<Value, String> {
        let results: Vec<Value> = body["queries"]
            .as_array()
            .unwrap()
            .iter()
            .map(|q| {
                if q["package"]["purl"] == "pkg:npm/lodash" {
                    json!({"vulns": [{"id": "GHSA-35jh-r3h4-6jhm", "modified": "2026-10-17T02:55:38Z"}]})
                } else {
                    json!({})
                }
            })
            .collect();
        Ok(json!({ "results": results }))
    }
    fn get(&self, _: &str) -> Result<Value, String> {
        Err("HTTP 503".into())
    }
}

/// lodash at 4.17.20 and react at 18.3.1, both favorites of cadence `1d`.
fn npm_favorites() -> Reading {
    let npm = |name: &str, pin: &str| Dependency {
        identity: Identity::parse(&format!("pkg:npm/{name}")).unwrap(),
        declarations: vec![declared(
            &format!("package-lock.json#/packages/{name}"),
            Pin::Known(pin.into()),
        )],
    };
    Reading {
        deps: Deps {
            dependencies: vec![npm("lodash", "4.17.20"), npm("react", "18.3.1")],
            unread: vec![],
        },
        config: Config::parse("[tiers.favorites]\ncadence = \"1d\"\nprefixes = [\"pkg:npm/\"]\n")
            .unwrap(),
        ..github_reading("", &[])
    }
}

/// The lookups of a scan of `npm_favorites`: npm on the path, and `osv`.
fn npm_alone<O: OsvApi>(
    npm: &NpmHost,
    osv: O,
) -> Lookups<NoGitHub, NoTimber, &NpmHost, Offline, O> {
    Lookups {
        github: NoGitHub,
        timber: NoTimber,
        run: npm,
        http: Offline,
        python_index: None,
        osv,
    }
}

/// A run in which npm is unreached with `HTTP 502` for one favorite, and
/// another in which OSV is unreached for one, each leave `favorites`
/// incomplete and due: a run an hour later asks its release lookups again.
#[test]
fn sixteen_an_unreached_lookup_leaves_its_tier_due() {
    let reading = npm_favorites();

    let store = Memory::default();
    let npm = NpmHost::failing(Some("lodash"));
    let first = report(
        &reading,
        npm_alone(&npm, QuietOsv),
        &store,
        &at("2026-12-08T09:00:00Z"),
    );
    assert!(matches!(
        &dependency(&first, "pkg:npm/lodash").status,
        Status::Unread { reason } if reason.contains("HTTP 502")
    ));
    assert_eq!(dependency(&first, "pkg:npm/react").status, Status::Read);
    assert!(tier(&first, "favorites").due);
    let npm = NpmHost::failing(None);
    let later = report(
        &reading,
        npm_alone(&npm, QuietOsv),
        &store,
        &at("2026-12-08T10:00:00Z"),
    );
    assert_eq!(npm.asked(), vec!["lodash", "react"]);
    assert!(tier(&later, "favorites").asked);
    assert!(!tier(&later, "favorites").due);

    let store = Memory::default();
    let npm = NpmHost::failing(None);
    let first = report(
        &reading,
        npm_alone(&npm, OsvFailsForLodash),
        &store,
        &at("2026-12-08T09:00:00Z"),
    );
    assert!(matches!(
        &dependency(&first, "pkg:npm/lodash").advisories.status,
        AdvisoriesStatus::Unread { reason } if reason.contains("HTTP 503")
    ));
    assert!(tier(&first, "favorites").due);
    let npm = NpmHost::failing(None);
    let later = report(
        &reading,
        npm_alone(&npm, QuietOsv),
        &store,
        &at("2026-12-08T10:00:00Z"),
    );
    assert_eq!(npm.asked(), vec!["lodash", "react"]);
    assert!(tier(&later, "favorites").asked);
}

/// `twin` and `other-twin` both name worktrunk outright: a run an hour
/// after one that asked them asks worktrunk's release lookups again.
#[test]
fn fifty_seven_two_tiers_alike_are_asked_every_run() {
    let twins = "[tiers.twin]\ncadence = \"7d\"\nidentities = [\"pkg:github/max-sixty/worktrunk\"]\n\n[tiers.other-twin]\ncadence = \"7d\"\nidentities = [\"pkg:github/max-sixty/worktrunk\"]\n";
    let reading = github_reading(twins, &["max-sixty/worktrunk"]);
    let store = Memory::default();
    let worktrunk = vec!["owner: \"max-sixty\", name: \"worktrunk\"".to_string()];
    for at_time in ["2026-12-08T09:00:00Z", "2026-12-08T10:00:00Z"] {
        let github = OneRelease::default();
        let run = report(&reading, github_alone(&github), &store, &at(at_time));
        assert_eq!(*github.asked.borrow(), worktrunk, "at {at_time}");
        assert!(matches!(
            &run.unplaced[0].status,
            Status::Unread { reason } if reason.contains("named alike")
        ));
    }
}

/// A run of a directory in no git repository asks every tier, writes
/// nothing, and reports its held state unread because the checkout has no
/// git directory.
#[test]
fn b6_a_run_in_no_git_repository_writes_nothing() {
    let dir = tempfile::tempdir().unwrap();
    let github = OneRelease::default();
    let run = report(
        &github_reading(FAVORITES, &["boomdrivedev/sluice", "max-sixty/worktrunk"]),
        github_alone(&github),
        &GitDirectory::of(dir.path()),
        &at("2026-12-08T09:00:00Z"),
    );
    assert_eq!(github.asked.borrow().len(), 2);
    assert!(run.tiers.iter().all(|t| t.asked));
    assert_eq!(
        serde_json::to_value(&run.held).unwrap(),
        json!({"place": null, "read": false, "written": false, "reason": "the checkout has no git directory"})
    );
    assert_eq!(std::fs::read_dir(dir.path()).unwrap().count(), 0);
}

/// A checkout made a git repository, with nothing tracked.
fn git_checkout() -> tempfile::TempDir {
    let dir = tempfile::tempdir().unwrap();
    let status = Command::new("git")
        .arg("-C")
        .arg(dir.path())
        .args(["init", "-q"])
        .status()
        .unwrap();
    assert!(status.success());
    dir
}

/// A held state that is not the held state's form is left byte for byte
/// as it was: the run asks every tier, and its report says the held state
/// is unread, naming why.
#[test]
fn b6_a_run_never_writes_over_a_held_state_it_cannot_read() {
    let dir = git_checkout();
    let folder = dir.path().join(".git/headwater");
    std::fs::create_dir_all(&folder).unwrap();
    let text = "{\"not\": \"the held state\"}";
    std::fs::write(folder.join("held.json"), text).unwrap();
    let github = OneRelease::default();
    let run = report(
        &github_reading(FAVORITES, &["boomdrivedev/sluice", "max-sixty/worktrunk"]),
        github_alone(&github),
        &GitDirectory::of(dir.path()),
        &at("2026-12-08T09:00:00Z"),
    );
    assert_eq!(github.asked.borrow().len(), 2);
    assert!(run.tiers.iter().all(|t| t.asked));
    assert!(!run.held.read && !run.held.written);
    let reason = run.held.reason.as_deref().unwrap();
    assert!(reason.contains("not the held state's form"), "{reason}");
    assert_eq!(
        std::fs::read_to_string(folder.join("held.json")).unwrap(),
        text
    );
}

/// A held state whose directory cannot be written never keeps the report
/// from being given: the report is whole, and says the held state was not
/// written, naming why.
#[test]
fn b6_a_run_gives_its_report_when_the_held_state_cannot_be_written() {
    use std::os::unix::fs::PermissionsExt;
    let dir = git_checkout();
    let folder = dir.path().join(".git/headwater");
    std::fs::create_dir_all(&folder).unwrap();
    std::fs::set_permissions(&folder, std::fs::Permissions::from_mode(0o555)).unwrap();
    let github = OneRelease::default();
    let run = report(
        &github_reading(FAVORITES, &["boomdrivedev/sluice", "max-sixty/worktrunk"]),
        github_alone(&github),
        &GitDirectory::of(dir.path()),
        &at("2026-12-08T09:00:00Z"),
    );
    std::fs::set_permissions(&folder, std::fs::Permissions::from_mode(0o755)).unwrap();
    for identity in [
        "pkg:github/boomdrivedev/sluice",
        "pkg:github/max-sixty/worktrunk",
    ] {
        let found = dependency(&run, identity);
        assert_eq!(found.status, Status::Read);
        assert_eq!(found.newer.as_ref().unwrap()[0].version, "1.0.0");
    }
    assert!(run.held.read && !run.held.written);
    let reason = run.held.reason.as_deref().unwrap();
    assert!(reason.contains("Permission denied"), "{reason}");
    assert_eq!(std::fs::read_dir(&folder).unwrap().count(), 0);
}

/// `git` run in `dir`, with no hook, signature or settings of the host's.
fn git_in(dir: &Path, args: &[&str]) -> String {
    let out = Command::new("git")
        .arg("-C")
        .arg(dir)
        .args([
            "-c",
            "user.name=headwater",
            "-c",
            "user.email=headwater@example.invalid",
            "-c",
            "commit.gpgsign=false",
            "-c",
            "core.hooksPath=/dev/null",
        ])
        .args(args)
        .output()
        .unwrap();
    assert!(out.status.success(), "git {args:?}");
    String::from_utf8(out.stdout).unwrap()
}

/// A host whose package managers are never run.
struct NoRun;

impl Run for NoRun {
    fn run(&self, program: &str, args: &[&str], _: &Path, _: &[(&str, &str)]) -> Ran {
        panic!("{program} was run with {args:?}")
    }
}

/// A run in one worktree with uncommitted changes asks npm about lodash,
/// and a run within the cadence in a second worktree of the clone, at
/// another commit, asks no release lookup and reports npm's answer with
/// its time; neither changes a file of either worktree's content.
#[test]
fn sixty_three_worktrees_at_two_commits_share_one_held_state() {
    let dir = tempfile::tempdir().unwrap();
    let first = dir.path().join("first");
    let second = dir.path().join("second");
    tracked(
        &first,
        &[
            (
                "package.json",
                r#"{"dependencies": {"lodash": "^4.17.20"}}"#,
            ),
            (
                "package-lock.json",
                r#"{"lockfileVersion": 3, "packages": {"node_modules/lodash": {"version": "4.17.20"}}}"#,
            ),
        ],
    );
    git_in(&first, &["commit", "-q", "-m", "one"]);
    std::fs::write(first.join("notes.txt"), "two\n").unwrap();
    git_in(&first, &["add", "notes.txt"]);
    git_in(&first, &["commit", "-q", "-m", "two"]);
    git_in(
        &first,
        &["worktree", "add", "-q", second.to_str().unwrap(), "HEAD~1"],
    );
    std::fs::write(
        first.join("package.json"),
        r#"{"name": "app", "dependencies": {"lodash": "^4.17.20"}}"#,
    )
    .unwrap();
    let status = |worktree: &Path| {
        git_in(
            worktree,
            &[
                "status",
                "--porcelain",
                "--ignored",
                "--untracked-files=all",
            ],
        )
    };
    let before = [status(&first), status(&second)];

    let npm = NpmHost::failing(None);
    let one = scan(
        &first,
        Lookups {
            github: NoGitHub,
            timber: NoTimber,
            run: &npm,
            http: Offline,
            python_index: None,
            osv: QuietOsv,
        },
        &GitDirectory::of(&first),
        &at("2026-12-08T09:00:00Z"),
    );
    assert!(one.repository.changes);
    assert_eq!(npm.asked(), vec!["lodash"]);

    let other = scan(
        &second,
        Lookups {
            github: NoGitHub,
            timber: NoTimber,
            run: NoRun,
            http: Offline,
            python_index: None,
            osv: QuietOsv,
        },
        &GitDirectory::of(&second),
        &at("2026-12-08T10:00:00Z"),
    );
    assert_ne!(other.repository.commit, one.repository.commit);
    let lodash = dependency(&other, "pkg:npm/lodash");
    assert_eq!(lodash.status, Status::Read);
    assert!(lodash
        .newer
        .as_ref()
        .unwrap()
        .iter()
        .any(|r| r.version == "4.17.21"));
    assert_eq!(
        (
            lodash.lookups[0].lookup.as_str(),
            lodash.lookups[0].asked_at.as_str()
        ),
        ("npm", "2026-12-08T09:00:00Z")
    );
    assert!(other.tiers.iter().all(|t| !t.asked));
    assert_eq!([status(&first), status(&second)], before);
}

/// `form` with every time a report gives taken out.
fn but_for_times(form: &mut Value) {
    match form {
        Value::Object(fields) => {
            for (key, value) in fields.iter_mut() {
                if ["asked_at", "newest_scan", "last_complete_scan", "due_at"]
                    .contains(&key.as_str())
                {
                    *value = Value::Null;
                } else {
                    but_for_times(value);
                }
            }
        }
        Value::Array(items) => items.iter_mut().for_each(but_for_times),
        _ => {}
    }
}

/// A run asks every tier; its held state is then discarded; the next run,
/// whose lookups answer as they did, asks every tier again and reports
/// what the first did but for its times.
#[test]
fn twenty_nine_a_discarded_held_state_rebuilds_the_report() {
    let dir = git_checkout();
    let store = GitDirectory::of(dir.path());
    let reading = github_reading(FAVORITES, &["boomdrivedev/sluice", "max-sixty/worktrunk"]);
    let first = OneRelease::default();
    let one = report(
        &reading,
        github_alone(&first),
        &store,
        &at("2026-12-08T09:00:00Z"),
    );
    assert!(one.held.written);

    std::fs::remove_dir_all(dir.path().join(".git/headwater")).unwrap();
    let second = OneRelease::default();
    let other = report(
        &reading,
        github_alone(&second),
        &store,
        &at("2026-12-08T10:00:00Z"),
    );
    assert_eq!(*second.asked.borrow(), *first.asked.borrow());
    assert!(other.tiers.iter().all(|t| t.asked));
    let [mut one, mut other] = [one, other].map(|r| serde_json::to_value(r).unwrap());
    but_for_times(&mut one);
    but_for_times(&mut other);
    assert_eq!(other, one);
}

/// The text gives each tier's scans: `favorites` not asked, with its
/// newest scan and when it falls due; `default` asked and due; under
/// lodash, npm unreached with `HTTP 502` beside the answer held, whose
/// releases are given; and at its head, that the held state was not
/// written, and why.
#[test]
fn thirty_five_the_text_gives_each_tiers_scans() {
    let mut reading = github_reading(FAVORITES, &["boomdrivedev/sluice"]);
    reading.deps.dependencies.push(Dependency {
        identity: Identity::parse("pkg:npm/lodash").unwrap(),
        declarations: vec![declared(
            "package-lock.json#/packages/lodash",
            Pin::Known("4.17.20".into()),
        )],
    });
    let listed = |version: &str| Listed {
        tag: format!("v{version}"),
        version: version.into(),
        date: Some("2026-11-14T00:00:00Z".into()),
        link: format!("https://example.invalid/v{version}"),
        prerelease: Some(false),
        withdrawn: false,
        notes: None,
        upstream_facts: Default::default(),
    };
    let answers: BTreeMap<Identity, Vec<Answered>> = [
        (
            Identity::github("boomdrivedev", "sluice"),
            vec![Answered {
                lookup: "github-releases".into(),
                notes_lookup: None,
                listing: Listing::Listed(vec![listed("1.0.0")]),
                asked_at: "2026-12-08T09:00:00Z".into(),
                held: None,
            }],
        ),
        (
            Identity::parse("pkg:npm/lodash").unwrap(),
            vec![Answered {
                lookup: "npm".into(),
                notes_lookup: None,
                listing: Listing::Unreached("HTTP 502".into()),
                asked_at: "2026-12-08T10:00:00Z".into(),
                held: Some(HeldAnswer {
                    asked_at: "2026-12-07T09:00:00Z".into(),
                    notes_lookup: None,
                    releases: vec![listed("4.17.21")],
                }),
            }],
        ),
    ]
    .into();
    let scans = |newest: &str, due_at: Option<&str>| TierScans {
        newest: Some(newest.into()),
        last_complete: due_at.map(|_| newest.into()),
        due: due_at.is_none(),
        due_at: due_at.map(str::to_string),
    };
    let run = RunAccount {
        tiers: [
            (
                "favorites".to_string(),
                scans("2026-12-08T09:00:00Z", Some("2026-12-09T09:00:00Z")),
            ),
            ("default".to_string(), scans("2026-12-08T10:00:00Z", None)),
        ]
        .into(),
        asked: ["default".to_string()].into(),
        held: HeldReport {
            place: Some("/work/fixture/.git/headwater".into()),
            read: true,
            written: false,
            reason: Some("Permission denied (os error 13)".into()),
        },
    };
    let text = render::text(&derive(
        &reading,
        &answers,
        &BTreeMap::new(),
        &run,
        &at("2026-12-08T10:00:00Z"),
    ));
    for said in [
        "held state not written: Permission denied (os error 13)",
        "tier favorites (cadence 1d): not asked, newest scan 2026-12-08T09:00:00Z, due at 2026-12-09T09:00:00Z",
        "tier default (cadence 7d): asked, newest scan 2026-12-08T10:00:00Z, due",
    ] {
        assert!(text.lines().any(|l| l == said), "{said} is not a line of:\n{text}");
    }
    let lodash = under(&text, "pkg:npm/lodash");
    assert!(
        lodash.contains(
            "npm unreached: HTTP 502; its releases are npm's answer of 2026-12-07T09:00:00Z"
        ),
        "{lodash}"
    );
    assert!(lodash.contains("4.17.21"), "{lodash}");
}

/// Two capture runs an hour apart, through one held state: the second
/// asks no release lookup, and offers the same keys as the first.
#[test]
fn s6_a_capture_an_hour_later_asks_nothing_and_offers_the_same_keys() {
    let store = Memory::default();
    let reading = github_reading(FAVORITES, &["boomdrivedev/sluice", "max-sixty/worktrunk"]);
    let keys = |report: &Report| -> Vec<String> {
        headwater_boomdrive::run(report)
            .captures
            .iter()
            .map(|c| c.offer.key.as_str().to_string())
            .collect()
    };
    let github = OneRelease::default();
    let first = report(
        &reading,
        github_alone(&github),
        &store,
        &at("2026-12-08T09:00:00Z"),
    );
    assert_eq!(github.asked.borrow().len(), 2);
    let later = report(
        &reading,
        github_alone(NoGitHub),
        &store,
        &at("2026-12-08T10:00:00Z"),
    );
    assert_eq!(keys(&first).len(), 2);
    assert_eq!(keys(&later), keys(&first));
}
