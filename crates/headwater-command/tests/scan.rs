//! A scan from the command line's own code, over a checkout on disk or a
//! reading built here, and recorded lookups: the binding gives each
//! identity its lookup, every known pin is asked of OSV, and the binary's
//! capture of a repository no lookup is asked about.

use std::cell::RefCell;
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::Mutex;

use headwater_command::render;
use headwater_command::scan::{report, scan, Lookups, TimberDrive};
use headwater_core::config::Config;
use headwater_core::declaration::{Declaration, Dependency, Deps, Pin};
use headwater_core::drive::RepositoryReport;
use headwater_core::held::{Acknowledgement, Held, Recorded as Event, UnreadVersions, Word};
use headwater_core::held::{HeldAnswer, TierScans};
use headwater_core::notes::{MemoryNotes, Notes, NONE_KEPT};
use headwater_core::reading::repository as repository_of;
use headwater_core::report::{AdvisoriesStatus, Answered, DependencyReport, HeldReport, Status};
use headwater_core::seams::{Listed, Listing, NotesAnswer};
use headwater_core::store::{Memory, Place, Store, Version, WriteError};
use headwater_core::{
    derive, Identity, Options, Reading, Report, RepositoryState, RunAccount, TagScheme,
};
use headwater_lookups::github::GraphQl;
use headwater_lookups::osv::OsvApi;
use headwater_lookups::seams::{key, Answer, Http, Ran, Recorded, Run};
use headwater_lookups::timber::VersionsSource;
use headwater_store::{open, DriveStore, NotesFolder};
use serde_json::{json, Value};

mod support;

/// The repository of the drive each run of a checkout names.
const REPOSITORY: &str = "boomdrivedev/headwater";

/// The tree that the example `headwater` names.
const TREE: &str = "4b825dc642cb6eb9a060e54bf8d69288fbee4904";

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

/// timber's answer about sluice: the stable channel at 0.22.0, though
/// 0.22.1 is published.
struct TimberHost;

impl VersionsSource for TimberHost {
    fn versions(&self, drive: &str, owner: &str, name: &str) -> Result<Value, String> {
        assert_eq!((drive, owner, name), ("d1", "boomdrivedev", "sluice"));
        Ok(support::stable_of(
            "sluice",
            &["0.22.0"],
            &[("0.22.0", "## v0.22.0\n"), ("0.22.1", "## v0.22.1\n")],
        ))
    }
}

/// The drive that timber is asked about.
fn on_d1() -> TimberDrive {
    Box::new(|_| Ok("d1".to_string()))
}

/// The drive of a run that asks timber nothing, which is never taken.
fn no_drive() -> TimberDrive {
    Box::new(|repository| panic!("timber's drive was taken for {repository:?}"))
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
    fn status(&self, url: &str) -> Result<u16, String> {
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

impl VersionsSource for NoTimber {
    fn versions(&self, _: &str, owner: &str, name: &str) -> Result<Value, String> {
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
        revision: None,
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
        headwater: "9c1786a960ddfa50f30e8739c1130313336b0c18".into(),
        disregard_acknowledgements: false,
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
        Ok(REPOSITORY),
        Lookups {
            github: GitHub,
            timber: TimberHost,
            drive: on_d1(),
            run: &answers(),
            http: &answers(),
            python_index: None,
            osv: NoOsv,
        },
        &Memory::default(),
        &MemoryNotes::default(),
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
    impl VersionsSource for Nobody {
        fn versions(&self, _: &str, _: &str, _: &str) -> Result<Value, String> {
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
        Ok(REPOSITORY),
        Lookups {
            github: Both,
            timber: Nobody,
            drive: no_drive(),
            run: &answers(),
            http: &answers(),
            python_index: None,
            osv: NoOsv,
        },
        &Memory::default(),
        &MemoryNotes::default(),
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
        Ok(REPOSITORY),
        Lookups {
            github: NoReleases,
            timber: NoTimber,
            drive: no_drive(),
            run: Offline,
            http: Offline,
            python_index: None,
            osv: &recorded,
        },
        &Memory::default(),
        &MemoryNotes::default(),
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
        Ok(REPOSITORY),
        Lookups {
            github: NoReleases,
            timber: NoTimber,
            drive: no_drive(),
            run: Offline,
            http: Offline,
            python_index: None,
            osv: NoOsv,
        },
        &Memory::default(),
        &MemoryNotes::default(),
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
        Ok(REPOSITORY),
        Lookups {
            github: NoReleases,
            timber: NoTimber,
            drive: no_drive(),
            run: Offline,
            http: Offline,
            python_index: None,
            osv: &recorded,
        },
        &Memory::default(),
        &MemoryNotes::default(),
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
        Ok(REPOSITORY),
        Lookups {
            github: NoReleases,
            timber: NoTimber,
            drive: no_drive(),
            run: Offline,
            http: Offline,
            python_index: None,
            osv: Unavailable,
        },
        &Memory::default(),
        &MemoryNotes::default(),
        &options(),
    );
    let lodash = under(&render::text(&unread), "pkg:npm/lodash");
    assert!(
        lodash.contains("advisories unread: osv: HTTP 503"),
        "{lodash}"
    );
    assert!(!lodash.contains("advisory GHSA"), "{lodash}");
}

/// `headwater --version` prints one line of the tree and the build that the
/// library is handed; `-V` prints the same bytes.
#[test]
fn either_flag_prints_the_tree_and_the_build() {
    for flag in ["--version", "-V"] {
        let out = Command::new(support::program()).arg(flag).output().unwrap();
        assert!(out.status.success(), "{flag}");
        assert_eq!(
            String::from_utf8(out.stdout).unwrap(),
            format!("headwater tree {TREE}, built by rustc 0.0.0 for a-test\n")
        );
    }
}

/// `headwater scan --json` gives a report whose `headwater` is the tree
/// that the program's `--version` line names.
#[test]
fn thirty_two_a_report_names_the_tree_that_derived_it() {
    let (dir, home) = (tempfile::tempdir().unwrap(), tempfile::tempdir().unwrap());
    image_checkout(dir.path());
    let out = headwater_in(home.path())
        .args(["scan", "--json", "--repo"])
        .arg(dir.path())
        .output()
        .unwrap();
    assert!(
        out.status.success(),
        "{}",
        String::from_utf8_lossy(&out.stderr)
    );
    let form: Value = serde_json::from_slice(&out.stdout).unwrap();
    assert_eq!(form["headwater"], json!(TREE));
}

/// The binary's capture of a repository whose one flake input no lookup
/// reads and whose one other dependency, a container image, no lookup
/// knows ends in a completion naming the input, and passes the pack,
/// reaching no network; and it writes the run's findings to the drive's
/// store in its own state folder, for the repository of the checkout it
/// read.
#[test]
fn c1_the_binarys_capture_passes_the_pack() {
    let (dir, home) = (tempfile::tempdir().unwrap(), tempfile::tempdir().unwrap());
    let raw = tempfile::tempdir().unwrap();
    std::fs::write(dir.path().join("Dockerfile"), "FROM node:22.11.0\n").unwrap();
    checkout(
        dir.path(),
        r#"{"nodes": {"rex": {"original": {"type": "tarball", "url": "https://example.invalid/rex.tar.gz"}},
           "root": {"inputs": {"rex": "rex"}}}, "root": "root", "version": 7}"#,
        None,
    );
    git_in(
        dir.path(),
        &[
            "remote",
            "add",
            "origin",
            "https://github.com/boomdrivedev/headwater",
        ],
    );
    let config = home.path().join("capture.json");
    std::fs::write(&config, json!({"repository": dir.path()}).to_string()).unwrap();
    let out = headwater_in(home.path())
        .args(["capture", "--raw-dir"])
        .arg(raw.path())
        .env("CAPTURE_CONFIG", &config)
        .output()
        .unwrap();
    assert!(
        out.status.success(),
        "{}",
        String::from_utf8_lossy(&out.stderr)
    );
    let text = String::from_utf8(out.stdout).unwrap();
    let lines: Vec<&str> = text.lines().collect();
    assert!(
        weir_pack::check_lines(&lines, weir_pack::RawPlace::Folder(raw.path()), true).is_empty()
    );
    assert_eq!(lines.len(), 1);
    assert!(lines[0].contains("type tarball"));
    // The run wrote its findings of the checkout CAPTURE_CONFIG names to
    // the store of the drive local in its own state folder.
    let store = DriveStore::new(
        Some(home.path().join("state/headwater")),
        open::local(),
        built(),
        None,
    );
    let (held, version) = store.read(REPOSITORY).unwrap();
    assert_eq!(version, Version(1));
    assert!(
        held.identities.contains_key("pkg:docker/library/node"),
        "{held:?}"
    );
}

/// The configuration's schema admits an object naming `repository`, or
/// `repositories` as a list of one or more checkouts, with or without
/// `drive`, and refuses one naming both, an empty `repositories`, any
/// other member, and a drive that is not text.
#[test]
fn c1_the_configurations_schema_admits_repository_and_drive() {
    let file = concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../plugins/boomdrive/config.schema.json"
    );
    let schema: Value = serde_json::from_str(&std::fs::read_to_string(file).unwrap()).unwrap();
    let check = |config: Value| weir_capture::declaration::check_config(&schema, &config);
    for admitted in [
        json!({}),
        json!({"repository": "/work/app"}),
        json!({"drive": "d1"}),
        json!({"repository": "/work/app", "drive": "d1"}),
        json!({"repositories": ["/work/web-app"]}),
        json!({"repositories": ["/work/web-app", "/work/infra"], "drive": "d1"}),
    ] {
        assert!(check(admitted.clone()).is_ok(), "{admitted}");
    }
    for refused in [
        json!({"store": "headwater_d1"}),
        json!({"drive": 1}),
        json!({"repository": "/work/app", "repositories": ["/work/infra"]}),
        json!({"repositories": []}),
        json!({"repositories": [1]}),
    ] {
        assert!(check(refused.clone()).is_err(), "{refused}");
    }
}

/// A run whose configuration names the drive `d1`, and no `--drive`,
/// reads and writes the held state in `headwater_d1`; `--drive` names
/// the drive over it.
#[test]
fn c1_the_configuration_names_the_drive() {
    let (dir, home) = (tempfile::tempdir().unwrap(), tempfile::tempdir().unwrap());
    image_checkout(dir.path());
    let config = home.path().join("capture.json");
    std::fs::write(
        &config,
        json!({"repository": dir.path(), "drive": "d1"}).to_string(),
    )
    .unwrap();
    let capture = |extra: &[&str]| {
        let raw = tempfile::tempdir().unwrap();
        let out = headwater_in(home.path())
            .args(["capture", "--raw-dir"])
            .arg(raw.path())
            .args(extra)
            .env("CAPTURE_CONFIG", &config)
            .output()
            .unwrap();
        assert!(
            out.status.success(),
            "{}",
            String::from_utf8_lossy(&out.stderr)
        );
    };
    let state = home.path().join("state/headwater");
    let in_drive = |drive: &str| {
        DriveStore::new(
            Some(state.clone()),
            open::drive(Some(drive), None).unwrap(),
            built(),
            None,
        )
        .read(REPOSITORY)
        .unwrap()
        .1
    };
    capture(&[]);
    assert_eq!(in_drive("d1"), Version(1));
    assert!(!state.join("stores/headwater_local").exists());
    capture(&["--drive", "d2"]);
    assert_eq!(in_drive("d2"), Version(1));
    assert_eq!(in_drive("d1"), Version(1));
}

/// The binary, run with every folder of the asker's home under `home`:
/// headwater's state, its data and flume's accounts, which hold no
/// `host.toml`, and no drive named by the environment.
fn headwater_in(home: &Path) -> Command {
    let mut command = Command::new(support::program());
    command
        .env("HOME", home)
        .env("XDG_STATE_HOME", home.join("state"))
        .env("XDG_DATA_HOME", home.join("data"))
        .env("XDG_CONFIG_HOME", home.join("config"))
        .env_remove("HEADWATER_DRIVE")
        .env_remove("CAPTURE_TRIGGER");
    command
}

/// A checkout whose one dependency, a container image, no lookup knows,
/// so a scan reaches no network, its clone's `origin` naming
/// boomdrivedev/headwater.
fn image_checkout(dir: &Path) {
    tracked(dir, &[("Dockerfile", "FROM node:22.11.0\n")]);
    git_in(
        dir,
        &[
            "remote",
            "add",
            "origin",
            "https://github.com/boomdrivedev/headwater",
        ],
    );
}

/// `headwater scan --drive 'a b'` is refused naming the drive, before any
/// store is opened or anything printed.
#[test]
fn c6_a_drive_of_no_drives_form_refuses_the_scan() {
    let (dir, home) = (tempfile::tempdir().unwrap(), tempfile::tempdir().unwrap());
    image_checkout(dir.path());
    let out = headwater_in(home.path())
        .args(["scan", "--drive", "a b", "--repo"])
        .arg(dir.path())
        .output()
        .unwrap();
    assert!(!out.status.success());
    assert!(out.stdout.is_empty());
    let said = String::from_utf8(out.stderr).unwrap();
    assert!(said.contains("`a b`"), "{said}");
    assert_eq!(std::fs::read_dir(home.path()).unwrap().count(), 0);
}

/// A scan that names no drive asks timber about the drive that keeps the
/// checkout's repository, and keeps its held state in the store of the
/// drive `local`; one that names a drive asks about it.
#[test]
fn judged_version_scan_asks_the_repositorys_drive_and_keeps_its_store() {
    let (dir, home) = (tempfile::tempdir().unwrap(), tempfile::tempdir().unwrap());
    let sluice_alone = r#"{"nodes": {
      "sluice": {"original": {"type": "github", "owner": "boomdrivedev", "repo": "sluice", "ref": "v0.21.2"}},
      "root": {"inputs": {"sluice": "sluice"}}}, "root": "root", "version": 7}"#;
    checkout(dir.path(), sluice_alone, Some(CONFIG));
    let origin = "https://github.com/acme/web";
    git_in(dir.path(), &["remote", "add", "origin", origin]);
    support::d1_keeps(&home.path().join("config"), "acme/web");
    let answer = support::stable_of("sluice", &["0.22.0"], &[("0.22.0", "## v0.22.0\n")]);
    let questions = support::serve(&home.path().join("state"), answer);
    for (named, drive, store) in [
        (&[][..], "d1", "headwater_local"),
        (&["--drive", "d2"], "d2", "headwater_d2"),
    ] {
        let out = headwater_in(home.path())
            .args(["scan", "--json", "--repo"])
            .arg(dir.path())
            .args(named)
            .output()
            .unwrap();
        let said = String::from_utf8_lossy(&out.stderr);
        assert!(out.status.success(), "{said}");
        let form: Value = serde_json::from_slice(&out.stdout).unwrap();
        assert_eq!(form["held"]["store"], store, "{form}");
        assert_eq!(form["held"]["written"], true, "{form}");
        let sluice = &form["tiers"][0]["dependencies"][0];
        assert_eq!(sluice["newer"][0]["version"], "0.22.0", "{form}");
        let question = questions.try_recv().unwrap();
        assert_eq!(question["drive"], drive);
        assert!(questions.try_recv().is_err(), "timber was asked again");
    }
}

/// `headwater scan --drive d1` on a host with no `host.toml` reads and
/// writes the held state in `headwater_d1`, in a folder of headwater's
/// state, and opens no connection.
#[test]
fn c6_a_scan_of_a_named_drive_keeps_its_store() {
    let (dir, home) = (tempfile::tempdir().unwrap(), tempfile::tempdir().unwrap());
    image_checkout(dir.path());
    let out = headwater_in(home.path())
        .args(["scan", "--drive", "d1", "--json", "--repo"])
        .arg(dir.path())
        .output()
        .unwrap();
    assert!(
        out.status.success(),
        "{}",
        String::from_utf8_lossy(&out.stderr)
    );
    let form: Value = serde_json::from_slice(&out.stdout).unwrap();
    assert_eq!(
        form["held"],
        json!({"place": "headwater_d1", "drive": "d1", "store": "headwater_d1",
               "repository": "boomdrivedev/headwater", "read": true, "written": true})
    );
    let store = DriveStore::new(
        Some(home.path().join("state/headwater")),
        open::drive(Some("d1"), None).unwrap(),
        built(),
        None,
    );
    assert!(home
        .path()
        .join("state/headwater/stores/headwater_d1")
        .is_dir());
    assert_eq!(store.read(REPOSITORY).unwrap().1, Version(1));
}

/// `headwater ack pkg:npm/lodash@4.17.21 --skip --by Ada --json` prints
/// one JSON document naming the repository, the release, `skipped`, Ada
/// and the time, exits with success, and keeps it in the drive's store.
#[test]
fn thirty_five_the_ack_prints_what_it_kept() {
    let (dir, home) = (tempfile::tempdir().unwrap(), tempfile::tempdir().unwrap());
    lodash_clone(
        dir.path(),
        "4.17.20",
        "https://github.com/boomdrivedev/headwater",
    );
    let out = headwater_in(home.path())
        .args([
            "ack",
            "pkg:npm/lodash@4.17.21",
            "--skip",
            "--by",
            "Ada",
            "--json",
            "--repo",
        ])
        .arg(dir.path())
        .output()
        .unwrap();
    assert!(
        out.status.success(),
        "{}",
        String::from_utf8_lossy(&out.stderr)
    );
    let mut kept: Value = serde_json::from_slice(&out.stdout).unwrap();
    let at = kept["at"].as_str().unwrap().to_string();
    assert!(headwater_core::held::time_of(&at).is_some(), "{at}");
    kept["at"] = Value::Null;
    assert_eq!(
        kept,
        json!({"repository": REPOSITORY, "identity": "pkg:npm/lodash", "version": "4.17.21",
               "word": "skipped", "by": "Ada", "at": null})
    );
    let store = DriveStore::new(
        Some(home.path().join("state/headwater")),
        open::local(),
        built(),
        None,
    );
    let (held, version) = store.read(REPOSITORY).unwrap();
    assert_eq!(version, Version(1));
    assert_eq!(held.acknowledgements[0].word, Word::Skipped);
}

/// Another process holds `headwater_local` for longer than the wait:
/// `headwater ack` exits with a failure, saying another process holds
/// `headwater_local`, and no acknowledgement is kept.
#[test]
fn twenty_an_ack_not_written_fails_saying_why() {
    let (dir, home) = (tempfile::tempdir().unwrap(), tempfile::tempdir().unwrap());
    lodash_clone(
        dir.path(),
        "4.17.20",
        "https://github.com/boomdrivedev/headwater",
    );
    let state = home.path().join("state/headwater");
    let runtime = tokio::runtime::Builder::new_current_thread()
        .enable_all()
        .build()
        .unwrap();
    let (tasks, stop) = (
        tokio_util::task::TaskTracker::new(),
        tokio_util::sync::CancellationToken::new(),
    );
    let holder = runtime
        .block_on(open::open(
            &state,
            &open::local(),
            built(),
            None,
            &tasks,
            stop.child_token(),
        ))
        .unwrap();
    let out = headwater_in(home.path())
        .args([
            "ack",
            "pkg:npm/lodash@4.17.21",
            "--dismiss",
            "--by",
            "Ada",
            "--repo",
        ])
        .arg(dir.path())
        .output()
        .unwrap();
    runtime.block_on(holder.shut()).unwrap();
    drop(holder);
    assert!(!out.status.success());
    assert!(out.stdout.is_empty());
    let said = String::from_utf8(out.stderr).unwrap();
    assert!(
        said.contains("another process holds headwater_local"),
        "{said}"
    );
    let store = DriveStore::new(Some(state), open::local(), built(), None);
    assert_eq!(
        store.read(REPOSITORY).unwrap(),
        (Held::default(), Version(0))
    );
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
        Ok(REPOSITORY),
        Lookups {
            github: NoGitHub,
            timber: NoTimber,
            drive: no_drive(),
            run: &recorded,
            http: &recorded,
            python_index: None,
            osv: QuietOsv,
        },
        &Memory::default(),
        &MemoryNotes::default(),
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
        Ok(REPOSITORY),
        Lookups {
            github: NoGitHub,
            timber: NoTimber,
            drive: no_drive(),
            run: &recorded,
            http: &recorded,
            python_index: None,
            osv: QuietOsv,
        },
        &Memory::default(),
        &MemoryNotes::default(),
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
        Ok(REPOSITORY),
        Lookups {
            github: NoGitHub,
            timber: NoTimber,
            drive: no_drive(),
            run: &recorded,
            http: &recorded,
            python_index: None,
            osv: QuietOsv,
        },
        &Memory::default(),
        &MemoryNotes::default(),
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
        Ok(REPOSITORY),
        Lookups {
            github: Node,
            timber: NoTimber,
            drive: no_drive(),
            run: &recorded,
            http: &recorded,
            python_index: None,
            osv: NoOsv,
        },
        &Memory::default(),
        &MemoryNotes::default(),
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
        Ok(REPOSITORY),
        Lookups {
            github: Sluice,
            timber: NoTimber,
            drive: no_drive(),
            run: &recorded,
            http: &recorded,
            python_index: None,
            osv: NoOsv,
        },
        &Memory::default(),
        &MemoryNotes::default(),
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
        Ok(REPOSITORY),
        Lookups {
            github: Upstreams,
            timber: NoTimber,
            drive: no_drive(),
            run: &recorded,
            http: &recorded,
            python_index: None,
            osv: QuietOsv,
        },
        &Memory::default(),
        &MemoryNotes::default(),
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
        Ok(REPOSITORY),
        Lookups {
            github: NoGitHub,
            timber: NoTimber,
            drive: no_drive(),
            run: &recorded,
            http: &recorded,
            python_index: None,
            osv: NoOsv,
        },
        &Memory::default(),
        &MemoryNotes::default(),
        &options(),
    );
    assert_eq!(
        dependency(&report, "pkg:docker/library/node").status,
        Status::KnownToNoLookup
    );
    assert!(recorded.ran().is_empty() && recorded.asked().is_empty());
}

/// A `[[git]]` entry naming schemas outright beside a `[[timber]]` prefix
/// of the whole family.
const SCHEMAS_ON_A_BRANCH: &str = r#"
[[timber]]
prefixes = ["pkg:github/boomdrivedev/"]
channel = "stable"

[[git]]
identities = ["pkg:github/boomdrivedev/schemas"]
branch = "stable"
"#;

/// GitHub answering every repository but schemas with no release; a
/// query naming schemas fails the test.
struct NoSchemasOnGitHub;

impl GraphQl for NoSchemasOnGitHub {
    fn query(&self, query: &str) -> Result<Value, String> {
        assert!(
            !query.contains("schemas"),
            "GitHub was asked of a dependency on a branch: {query}"
        );
        NoReleases.query(query)
    }
}

/// timber's answer about flume, its stable channel at 0.31.2; a question
/// about schemas fails the test.
struct NoSchemasOnTimber;

impl VersionsSource for NoSchemasOnTimber {
    fn versions(&self, _: &str, owner: &str, name: &str) -> Result<Value, String> {
        assert_ne!(name, "schemas", "timber was asked of {owner}/{name}");
        Ok(support::stable_of("flume", &["0.31.2"], &[("0.31.2", "")]))
    }
}

/// schemas, named outright for a branch beside a timber prefix of the
/// family, is never asked of timber but of the branch lookup alone, while
/// flume is asked of timber alone.
#[test]
fn dependency_channel_a_branch_outright_is_never_asked_of_timber() {
    let report = report(
        &github_reading(
            SCHEMAS_ON_A_BRANCH,
            &["boomdrivedev/schemas", "boomdrivedev/flume"],
        ),
        Ok(REPOSITORY),
        Lookups {
            github: NoSchemasOnGitHub,
            timber: NoSchemasOnTimber,
            drive: on_d1(),
            run: Offline,
            http: Offline,
            python_index: None,
            osv: NoOsv,
        },
        &Memory::default(),
        &MemoryNotes::default(),
        &options(),
    );
    assert_eq!(
        asked_of(&report, "pkg:github/boomdrivedev/schemas"),
        vec!["branch"]
    );
    assert_eq!(
        asked_of(&report, "pkg:github/boomdrivedev/flume"),
        vec!["timber"]
    );
}

/// schemas on a branch, under a binding that binds GitHub's releases
/// alone, so not the branch lookup, is asked of no release lookup, and is
/// known to no lookup, while worktrunk is asked of GitHub.
#[test]
fn dependency_channel_a_dependency_on_a_branch_is_asked_of_no_release_lookup() {
    let report = report(
        &github_reading(
            "[binding]\nrelease_lookups = [\"github-releases\"]\n\n[[git]]\nidentities = [\"pkg:github/boomdrivedev/schemas\"]\nbranch = \"stable\"\n",
            &["boomdrivedev/schemas", "max-sixty/worktrunk"],
        ),
        Ok(REPOSITORY),
        Lookups {
            github: NoSchemasOnGitHub,
            timber: NoSchemasOnTimber,
            drive: on_d1(),
            run: Offline,
            http: Offline,
            python_index: None,
            osv: NoOsv,
        },
        &Memory::default(),
        &MemoryNotes::default(),
        &options(),
    );
    let schemas = dependency(&report, "pkg:github/boomdrivedev/schemas");
    assert_eq!(schemas.status, Status::KnownToNoLookup);
    assert!(schemas.lookups.is_empty());
    assert_eq!(
        asked_of(&report, "pkg:github/max-sixty/worktrunk"),
        vec!["github-releases"]
    );
}

/// schemas on a branch, the branch lookup bound, is asked of the branch
/// lookup alone, and GitHub's releases not, while worktrunk is asked of
/// GitHub: the branch's head is schemas' one release.
#[test]
fn branch_pin_scan_asks_a_branch_dependency_of_the_branch_lookup_alone() {
    let recorded = Recorded::new(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../headwater-lookups/tests/answers"
    ));
    let mut reading = github_reading(
        "[[git]]\nidentities = [\"pkg:github/boomdrivedev/schemas\"]\nbranch = \"stable\"\n",
        &["boomdrivedev/schemas", "max-sixty/worktrunk"],
    );
    // schemas' lock records a commit `stable`'s head descends from.
    reading.deps.dependencies[0].declarations[0].revision =
        Some("3713d3138a934704e357f70c646e2c693f96c8ba".into());
    let report = report(
        &reading,
        Ok(REPOSITORY),
        Lookups {
            github: NoSchemasOnGitHub,
            timber: NoSchemasOnTimber,
            drive: on_d1(),
            run: &recorded,
            http: Offline,
            python_index: None,
            osv: NoOsv,
        },
        &Memory::default(),
        &MemoryNotes::default(),
        &options(),
    );
    assert_eq!(
        asked_of(&report, "pkg:github/boomdrivedev/schemas"),
        vec!["branch"]
    );
    assert_eq!(
        asked_of(&report, "pkg:github/max-sixty/worktrunk"),
        vec!["github-releases"]
    );
    assert_eq!(
        recorded.ran(),
        vec!["gh api repos/boomdrivedev/schemas/branches/stable".to_string()]
    );
    let schemas = dependency(&report, "pkg:github/boomdrivedev/schemas");
    assert_eq!(schemas.status, Status::Read);
    assert_eq!(schemas.lookups[0].releases, Some(1));
    assert!(report
        .binding
        .release_lookups
        .contains(&"branch".to_string()));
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
        drive: no_drive(),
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
    let notes = MemoryNotes::default();
    let first = OneRelease::default();
    report(
        &github_reading(FAVORITES, &["boomdrivedev/sluice"]),
        Ok(REPOSITORY),
        github_alone(&first),
        &store,
        &notes,
        &at("2026-12-08T09:00:00Z"),
    );
    assert_eq!(first.asked.borrow().len(), 1);

    let second = OneRelease::default();
    let later = report(
        &github_reading(FAVORITES, &["boomdrivedev/sluice", "max-sixty/worktrunk"]),
        Ok(REPOSITORY),
        github_alone(&second),
        &store,
        &notes,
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
    let notes = MemoryNotes::default();
    let reading = github_reading(FAVORITES, &["boomdrivedev/sluice", "max-sixty/worktrunk"]);
    let first = OneRelease::default();
    let before = report(
        &reading,
        Ok(REPOSITORY),
        github_alone(&first),
        &store,
        &notes,
        &at("2026-12-08T09:00:00Z"),
    );
    assert_eq!(first.asked.borrow().len(), 2);
    let after = report(
        &reading,
        Ok(REPOSITORY),
        github_alone(NoGitHub),
        &store,
        &notes,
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

/// The tier `family`, of cadence `1d`, holding sluice and worktrunk, with
/// sluice on timber's `stable`.
const FAMILY_ON_STABLE: &str = "[tiers.family]\ncadence = \"1d\"\nprefixes = [\"pkg:github/\"]\n\n[[timber]]\nidentities = [\"pkg:github/boomdrivedev/sluice\"]\nchannel = \"stable\"\n";

/// timber's answer about sluice: `stable`'s head at the version given, or
/// nothing answering, with the reason given. It is asked of no other
/// repository, and counts each time it is asked.
struct Stable {
    at: Result<&'static str, &'static str>,
    asked: std::cell::Cell<usize>,
}

impl Stable {
    fn at(version: &'static str) -> Stable {
        Stable {
            at: Ok(version),
            asked: std::cell::Cell::new(0),
        }
    }

    fn down(why: &'static str) -> Stable {
        Stable {
            at: Err(why),
            asked: std::cell::Cell::new(0),
        }
    }
}

impl VersionsSource for &Stable {
    fn versions(&self, _: &str, owner: &str, name: &str) -> Result<Value, String> {
        assert_eq!((owner, name), ("boomdrivedev", "sluice"));
        self.asked.set(self.asked.get() + 1);
        let version = self.at.map_err(str::to_string)?;
        Ok(support::stable_of(
            "sluice",
            &[version],
            &[(
                version,
                "## Fixes
",
            )],
        ))
    }
}

/// The scan of `reading` at `at_time` with `github` and `timber`, and no
/// other lookup reached, its held state kept in `store`.
fn timber_scan<G: GraphQl>(
    reading: &Reading,
    github: G,
    timber: &Stable,
    store: &dyn Store,
    at_time: &str,
) -> Report {
    report(
        reading,
        Ok(REPOSITORY),
        Lookups {
            github,
            timber,
            drive: on_d1(),
            run: Offline,
            http: Offline,
            python_index: None,
            osv: NoOsv,
        },
        store,
        &MemoryNotes::default(),
        &at(at_time),
    )
}

/// The versions `run` reports newer than sluice's pin.
fn newer_sluices(run: &Report) -> Vec<&str> {
    dependency(run, "pkg:github/boomdrivedev/sluice")
        .newer
        .iter()
        .flatten()
        .map(|r| r.version.as_str())
        .collect()
}

/// `stable` moved from 0.97.4 to 0.97.5 a minute after a run that scanned
/// `family`: the next run reports 0.97.5 of sluice, and asks GitHub nothing
/// about worktrunk, whose tier is not due.
#[test]
fn timber_at_once_scan_asks_timber_within_the_cadence() {
    let reading = github_reading(
        FAMILY_ON_STABLE,
        &["boomdrivedev/sluice", "max-sixty/worktrunk"],
    );
    let store = Memory::default();
    let github = OneRelease::default();
    let first = timber_scan(
        &reading,
        &github,
        &Stable::at("0.97.4"),
        &store,
        "2026-12-08T09:00:00Z",
    );
    assert_eq!(
        *github.asked.borrow(),
        vec!["owner: \"max-sixty\", name: \"worktrunk\""]
    );
    assert_eq!(newer_sluices(&first), vec!["0.97.4"]);

    let timber = Stable::at("0.97.5");
    let second = timber_scan(&reading, NoGitHub, &timber, &store, "2026-12-08T09:01:00Z");
    assert_eq!(timber.asked.get(), 1);
    assert_eq!(newer_sluices(&second), vec!["0.97.5"]);
    let sluice = dependency(&second, "pkg:github/boomdrivedev/sluice");
    assert_eq!(sluice.lookups[0].asked_at, "2026-12-08T09:01:00Z");
    let family = tier(&second, "family");
    assert!(!family.asked && !family.due, "{family:?}");
    let worktrunk = dependency(&second, "pkg:github/max-sixty/worktrunk");
    assert_eq!(worktrunk.newer.as_ref().unwrap()[0].version, "1.0.0");
    assert_eq!(worktrunk.lookups[0].asked_at, "2026-12-08T09:00:00Z");
}

/// Nothing answers on timber's socket an hour after `family` was scanned:
/// sluice is unread naming the socket, `family` is not due, and the next
/// run asks timber again.
#[test]
fn timber_at_once_scan_unread_timber_leaves_its_tier_not_due() {
    let reading = github_reading(
        FAMILY_ON_STABLE,
        &["boomdrivedev/sluice", "max-sixty/worktrunk"],
    );
    let store = Memory::default();
    timber_scan(
        &reading,
        &OneRelease::default(),
        &Stable::at("0.97.4"),
        &store,
        "2026-12-08T09:00:00Z",
    );
    let down =
        Stable::down("timber's serving process at /state/timber/drive-store.sock did not answer");
    for (n, at_time) in ["2026-12-08T10:00:00Z", "2026-12-08T10:01:00Z"]
        .into_iter()
        .enumerate()
    {
        let run = timber_scan(&reading, NoGitHub, &down, &store, at_time);
        assert_eq!(down.asked.get(), n + 1);
        let sluice = dependency(&run, "pkg:github/boomdrivedev/sluice");
        let Status::Unread { reason } = &sluice.status else {
            panic!("sluice is read: {sluice:?}")
        };
        assert!(reason.contains("drive-store.sock"), "{reason}");
        let family = tier(&run, "family");
        assert!(!family.asked && !family.due, "{family:?}");
        assert_eq!(family.due_at.as_deref(), Some("2026-12-09T09:00:00Z"));
    }
}

/// A store and the reading of sluice on `stable` and worktrunk on no
/// channel, scanned once at 09:00 with `stable` at 0.97.5: one event, which
/// names `family`.
fn scanned_at_nine() -> (Memory, Reading) {
    let reading = github_reading(
        FAMILY_ON_STABLE,
        &["boomdrivedev/sluice", "max-sixty/worktrunk"],
    );
    let store = Memory::default();
    timber_scan(
        &reading,
        &OneRelease::default(),
        &Stable::at("0.97.5"),
        &store,
        "2026-12-08T09:00:00Z",
    );
    assert_eq!(store.events(REPOSITORY).len(), 1);
    (store, reading)
}

/// `stable` is where it was a minute ago: the store gains no event, and the
/// report gives this run's answer and time, saying that nothing was written
/// since timber answered as held. A pin that has since reached the head is
/// no change of timber's answer either.
#[test]
fn timber_at_once_event_none_where_the_channel_has_not_moved() {
    let (store, mut reading) = scanned_at_nine();
    let timber = Stable::at("0.97.5");
    let run = timber_scan(&reading, NoGitHub, &timber, &store, "2026-12-08T09:01:00Z");
    assert_eq!(timber.asked.get(), 1);
    assert_eq!(store.events(REPOSITORY).len(), 1);
    assert!(run.held.read && !run.held.written, "{:?}", run.held);
    let reason = run.held.reason.as_deref().unwrap();
    assert!(reason.contains("timber answered as held"), "{reason}");
    assert_eq!(newer_sluices(&run), vec!["0.97.5"]);
    let sluice = dependency(&run, "pkg:github/boomdrivedev/sluice");
    assert_eq!(sluice.lookups[0].asked_at, "2026-12-08T09:01:00Z");

    reading.deps.dependencies[0].declarations[0].pin = Pin::Known("0.97.5".into());
    let landed = timber_scan(&reading, NoGitHub, &timber, &store, "2026-12-08T09:02:00Z");
    assert_eq!(store.events(REPOSITORY).len(), 1);
    assert!(newer_sluices(&landed).is_empty());
}

/// `stable` moved to 0.97.6: the store gains one event that names no tier
/// and holds timber's answer of 0.97.6 for sluice, and nothing of
/// worktrunk's lookups.
#[test]
fn timber_at_once_event_one_where_the_channel_moved() {
    let (store, reading) = scanned_at_nine();
    for at_time in ["2026-12-08T09:01:00Z", "2026-12-08T09:02:00Z"] {
        timber_scan(&reading, NoGitHub, &Stable::at("0.97.6"), &store, at_time);
    }
    let found = findings_of(&store);
    assert_eq!(found.len(), 2);
    let moved = &found[1];
    assert_eq!(moved.began, "2026-12-08T09:01:00Z");
    assert!(moved.tiers.is_empty(), "{:?}", moved.tiers);
    let sluice = &moved.dependencies[0].lookups[0];
    assert_eq!(sluice.lookup, "timber");
    let versions: Vec<&str> = sluice
        .releases
        .iter()
        .flatten()
        .map(|r| r.version.as_str())
        .collect();
    assert_eq!(versions, vec!["0.97.6"]);
    assert!(moved.dependencies[1].scanned.is_none());
    assert!(moved.dependencies[1].lookups.is_empty());
}

/// Nothing answers on timber's socket in two runs in turn: the first
/// writes one event that holds the failure, and the second writes none. Its
/// answer once timber is back is written again.
#[test]
fn timber_at_once_event_one_for_a_failure_seen_twice() {
    let (store, reading) = scanned_at_nine();
    let down = Stable::down("connection refused");
    let first = timber_scan(&reading, NoGitHub, &down, &store, "2026-12-08T09:01:00Z");
    assert!(first.held.written, "{:?}", first.held);
    let second = timber_scan(&reading, NoGitHub, &down, &store, "2026-12-08T09:02:00Z");
    assert!(!second.held.written, "{:?}", second.held);
    let found = findings_of(&store);
    assert_eq!(found.len(), 2);
    let failed = found[1].dependencies[0].lookups[0].failed.as_deref();
    assert!(failed.unwrap().contains("connection refused"), "{failed:?}");

    let back = Stable::at("0.97.5");
    let third = timber_scan(&reading, NoGitHub, &back, &store, "2026-12-08T09:03:00Z");
    assert!(third.held.written, "{:?}", third.held);
    assert_eq!(newer_sluices(&third), vec!["0.97.5"]);
}

/// The event of a channel that moved leaves `family`'s newest scan, its
/// last complete scan and when it falls due as they were.
#[test]
fn timber_at_once_event_moves_no_tiers_times() {
    let (store, reading) = scanned_at_nine();
    let run = timber_scan(
        &reading,
        NoGitHub,
        &Stable::at("0.97.6"),
        &store,
        "2026-12-08T10:00:00Z",
    );
    assert!(run.held.written, "{:?}", run.held);
    let (held, _) = store.read(REPOSITORY).unwrap();
    let family = &headwater_core::held::tiers(&reading, &held, "2026-12-08T10:00:00Z")["family"];
    assert_eq!(
        family,
        &TierScans {
            newest: Some("2026-12-08T09:00:00Z".into()),
            last_complete: Some("2026-12-08T09:00:00Z".into()),
            due: false,
            due_at: Some("2026-12-09T09:00:00Z".into()),
        }
    );
}

/// The findings each event of `store` records for the repository.
fn findings_of(store: &Memory) -> Vec<headwater_core::held::Findings> {
    store
        .events(REPOSITORY)
        .into_iter()
        .filter_map(|event| match event {
            Event::Scanned(findings) => Some(findings),
            Event::Acknowledged(_) => None,
        })
        .collect()
}

/// `favorites`, of cadence `1h`, names sluice, and `default` names
/// worktrunk: a run an hour and a half after one that scanned both finds
/// `favorites` alone due, and the store gains one event naming
/// `favorites` and not `default`.
#[test]
fn c6_a_run_that_scans_a_tier_writes_one_event() {
    let hourly =
        "[tiers.favorites]\ncadence = \"1h\"\nidentities = [\"pkg:github/boomdrivedev/sluice\"]\n";
    let reading = github_reading(hourly, &["boomdrivedev/sluice", "max-sixty/worktrunk"]);
    let (store, notes) = (Memory::default(), MemoryNotes::default());
    for at_time in ["2026-12-08T09:00:00Z", "2026-12-08T10:30:00Z"] {
        let github = OneRelease::default();
        let run = report(
            &reading,
            Ok(REPOSITORY),
            github_alone(&github),
            &store,
            &notes,
            &at(at_time),
        );
        assert!(run.held.read && run.held.written, "{:?}", run.held);
    }
    let found = findings_of(&store);
    assert_eq!(found.len(), 2);
    let names =
        |n: usize| -> Vec<&str> { found[n].tiers.iter().map(|t| t.name.as_str()).collect() };
    assert_eq!(names(0), vec!["default", "favorites"]);
    assert_eq!(names(1), vec!["favorites"]);
    let later = &found[1];
    assert_eq!(later.began, "2026-12-08T10:30:00Z");
    assert_eq!(later.repository, REPOSITORY);
    let scanned: Vec<(&str, bool)> = later
        .dependencies
        .iter()
        .map(|d| (d.identity.as_str(), d.scanned.is_some()))
        .collect();
    assert_eq!(
        scanned,
        vec![
            ("pkg:github/boomdrivedev/sluice", true),
            ("pkg:github/max-sixty/worktrunk", false)
        ]
    );
    assert!(later.dependencies[1].lookups.is_empty());
}

/// A run within every tier's cadence scans no tier: the store gains no
/// event, and the report says this run recorded nothing.
#[test]
fn c6_a_run_that_scans_no_tier_writes_nothing() {
    let reading = github_reading(FAVORITES, &["boomdrivedev/sluice"]);
    let (store, notes) = (Memory::default(), MemoryNotes::default());
    let first = OneRelease::default();
    report(
        &reading,
        Ok(REPOSITORY),
        github_alone(&first),
        &store,
        &notes,
        &at("2026-12-08T09:00:00Z"),
    );
    assert_eq!(store.events(REPOSITORY).len(), 1);
    let later = report(
        &reading,
        Ok(REPOSITORY),
        github_alone(NoGitHub),
        &store,
        &notes,
        &at("2026-12-08T10:00:00Z"),
    );
    assert_eq!(store.events(REPOSITORY).len(), 1);
    assert!(later.held.read && !later.held.written);
    assert!(later.tiers.iter().all(|t| !t.asked));
    let reason = later.held.reason.as_deref().unwrap();
    assert!(reason.contains("no tier was due"), "{reason}");
}

/// A scan of a checkout whose clone's `origin` is
/// `https://github.com/boomdrivedev/headwater`, with the drive `local`:
/// the report names the drive `local`, the store `headwater_local` and the
/// repository `boomdrivedev/headwater`, read and written.
#[test]
fn c6_the_report_names_its_drive_store_and_repository() {
    let dir = tempfile::tempdir().unwrap();
    lodash_clone(
        dir.path(),
        "4.17.20",
        "https://github.com/boomdrivedev/headwater",
    );
    let state = tempfile::tempdir().unwrap();
    let npm = NpmHost::failing(None);
    let run = npm_scan(
        dir.path(),
        &npm,
        &drive_store(state.path()),
        "2026-12-08T09:00:00Z",
    );
    assert_eq!(
        serde_json::to_value(&run.held).unwrap(),
        json!({"place": "headwater_local", "drive": "local", "store": "headwater_local",
               "repository": "boomdrivedev/headwater", "read": true, "written": true})
    );
    assert!(state.path().join("stores/headwater_local").is_dir());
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
        drive: no_drive(),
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
    let notes = MemoryNotes::default();
    let npm = NpmHost::failing(Some("lodash"));
    let first = report(
        &reading,
        Ok(REPOSITORY),
        npm_alone(&npm, QuietOsv),
        &store,
        &notes,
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
        Ok(REPOSITORY),
        npm_alone(&npm, QuietOsv),
        &store,
        &notes,
        &at("2026-12-08T10:00:00Z"),
    );
    assert_eq!(npm.asked(), vec!["lodash", "react"]);
    assert!(tier(&later, "favorites").asked);
    assert!(!tier(&later, "favorites").due);

    let store = Memory::default();
    let notes = MemoryNotes::default();
    let npm = NpmHost::failing(None);
    let first = report(
        &reading,
        Ok(REPOSITORY),
        npm_alone(&npm, OsvFailsForLodash),
        &store,
        &notes,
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
        Ok(REPOSITORY),
        npm_alone(&npm, QuietOsv),
        &store,
        &notes,
        &at("2026-12-08T10:00:00Z"),
    );
    assert_eq!(npm.asked(), vec!["lodash", "react"]);
    assert!(tier(&later, "favorites").asked);
}

/// OSV naming GHSA-35jh-r3h4-6jhm of each version of `named`, unreached
/// with `HTTP 503` for a request that asks about `failing`, and keeping
/// each version asked, by request.
struct OsvByVersion {
    named: &'static [&'static str],
    failing: Option<&'static str>,
    asked: RefCell<Vec<Vec<String>>>,
}

impl OsvByVersion {
    fn naming(named: &'static [&'static str], failing: Option<&'static str>) -> OsvByVersion {
        OsvByVersion {
            named,
            failing,
            asked: RefCell::new(vec![]),
        }
    }
}

impl OsvApi for &OsvByVersion {
    fn post(&self, _: &str, body: &Value) -> Result<Value, String> {
        let versions: Vec<String> = body["queries"]
            .as_array()
            .unwrap()
            .iter()
            .map(|q| q["version"].as_str().unwrap().to_string())
            .collect();
        self.asked.borrow_mut().push(versions.clone());
        if versions.iter().any(|v| self.failing == Some(v.as_str())) {
            return Err("HTTP 503".into());
        }
        let results: Vec<Value> = versions
            .iter()
            .map(|v| match self.named.contains(&v.as_str()) {
                true => json!({"vulns": [{"id": "GHSA-35jh-r3h4-6jhm"}]}),
                false => json!({}),
            })
            .collect();
        Ok(json!({ "results": results }))
    }
    fn get(&self, path: &str) -> Result<Value, String> {
        assert_eq!(path, "/v1/vulns/GHSA-35jh-r3h4-6jhm");
        Ok(json!({"id": "GHSA-35jh-r3h4-6jhm"}))
    }
}

/// The report of `npm_favorites` with `osv`, and the `advisories` fact of
/// each newer release of lodash, by its version.
fn lodash_fixes(osv: &OsvByVersion) -> (Report, BTreeMap<String, Value>) {
    let report = report(
        &npm_favorites(),
        Ok(REPOSITORY),
        npm_alone(&NpmHost::failing(None), osv),
        &Memory::default(),
        &MemoryNotes::default(),
        &at("2026-12-08T09:00:00Z"),
    );
    let facts = dependency(&report, "pkg:npm/lodash")
        .newer
        .iter()
        .flatten()
        .map(|r| (r.version.clone(), r.facts["advisories"].clone()))
        .collect();
    (report, facts)
}

/// An advisory names lodash's pin 4.17.20 and 4.17.21 too: 4.17.21 fixes
/// nothing, and 19.0.0 fixes it. OSV is asked about the releases of lodash
/// alone, since no advisory names react's pin.
#[test]
fn seventy_one_a_release_names_only_the_advisories_it_fixes() {
    let osv = OsvByVersion::naming(&["4.17.20", "4.17.21"], None);
    let (report, facts) = lodash_fixes(&osv);
    assert_eq!(facts["4.17.21"], "none");
    assert_eq!(facts["19.0.0"], json!(["GHSA-35jh-r3h4-6jhm"]));
    let lodash = dependency(&report, "pkg:npm/lodash");
    assert_eq!(lodash.status, Status::Read);
    assert_eq!(lodash.advisories.named[0].pins, vec!["4.17.20"]);

    let mut asked = osv.asked.borrow().clone();
    assert_eq!(asked.len(), 2);
    assert_eq!(asked[0], vec!["4.17.20", "18.3.1"]);
    asked[1].sort();
    assert!(asked[1].contains(&"4.17.21".to_string()));
    assert_eq!(asked[1].len(), facts.len());
}

/// OSV answers of the pins, and is unreached for the releases: lodash is
/// still affected, what its releases fix is unread, and it says why.
#[test]
fn eighteen_a_release_osv_did_not_answer_of_fixes_nothing_known() {
    let osv = OsvByVersion::naming(&["4.17.20"], Some("4.17.21"));
    let (report, facts) = lodash_fixes(&osv);
    assert!(facts.values().all(|f| f == "unread"), "{facts:?}");
    let lodash = dependency(&report, "pkg:npm/lodash");
    assert_eq!(
        lodash.advisories.status,
        AdvisoriesStatus::Read { affected: true }
    );
    assert_eq!(
        lodash.status,
        Status::Unread {
            reason: "osv: HTTP 503".into()
        }
    );
    assert_eq!(dependency(&report, "pkg:npm/react").status, Status::Read);
}

/// `twin` and `other-twin` both name worktrunk outright: a run an hour
/// after one that asked them asks worktrunk's release lookups again.
#[test]
fn fifty_seven_two_tiers_alike_are_asked_every_run() {
    let twins = "[tiers.twin]\ncadence = \"7d\"\nidentities = [\"pkg:github/max-sixty/worktrunk\"]\n\n[tiers.other-twin]\ncadence = \"7d\"\nidentities = [\"pkg:github/max-sixty/worktrunk\"]\n";
    let reading = github_reading(twins, &["max-sixty/worktrunk"]);
    let store = Memory::default();
    let notes = MemoryNotes::default();
    let worktrunk = vec!["owner: \"max-sixty\", name: \"worktrunk\"".to_string()];
    for at_time in ["2026-12-08T09:00:00Z", "2026-12-08T10:00:00Z"] {
        let github = OneRelease::default();
        let run = report(
            &reading,
            Ok(REPOSITORY),
            github_alone(&github),
            &store,
            &notes,
            &at(at_time),
        );
        assert_eq!(*github.asked.borrow(), worktrunk, "at {at_time}");
        assert!(matches!(
            &run.unplaced[0].status,
            Status::Unread { reason } if reason.contains("named alike")
        ));
    }
}

/// The scan of `github_reading`'s sluice and worktrunk, favorites of
/// cadence `1d`, for `repository`, its held state kept in `store`.
fn sluice_and_worktrunk(
    repository: Result<&str, &str>,
    github: &OneRelease,
    store: &dyn Store,
) -> Report {
    report(
        &github_reading(FAVORITES, &["boomdrivedev/sluice", "max-sixty/worktrunk"]),
        repository,
        github_alone(github),
        store,
        &MemoryNotes::default(),
        &at("2026-12-08T09:00:00Z"),
    )
}

/// A run of a directory in no git repository asks every tier, writes
/// nothing, and reports its held state unread because the checkout has no
/// git directory.
#[test]
fn b6_a_run_in_no_git_repository_writes_nothing() {
    let dir = tempfile::tempdir().unwrap();
    let github = OneRelease::default();
    let named = repository_of(dir.path());
    let run = sluice_and_worktrunk(
        named.as_deref().map_err(String::as_str),
        &github,
        &Memory::default(),
    );
    assert_eq!(github.asked.borrow().len(), 2);
    assert!(run.tiers.iter().all(|t| t.asked));
    assert_eq!(
        serde_json::to_value(&run.held).unwrap(),
        json!({"place": "memory", "drive": "local", "store": "memory", "repository": null,
               "read": false, "written": false, "reason": "the checkout has no git directory"})
    );
    assert_eq!(std::fs::read_dir(dir.path()).unwrap().count(), 0);
}

/// A checkout made a git repository, with nothing tracked and no remote.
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

/// A run of a clone that names no `origin` asks every tier, writes
/// nothing, and reports its held state unread because the clone names no
/// `origin`.
#[test]
fn c6_a_clone_with_no_origin_writes_nothing() {
    let dir = git_checkout();
    let github = OneRelease::default();
    let store = Memory::default();
    let named = repository_of(dir.path());
    let run = sluice_and_worktrunk(named.as_deref().map_err(String::as_str), &github, &store);
    assert_eq!(github.asked.borrow().len(), 2);
    assert!(run.tiers.iter().all(|t| t.asked));
    assert!(!run.held.read && !run.held.written);
    assert_eq!(run.held.repository, None);
    assert_eq!(
        run.held.reason.as_deref(),
        Some("the clone names no `origin`")
    );
    assert!(store.events(REPOSITORY).is_empty());
}

/// The build a test's own opening of a store is filled by, another than the
/// binary's.
fn built() -> open::Build {
    open::Build::new("0a1b2c3d", "a test")
}

/// headwater's store for the drive `local` in the state folder `state`.
fn drive_store(state: &Path) -> DriveStore {
    DriveStore::new(Some(state.to_path_buf()), open::local(), built(), None)
}

/// The store's folder holds an event log that LiveStore does not read:
/// the run asks every tier, leaves the folder byte for byte as it was, and
/// its report says the held state is unread, naming why.
#[test]
fn b6_a_run_never_writes_over_a_held_state_it_cannot_read() {
    let state = tempfile::tempdir().unwrap();
    let folder = state.path().join("stores/headwater_local");
    std::fs::create_dir_all(&folder).unwrap();
    let text = "not an event log that LiveStore reads\n".repeat(64);
    std::fs::write(folder.join("eventlog.db"), &text).unwrap();
    let before = files_of(&folder);
    let github = OneRelease::default();
    let run = sluice_and_worktrunk(Ok(REPOSITORY), &github, &drive_store(state.path()));
    assert_eq!(github.asked.borrow().len(), 2);
    assert!(run.tiers.iter().all(|t| t.asked));
    assert!(!run.held.read && !run.held.written);
    let reason = run.held.reason.as_deref().unwrap();
    assert!(reason.contains("headwater_local"), "{reason}");
    assert_eq!(
        std::fs::read_to_string(folder.join("eventlog.db")).unwrap(),
        text
    );
    assert_eq!(
        files_of(&folder).get("eventlog.db"),
        before.get("eventlog.db")
    );
}

/// Each file under `folder`, by its path from it, with its bytes.
fn files_of(folder: &Path) -> BTreeMap<String, Vec<u8>> {
    let mut files = BTreeMap::new();
    let mut folders = vec![folder.to_path_buf()];
    while let Some(at) = folders.pop() {
        for entry in std::fs::read_dir(&at).unwrap() {
            let path = entry.unwrap().path();
            if path.is_dir() {
                folders.push(path);
            } else {
                let name = path.strip_prefix(folder).unwrap().display().to_string();
                files.insert(name, std::fs::read(&path).unwrap());
            }
        }
    }
    files
}

/// weir cannot look for the store in headwater's state folder, as a file
/// stands where the folder would be: the run asks every tier, writes nothing, and its report says
/// the held state is unread, naming the folder and why.
#[test]
fn c6_a_store_that_does_not_open_says_why() {
    let dir = tempfile::tempdir().unwrap();
    let file = dir.path().join("state");
    std::fs::write(&file, "a file, not a folder").unwrap();
    let github = OneRelease::default();
    let run = sluice_and_worktrunk(Ok(REPOSITORY), &github, &drive_store(&file));
    assert_eq!(github.asked.borrow().len(), 2);
    assert!(run.tiers.iter().all(|t| t.asked));
    assert!(!run.held.read && !run.held.written);
    let reason = run.held.reason.as_deref().unwrap();
    let folder = file.join("stores/headwater_local");
    assert!(reason.contains(&folder.display().to_string()), "{reason}");
    assert!(
        reason.contains("could not tell whether the store is there"),
        "{reason}"
    );
    assert_eq!(
        std::fs::read_to_string(&file).unwrap(),
        "a file, not a folder"
    );
}

/// A store that reads, and refuses every write.
struct Unwritable(Memory);

impl Store for Unwritable {
    fn place(&self) -> Place {
        self.0.place()
    }
    fn read(&self, repository: &str) -> Result<(Held, Version), String> {
        self.0.read(repository)
    }
    fn record(&self, _: &str, _: Version, _: &Event) -> Result<(), WriteError> {
        Err(WriteError::Failed(
            "the store at /state/stores/headwater_local: Permission denied (os error 13)".into(),
        ))
    }
    fn unread_versions(&self, identity: &str, lookup: &str) -> Result<UnreadVersions, String> {
        self.0.unread_versions(identity, lookup)
    }
}

/// A held state that cannot be written never keeps the report from being
/// given: the report is whole, and says the held state was not written,
/// naming why.
#[test]
fn b6_a_run_gives_its_report_when_the_held_state_cannot_be_written() {
    let github = OneRelease::default();
    let store = Unwritable(Memory::default());
    let run = sluice_and_worktrunk(Ok(REPOSITORY), &github, &store);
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
    assert!(store.0.events(REPOSITORY).is_empty());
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

/// The scan of the checkout `checkout` with npm `run` on the path, for
/// the repository its clone's `origin` names, its held state kept in
/// `store`.
fn npm_scan<R: Run>(checkout: &Path, run: R, store: &dyn Store, at_time: &str) -> Report {
    let named = repository_of(checkout);
    scan(
        checkout,
        named.as_deref().map_err(String::as_str),
        Lookups {
            github: NoGitHub,
            timber: NoTimber,
            drive: no_drive(),
            run,
            http: Offline,
            python_index: None,
            osv: QuietOsv,
        },
        store,
        &MemoryNotes::default(),
        &at(at_time),
    )
}

/// A clone whose git tracks a lockfile pinning lodash at `pin`, its
/// `origin` the address `origin`, at its first commit.
fn lodash_clone(dir: &Path, pin: &str, origin: &str) {
    tracked(
        dir,
        &[
            (
                "package.json",
                r#"{"dependencies": {"lodash": "^4.17.20"}}"#,
            ),
            (
                "package-lock.json",
                &format!(
                    r#"{{"lockfileVersion": 3, "packages": {{"node_modules/lodash": {{"version": "{pin}"}}}}}}"#
                ),
            ),
        ],
    );
    git_in(dir, &["commit", "-q", "-m", "one"]);
    git_in(dir, &["remote", "add", "origin", origin]);
}

/// Each worktree file and each file of the git directory of `clone`, with
/// its bytes, as git's status sees the worktree with no lock taken.
fn clone_state(clone: &Path) -> (String, BTreeMap<String, Vec<u8>>) {
    let status = git_in(
        clone,
        &[
            "--no-optional-locks",
            "status",
            "--porcelain",
            "--ignored",
            "--untracked-files=all",
        ],
    );
    (status, files_of(clone))
}

/// A run in one clone, with uncommitted changes, asks npm about lodash; a
/// run within the cadence in a second clone, whose `origin` names the same
/// repository in another spelling, with one store of the drive, asks no
/// release lookup and reports npm's answer with its time; neither changes
/// a file of either checkout's content or either clone's git directory.
#[test]
fn sixty_one_two_clones_of_one_repository_share_one_held_state() {
    let dir = tempfile::tempdir().unwrap();
    let (first, second) = (dir.path().join("first"), dir.path().join("second"));
    lodash_clone(
        &first,
        "4.17.20",
        "https://github.com/boomdrivedev/headwater.git",
    );
    lodash_clone(
        &second,
        "4.17.20",
        "git@github.com:BoomdriveDev/Headwater.git",
    );
    std::fs::write(
        first.join("package.json"),
        r#"{"name": "app", "dependencies": {"lodash": "^4.17.20"}}"#,
    )
    .unwrap();
    let before = [clone_state(&first), clone_state(&second)];
    let state = tempfile::tempdir().unwrap();
    let store = drive_store(state.path());

    let npm = NpmHost::failing(None);
    let one = npm_scan(&first, &npm, &store, "2026-12-08T09:00:00Z");
    assert!(one.repository.changes);
    assert_eq!(npm.asked(), vec!["lodash"]);
    assert_eq!(one.held.repository.as_deref(), Some(REPOSITORY));
    assert!(one.held.written, "{:?}", one.held);

    let other = npm_scan(&second, NoRun, &store, "2026-12-08T10:00:00Z");
    assert_eq!(other.held.repository.as_deref(), Some(REPOSITORY));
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
    assert_eq!([clone_state(&first), clone_state(&second)], before);
}

/// 4.17.21 of lodash is dismissed in one clone, and a second clone whose
/// `origin` names the same repository in another spelling scans with the
/// same store of the drive: its report leaves 4.17.21 out.
#[test]
fn sixty_one_an_acknowledgement_holds_in_another_checkout() {
    let dir = tempfile::tempdir().unwrap();
    let (first, second) = (dir.path().join("first"), dir.path().join("second"));
    lodash_clone(
        &first,
        "4.17.20",
        "https://github.com/boomdrivedev/headwater.git",
    );
    lodash_clone(
        &second,
        "4.17.20",
        "git@github.com:BoomdriveDev/Headwater.git",
    );
    let state = tempfile::tempdir().unwrap();
    let store = drive_store(state.path());

    let request = headwater_command::ack::Request {
        release: "pkg:npm/lodash@4.17.21".into(),
        words: vec![Word::Dismissed],
        by: Some("Ada".into()),
    };
    let named = repository_of(&first).unwrap();
    let given = headwater_command::ack::acknowledgement(
        &first,
        &named,
        &request,
        None,
        "2026-12-08T08:00:00Z",
    )
    .unwrap();
    headwater_command::ack::record(&store, &given).unwrap();

    let npm = NpmHost::failing(None);
    let other = npm_scan(&second, &npm, &store, "2026-12-08T09:00:00Z");
    let lodash = dependency(&other, "pkg:npm/lodash");
    let newer: Vec<&str> = lodash
        .newer
        .as_ref()
        .unwrap()
        .iter()
        .map(|r| r.version.as_str())
        .collect();
    assert!(!newer.contains(&"4.17.21"), "{newer:?}");
    assert!(newer.contains(&"19.0.0"), "{newer:?}");
    assert_eq!(lodash.left_out_by_acknowledgements, 1);
    assert_eq!(lodash.acknowledgements[0].by, "Ada");
}

/// npm's kept answer of lodash was asked at 4.17.20; a checkout of the
/// repository pinning it at 4.17.19, within the tier's cadence, counts
/// lodash as never scanned and asks its release lookups again.
#[test]
fn sixty_three_a_checkout_at_an_earlier_pin_asks_again() {
    let dir = tempfile::tempdir().unwrap();
    let (first, second) = (dir.path().join("first"), dir.path().join("second"));
    lodash_clone(
        &first,
        "4.17.20",
        "https://github.com/boomdrivedev/headwater",
    );
    lodash_clone(
        &second,
        "4.17.19",
        "https://github.com/boomdrivedev/headwater",
    );
    let store = Memory::default();
    let npm = NpmHost::failing(None);
    npm_scan(&first, &npm, &store, "2026-12-08T09:00:00Z");
    assert_eq!(npm.asked(), vec!["lodash"]);

    let npm = NpmHost::failing(None);
    let earlier = npm_scan(&second, &npm, &store, "2026-12-08T10:00:00Z");
    assert_eq!(npm.asked(), vec!["lodash"]);
    assert!(earlier.tiers.iter().all(|t| t.asked));
    let lodash = dependency(&earlier, "pkg:npm/lodash");
    assert_eq!(lodash.lookups[0].asked_at, "2026-12-08T10:00:00Z");
    assert!(lodash
        .newer
        .as_ref()
        .unwrap()
        .iter()
        .any(|r| r.version == "4.17.20"));
}

/// GitHub listing sluice's 0.98.0, with its notes, and counting each ask.
#[derive(Default)]
struct SluiceWithNotes {
    asked: RefCell<usize>,
}

/// The notes upstream wrote of sluice's 0.98.0.
const NOTES_0_98_0: &str = "## 0.98.0\n\n- Each landing names its bolt.\n";

impl GraphQl for &SluiceWithNotes {
    fn query(&self, query: &str) -> Result<Value, String> {
        let release = json!({"releases": {"pageInfo": {"hasNextPage": false, "endCursor": null}, "nodes": [
            {"tagName": "v0.98.0", "url": "https://github.com/boomdrivedev/sluice/releases/tag/v0.98.0",
             "publishedAt": "2026-12-01T00:00:00Z", "createdAt": "2026-12-01T00:00:00Z",
             "isPrerelease": false, "isDraft": false, "description": NOTES_0_98_0}
        ]}});
        let mut data = serde_json::Map::new();
        for (i, _) in query.split("repository(").skip(1).enumerate() {
            *self.asked.borrow_mut() += 1;
            data.insert(format!("r{i}"), release.clone());
        }
        Ok(json!({ "data": data }))
    }
}

/// The notes of sluice's 0.98.0 as `run` gives them.
fn notes_of(run: &Report) -> &headwater_core::report::NotesReport {
    let sluice = dependency(run, "pkg:github/boomdrivedev/sluice");
    let release = &sluice.newer.as_ref().unwrap()[0];
    assert_eq!(release.version, "0.98.0");
    &release.notes[0]
}

/// A scan on one host reads 0.98.0's notes of sluice; a scan on a second
/// host of the drive, with notes of its own and one store, within the
/// tier's cadence, gives them unread, saying this host keeps none, and
/// reaches no release lookup; once the tier falls due, the second host's
/// scan gives them whole and keeps them.
#[test]
fn fifty_five_a_second_host_keeps_no_notes_until_the_tiers_next_scan() {
    let reading = github_reading(FAVORITES, &["boomdrivedev/sluice"]);
    let store = Memory::default();
    let (one, two) = (tempfile::tempdir().unwrap(), tempfile::tempdir().unwrap());
    let first_host = NotesFolder::new(Some(one.path().to_path_buf()));
    let second_host = NotesFolder::new(Some(two.path().to_path_buf()));
    let sluice = Identity::github("boomdrivedev", "sluice");

    let github = SluiceWithNotes::default();
    let first = report(
        &reading,
        Ok(REPOSITORY),
        github_alone(&github),
        &store,
        &first_host,
        &at("2026-12-08T09:00:00Z"),
    );
    assert_eq!(*github.asked.borrow(), 1);
    assert_eq!(notes_of(&first).text.as_deref(), Some(NOTES_0_98_0));
    assert_eq!(
        first_host.read(&sluice, "0.98.0", "github-release"),
        Ok(Some(NotesAnswer::Text(NOTES_0_98_0.into())))
    );

    let held = report(
        &reading,
        Ok(REPOSITORY),
        github_alone(NoGitHub),
        &store,
        &second_host,
        &at("2026-12-08T10:00:00Z"),
    );
    assert!(held.tiers.iter().all(|t| !t.asked));
    let unread = notes_of(&held);
    assert_eq!(unread.state, "unread");
    assert_eq!(unread.reason.as_deref(), Some(NONE_KEPT));
    assert_eq!(
        second_host.read(&sluice, "0.98.0", "github-release"),
        Ok(None)
    );

    let github = SluiceWithNotes::default();
    let due = report(
        &reading,
        Ok(REPOSITORY),
        github_alone(&github),
        &store,
        &second_host,
        &at("2026-12-09T09:00:00Z"),
    );
    assert_eq!(*github.asked.borrow(), 1);
    let whole = notes_of(&due);
    assert_eq!(
        (whole.state, whole.text.as_deref(), whole.whole),
        ("text", Some(NOTES_0_98_0), Some(true))
    );
    assert_eq!(
        second_host.read(&sluice, "0.98.0", "github-release"),
        Ok(Some(NotesAnswer::Text(NOTES_0_98_0.into())))
    );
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

/// A run asks every tier; the store is then left with the repository's
/// acknowledgements alone; the next run, whose lookups answer as they
/// did, asks every tier again and reports what the first did but for its
/// times, every acknowledgement still applied.
#[test]
fn twenty_nine_a_discarded_held_state_rebuilds_the_report() {
    let (store, notes) = (Memory::default(), MemoryNotes::default());
    let reading = github_reading(FAVORITES, &["boomdrivedev/sluice", "max-sixty/worktrunk"]);
    let dismissal = Event::Acknowledged(Acknowledgement {
        repository: REPOSITORY.into(),
        identity: "pkg:github/max-sixty/worktrunk".into(),
        version: "1.0.0".into(),
        word: Word::Dismissed,
        by: "Ada <ada@example.com>".into(),
        at: "2026-12-08T08:00:00Z".into(),
    });
    store.record(REPOSITORY, Version(0), &dismissal).unwrap();
    let first = OneRelease::default();
    let one = report(
        &reading,
        Ok(REPOSITORY),
        github_alone(&first),
        &store,
        &notes,
        &at("2026-12-08T09:00:00Z"),
    );
    assert!(one.held.written);

    let left = Memory::default();
    for event in store.events(REPOSITORY) {
        if matches!(event, Event::Acknowledged(_)) {
            let (_, version) = left.read(REPOSITORY).unwrap();
            left.record(REPOSITORY, version, &event).unwrap();
        }
    }
    let second = OneRelease::default();
    let other = report(
        &reading,
        Ok(REPOSITORY),
        github_alone(&second),
        &left,
        &notes,
        &at("2026-12-08T10:00:00Z"),
    );
    assert_eq!(*second.asked.borrow(), *first.asked.borrow());
    assert!(other.tiers.iter().all(|t| t.asked));
    let [mut one, mut other] = [one, other].map(|r| serde_json::to_value(r).unwrap());
    but_for_times(&mut one);
    but_for_times(&mut other);
    assert_eq!(other, one);
}

/// GitHub listing 900 releases of each repository, each at a link a
/// kibibyte long.
struct ManyReleases;

impl GraphQl for ManyReleases {
    fn query(&self, query: &str) -> Result<Value, String> {
        let long = "x".repeat(1024);
        let nodes: Vec<Value> = (1..=900)
            .map(|minor| {
                json!({"tagName": format!("v1.{minor}.0"),
                       "url": format!("https://example.invalid/{long}/v1.{minor}.0"),
                       "publishedAt": "2026-11-14T00:00:00Z", "createdAt": "2026-11-14T00:00:00Z",
                       "isPrerelease": false, "isDraft": false, "description": ""})
            })
            .collect();
        let releases = json!({"releases": {"pageInfo": {"hasNextPage": false, "endCursor": null},
                                           "nodes": nodes}});
        let mut data = serde_json::Map::new();
        for (i, _) in query.split("repository(").skip(1).enumerate() {
            data.insert(format!("r{i}"), releases.clone());
        }
        Ok(json!({ "data": data }))
    }
}

/// A scan whose lookup lists so many releases that its event would pass
/// the sync's cap on one message: the store gains no event, and the
/// report gives every release and says the held state was not written,
/// naming the event's size and the cap.
#[test]
fn thirty_an_event_past_the_cap_is_never_half_written() {
    let state = tempfile::tempdir().unwrap();
    let store = drive_store(state.path());
    let run = report(
        &github_reading(FAVORITES, &["boomdrivedev/sluice"]),
        Ok(REPOSITORY),
        github_alone(ManyReleases),
        &store,
        &MemoryNotes::default(),
        &at("2026-12-08T09:00:00Z"),
    );
    let sluice = dependency(&run, "pkg:github/boomdrivedev/sluice");
    assert_eq!(sluice.newer.as_ref().unwrap().len(), 900);
    assert!(run.held.read && !run.held.written);
    let reason = run.held.reason.as_deref().unwrap();
    assert!(reason.contains("past the cap of 900000 bytes"), "{reason}");
    assert!(reason.contains("v1.Scanned"), "{reason}");
    assert_eq!(
        store.read(REPOSITORY).unwrap(),
        (Held::default(), Version(0))
    );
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
        breaking: vec![],
        breaking_unread: vec![],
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
                    pin: Some("4.17.20".into()),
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
            place: Some("headwater_local".into()),
            drive: Some("local".into()),
            store: Some("headwater_local".into()),
            repository: Some(REPOSITORY.into()),
            read: true,
            written: false,
            reason: Some("Permission denied (os error 13)".into()),
        },
        acknowledgements: vec![],
        held_back: BTreeMap::new(),
        missing_files: BTreeMap::new(),
        release_advisories: BTreeMap::new(),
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

/// A scan with no drive named: the text names the drive `local`, the
/// store `headwater_local` and the repository the held state is kept for.
#[test]
fn thirty_five_the_text_names_the_drive_and_its_store() {
    let state = tempfile::tempdir().unwrap();
    let drive = open::drive(None, None).unwrap();
    let store = DriveStore::new(Some(state.path().to_path_buf()), drive, built(), None);
    let github = OneRelease::default();
    let text = render::text(&sluice_and_worktrunk(Ok(REPOSITORY), &github, &store));
    let said = "held state: drive local, store headwater_local, repository boomdrivedev/headwater";
    assert!(
        text.lines().any(|l| l == said),
        "{said} is not a line of:\n{text}"
    );
    let unnamed = render::text(&sluice_and_worktrunk(
        Err("the clone names no `origin`"),
        &OneRelease::default(),
        &store,
    ));
    for said in [
        "held state: drive local, store headwater_local, no repository",
        "held state not read: the clone names no `origin`",
    ] {
        assert!(
            unnamed.lines().any(|l| l == said),
            "{said} is not a line of:\n{unnamed}"
        );
    }
}

/// 4.17.21 of lodash, pinned at 4.17.20, was dismissed by Ada, and 18.3.1
/// skipped: the text gives under lodash that one release is left out,
/// that 4.17.21 was dismissed by Ada and when, and 18.3.1 marked skipped
/// beside the newer 19.0.0.
#[test]
fn thirty_five_the_text_gives_acknowledgements() {
    let (store, notes) = (Memory::default(), MemoryNotes::default());
    for (version, word, at_time) in [
        ("4.17.21", Word::Dismissed, "2026-12-08T08:00:00Z"),
        ("18.3.1", Word::Skipped, "2026-12-08T08:01:00Z"),
    ] {
        let given = Event::Acknowledged(Acknowledgement {
            repository: REPOSITORY.into(),
            identity: "pkg:npm/lodash".into(),
            version: version.into(),
            word,
            by: "Ada".into(),
            at: at_time.into(),
        });
        let (_, at_version) = store.read(REPOSITORY).unwrap();
        store.record(REPOSITORY, at_version, &given).unwrap();
    }
    let npm = NpmHost::failing(None);
    let run = report(
        &npm_favorites(),
        Ok(REPOSITORY),
        npm_alone(&npm, QuietOsv),
        &store,
        &notes,
        &at("2026-12-08T09:00:00Z"),
    );
    let text = render::text(&run);
    let lodash = under(&text, "pkg:npm/lodash");
    for said in [
        "1 release left out by acknowledgements",
        "4.17.21 dismissed by Ada at 2026-12-08T08:00:00Z",
    ] {
        assert!(
            lodash.lines().any(|l| l.trim() == said),
            "{said} is not a line of:\n{lodash}"
        );
    }
    assert!(
        lodash
            .lines()
            .any(|l| l.trim_start().starts_with("18.3.1") && l.ends_with("(skipped)")),
        "{lodash}"
    );
    assert!(!lodash.contains("/lodash/v/4.17.21"), "{lodash}");
}

/// lodash pinned at 4.17.20, npm listing 4.17.21 and 4.17.22, and
/// 4.17.21 dismissed: the run handed to the adapter offers a capture of
/// 4.17.22 and none of 4.17.21.
#[test]
fn twenty_one_a_capture_offers_no_dismissed_release() {
    let reading = npm_favorites();
    let release = |version: &str| Listed {
        tag: version.into(),
        version: version.into(),
        date: Some("2026-12-01T00:00:00Z".into()),
        link: format!("https://www.npmjs.com/package/lodash/v/{version}"),
        prerelease: Some(false),
        withdrawn: false,
        notes: None,
        upstream_facts: BTreeMap::new(),
        breaking: vec![],
        breaking_unread: vec![],
    };
    let answers = BTreeMap::from([(
        Identity::parse("pkg:npm/lodash").unwrap(),
        vec![Answered {
            lookup: "npm".into(),
            notes_lookup: None,
            listing: Listing::Listed(vec![release("4.17.21"), release("4.17.22")]),
            asked_at: "2026-12-08T09:00:00Z".into(),
            held: None,
        }],
    )]);
    let run = RunAccount {
        acknowledgements: vec![Acknowledgement {
            repository: REPOSITORY.into(),
            identity: "pkg:npm/lodash".into(),
            version: "4.17.21".into(),
            word: Word::Dismissed,
            by: "Ada".into(),
            at: "2026-12-08T08:00:00Z".into(),
        }],
        ..RunAccount::default()
    };
    let report = derive(
        &reading,
        &answers,
        &BTreeMap::new(),
        &run,
        &at("2026-12-08T09:00:00Z"),
    );
    let keys: Vec<String> = headwater_boomdrive::run(&[RepositoryReport {
        repository: REPOSITORY.into(),
        report,
    }])
    .captures
    .iter()
    .map(|c| c.offer.key.as_str().to_string())
    .collect();
    assert!(
        keys.iter().any(|k| k.ends_with("lodash/4.17.22")),
        "{keys:?}"
    );
    assert!(!keys.iter().any(|k| k.contains("4.17.21")), "{keys:?}");
}

/// Two capture runs an hour apart, through one held state: the second
/// asks no release lookup, and offers the same keys as the first.
#[test]
fn s6_a_capture_an_hour_later_asks_nothing_and_offers_the_same_keys() {
    let store = Memory::default();
    let notes = MemoryNotes::default();
    let reading = github_reading(FAVORITES, &["boomdrivedev/sluice", "max-sixty/worktrunk"]);
    let keys = |report: &Report| -> Vec<String> {
        headwater_boomdrive::run(&[RepositoryReport {
            repository: REPOSITORY.into(),
            report: report.clone(),
        }])
        .captures
        .iter()
        .map(|c| c.offer.key.as_str().to_string())
        .collect()
    };
    let github = OneRelease::default();
    let first = report(
        &reading,
        Ok(REPOSITORY),
        github_alone(&github),
        &store,
        &notes,
        &at("2026-12-08T09:00:00Z"),
    );
    assert_eq!(github.asked.borrow().len(), 2);
    let later = report(
        &reading,
        Ok(REPOSITORY),
        github_alone(NoGitHub),
        &store,
        &notes,
        &at("2026-12-08T10:00:00Z"),
    );
    assert_eq!(keys(&first).len(), 2);
    assert_eq!(keys(&later), keys(&first));
}

/// Two capture runs a minute apart, sluice pinned at 0.97.2 on timber's
/// `stable`, which moved from 0.97.2 to 0.97.5 between them: the first
/// offers no sluice, and the second offers 0.97.5 and asks no release
/// lookup but timber.
#[test]
fn timber_at_once_capture_offers_a_channel_moved_within_the_hour() {
    let mut reading = github_reading(
        FAMILY_ON_STABLE,
        &["boomdrivedev/sluice", "max-sixty/worktrunk"],
    );
    reading.deps.dependencies[0].declarations[0].pin = Pin::Known("0.97.2".into());
    let keys = |report: Report| -> Vec<String> {
        headwater_boomdrive::run(&[RepositoryReport {
            repository: REPOSITORY.into(),
            report,
        }])
        .captures
        .iter()
        .map(|c| c.offer.key.as_str().to_string())
        .collect()
    };
    let store = Memory::default();
    let worktrunk = "release/github/max-sixty/worktrunk/1.0.0";
    let first = timber_scan(
        &reading,
        &OneRelease::default(),
        &Stable::at("0.97.2"),
        &store,
        "2026-12-08T09:00:00Z",
    );
    assert_eq!(keys(first), vec![worktrunk]);
    let second = timber_scan(
        &reading,
        NoGitHub,
        &Stable::at("0.97.5"),
        &store,
        "2026-12-08T09:01:00Z",
    );
    assert_eq!(
        keys(second),
        vec!["release/github/boomdrivedev/sluice/0.97.5", worktrunk]
    );
}

/// The text says on the line of a dependency `[updates] ignore` names that
/// the repository takes no update of it, and gives its releases under it
/// as it gives every other dependency's.
#[test]
fn takes_text_marks_an_ignored_package() {
    let reading = |config: &str| Reading {
        state: RepositoryState {
            path: PathBuf::from("/work/fixture"),
            commit: Some("4f2e9c1".into()),
            changes: false,
        },
        deps: Deps {
            dependencies: ["left-pad", "lodash"]
                .into_iter()
                .map(|name| Dependency {
                    identity: Identity::parse(&format!("pkg:npm/{name}")).unwrap(),
                    declarations: vec![declared(
                        &format!("package-lock.json#/packages/node_modules~1{name}"),
                        Pin::Known("1.2.0".into()),
                    )],
                })
                .collect(),
            unread: vec![],
        },
        config: Config::parse(config).unwrap(),
        descriptions: vec!["fixture".into()],
    };
    let listed = |version: &str| Listed {
        tag: format!("v{version}"),
        version: version.into(),
        date: Some("2026-11-14T00:00:00Z".into()),
        link: format!("https://example.invalid/v{version}"),
        prerelease: Some(false),
        withdrawn: false,
        notes: None,
        upstream_facts: Default::default(),
        breaking: vec![],
        breaking_unread: vec![],
    };
    let answers: BTreeMap<Identity, Vec<Answered>> = ["left-pad", "lodash"]
        .into_iter()
        .map(|name| {
            (
                Identity::parse(&format!("pkg:npm/{name}")).unwrap(),
                vec![Answered {
                    lookup: "npm".into(),
                    notes_lookup: None,
                    listing: Listing::Listed(vec![listed("1.2.0"), listed("1.3.0")]),
                    asked_at: "2026-12-08T10:00:00Z".into(),
                    held: None,
                }],
            )
        })
        .collect();
    let text = |config: &str| {
        render::text(&derive(
            &reading(config),
            &answers,
            &BTreeMap::new(),
            &RunAccount::default(),
            &options(),
        ))
    };
    let ignored = text("[updates]\nignore = [\"pkg:npm/left-pad\"]\n");
    let left_pad = under(&ignored, "pkg:npm/left-pad");
    let line = left_pad.lines().next().unwrap();
    assert!(
        line.ends_with("takes no update ([updates] ignore)"),
        "{left_pad}"
    );
    assert!(
        left_pad
            .lines()
            .skip(1)
            .any(|l| l.trim_start().starts_with("1.3.0 ")),
        "{left_pad}"
    );
    let lodash = under(&ignored, "pkg:npm/lodash");
    assert!(!lodash.contains("takes no update"), "{lodash}");
    let taken = text("");
    assert_eq!(
        under(&taken, "pkg:npm/left-pad")
            .lines()
            .skip(1)
            .collect::<Vec<_>>(),
        left_pad.lines().skip(1).collect::<Vec<_>>()
    );
    assert!(!taken.contains("takes no update"), "{taken}");
}

/// A checkout whose one dependency, a container image, no lookup knows,
/// its clone's `origin` naming `repository` on GitHub, or naming none.
fn image_checkout_of(dir: &Path, repository: Option<&str>) {
    tracked(dir, &[("Dockerfile", "FROM node:22.11.0\n")]);
    if let Some(repository) = repository {
        let origin = format!("https://github.com/{repository}");
        git_in(dir, &["remote", "add", "origin", &origin]);
    }
}

/// A capture run of the binary whose configuration names `repositories`,
/// with `home` as the asker's home: its lines, after the pack finds no
/// breach of them, and the completion's failures, each `what` with its
/// `why`.
fn capture_of(home: &Path, repositories: &[&Path]) -> (Vec<String>, Vec<(String, String)>) {
    capture_in(home, repositories, &[])
}

/// [`capture_of`], with each of `variables` in the run's environment.
fn capture_in(
    home: &Path,
    repositories: &[&Path],
    variables: &[(&str, &str)],
) -> (Vec<String>, Vec<(String, String)>) {
    let raw = tempfile::tempdir().unwrap();
    let config = home.join("capture.json");
    std::fs::write(&config, json!({"repositories": repositories}).to_string()).unwrap();
    let out = headwater_in(home)
        .args(["capture", "--raw-dir"])
        .arg(raw.path())
        .env("CAPTURE_CONFIG", &config)
        .envs(variables.iter().copied())
        .output()
        .unwrap();
    assert!(
        out.status.success(),
        "{}",
        String::from_utf8_lossy(&out.stderr)
    );
    let text = String::from_utf8(out.stdout).unwrap();
    let lines: Vec<&str> = text.lines().collect();
    let breaches = weir_pack::check_lines(&lines, weir_pack::RawPlace::Folder(raw.path()), true);
    assert!(breaches.is_empty(), "the pack found breaches: {breaches:?}");
    let weir_capture::Line::Done(done) = weir_capture::read_line(lines.last().unwrap()).unwrap()
    else {
        panic!("the last line is no completion");
    };
    let failed = done
        .failed
        .iter()
        .map(|f| (f.what.clone(), f.why.clone()))
        .collect();
    (lines.into_iter().map(str::to_string).collect(), failed)
}

/// The held state the run wrote for `repository` in the store of the drive
/// local under `home`.
fn held_version(home: &Path, repository: &str) -> Version {
    DriveStore::new(
        Some(home.join("state/headwater")),
        open::local(),
        built(),
        None,
    )
    .read(repository)
    .unwrap()
    .1
}

/// A run whose configuration names a checkout of `acme/web-app` and one of
/// `acme/infra` reads both, and writes the held state of each repository.
#[test]
fn takes_capture_reads_each_checkout_the_configuration_names() {
    let home = tempfile::tempdir().unwrap();
    let (web_app, infra) = (tempfile::tempdir().unwrap(), tempfile::tempdir().unwrap());
    image_checkout_of(web_app.path(), Some("acme/web-app"));
    image_checkout_of(infra.path(), Some("acme/infra"));
    let (_, failed) = capture_of(home.path(), &[web_app.path(), infra.path()]);
    assert!(
        failed
            .iter()
            .all(|(what, _)| what != &web_app.path().display().to_string()
                && what != &infra.path().display().to_string()),
        "{failed:?}"
    );
    assert_eq!(held_version(home.path(), "acme/web-app"), Version(1));
    assert_eq!(held_version(home.path(), "acme/infra"), Version(1));
}

/// A checkout whose clone has no `origin`, beside a checkout of
/// `acme/web-app`: the run reads `acme/web-app`, and its completion fails
/// the first checkout by its path, saying the clone names no `origin`.
#[test]
fn takes_capture_a_checkout_with_no_origin_fails_by_its_path() {
    let home = tempfile::tempdir().unwrap();
    let (unnamed, web_app) = (tempfile::tempdir().unwrap(), tempfile::tempdir().unwrap());
    image_checkout_of(unnamed.path(), None);
    image_checkout_of(web_app.path(), Some("acme/web-app"));
    let (_, failed) = capture_of(home.path(), &[unnamed.path(), web_app.path()]);
    assert_eq!(
        failed[0],
        (
            unnamed.path().display().to_string(),
            "the clone names no `origin`".to_string()
        )
    );
    assert_eq!(held_version(home.path(), "acme/web-app"), Version(1));
}

/// Two checkouts of `acme/web-app`: the run reads the first, and its
/// completion fails the second by its path, saying it is a second
/// checkout of `acme/web-app`.
#[test]
fn takes_capture_a_second_checkout_of_one_repository_fails() {
    let home = tempfile::tempdir().unwrap();
    let (first, second) = (tempfile::tempdir().unwrap(), tempfile::tempdir().unwrap());
    image_checkout_of(first.path(), Some("acme/web-app"));
    image_checkout_of(second.path(), Some("acme/web-app"));
    let (_, failed) = capture_of(home.path(), &[first.path(), second.path()]);
    assert_eq!(failed[0].0, second.path().display().to_string());
    assert!(
        failed[0].1.starts_with("a second checkout of acme/web-app"),
        "{failed:?}"
    );
    assert!(
        failed
            .iter()
            .all(|(what, _)| what != &first.path().display().to_string()),
        "{failed:?}"
    );
    assert_eq!(held_version(home.path(), "acme/web-app"), Version(1));
}

/// timber, giving one answer to each question, or none, with why.
struct Answering(Result<Value, String>);

impl VersionsSource for Answering {
    fn versions(&self, _: &str, _: &str, _: &str) -> Result<Value, String> {
        self.0.clone()
    }
}

/// A line of 0.97.5's notes that says what broke.
const RENAMED: &str = "**queue**: Rename queue.toml to sluice.toml";

/// timber's answer about sluice: `stable` at 0.98.0, and 0.97.5, which no
/// channel held, holding a breaking change, with the notes `notes`.
fn broke_between(notes: &str) -> Value {
    let versions = [("0.97.5", notes), ("0.98.0", "## Fixes\n")];
    let answer = support::stable_of("sluice", &["0.98.0"], &versions);
    support::saying(answer, "0.97.5", json!({"answer": "ok", "value": true}))
}

/// timber's answer about sluice: `stable` at 0.98.0, of which timber could
/// not read whether it holds a breaking change.
fn head_unread() -> Value {
    let answer = support::stable_of("sluice", &["0.98.0"], &[("0.98.0", "## Fixes\n")]);
    let unread = support::unreadable("the word on sluice 0.98.0", "the store did not answer");
    support::saying(answer, "0.98.0", unread)
}

/// sluice, on `stable`, pinned at `pin`.
fn sluice_pinned_at(pin: &str) -> Reading {
    let mut reading = github_reading(FAMILY_ON_STABLE, &["boomdrivedev/sluice"]);
    reading.deps.dependencies[0].declarations[0].pin = Pin::Known(pin.into());
    reading
}

/// The scan at `at_time` of sluice pinned at `pin`, where timber gives
/// `answer`, its held state in `store` and its notes in `notes`.
fn sluice_scan(
    pin: &str,
    answer: Result<Value, &str>,
    store: &dyn Store,
    notes: &dyn Notes,
    at_time: &str,
) -> Report {
    sluice_scan_of(REPOSITORY, pin, answer, store, notes, at_time)
}

/// The same scan, of the repository `repository`.
fn sluice_scan_of(
    repository: &str,
    pin: &str,
    answer: Result<Value, &str>,
    store: &dyn Store,
    notes: &dyn Notes,
    at_time: &str,
) -> Report {
    report(
        &sluice_pinned_at(pin),
        Ok(repository),
        Lookups {
            github: NoGitHub,
            timber: Answering(answer.map_err(str::to_string)),
            drive: on_d1(),
            run: Offline,
            http: Offline,
            python_index: None,
            osv: NoOsv,
        },
        store,
        notes,
        &at(at_time),
    )
}

/// The report's sluice, and its one newer release.
fn newer_sluice(run: &Report) -> (&DependencyReport, &headwater_core::report::ReleaseReport) {
    let sluice = dependency(run, "pkg:github/boomdrivedev/sluice");
    let [release] = sluice.newer.as_deref().unwrap() else {
        panic!("{:?}", sluice.newer)
    };
    (sluice, release)
}

/// timber answered of a breaking change, and in the next run nothing
/// answers: the kept answer's release is still a major one, with the line
/// from the notes that this host kept, until the pin is past the change.
#[test]
fn breaking_scan_stands_while_timber_does_not_answer() {
    let (store, notes) = (Memory::default(), MemoryNotes::default());
    let answer = broke_between(&format!("### Breaking changes\n- {RENAMED}\n"));
    let scanned = |pin, answer, at_time| sluice_scan(pin, answer, &store, &notes, at_time);
    let first = scanned("0.97.2", Ok(answer), "2026-12-08T09:00:00Z");
    assert_eq!(newer_sluice(&first).0.status, Status::Read);
    let second = scanned("0.97.2", Err("no answer"), "2026-12-08T09:01:00Z");
    assert!(matches!(
        newer_sluice(&second).0.status,
        Status::Unread { .. }
    ));
    for run in [&first, &second] {
        let (_, release) = newer_sluice(run);
        assert_eq!(
            (release.version.as_str(), release.level.as_str()),
            ("0.98.0", "major")
        );
        assert_eq!(release.breaking_changes.len(), 1);
        assert_eq!(release.breaking_changes[0].version, "0.97.5");
        assert_eq!(release.breaking_changes[0].lines, vec![RENAMED]);
    }
    let past = scanned("0.97.5", Err("no answer"), "2026-12-08T09:02:00Z");
    let (_, release) = newer_sluice(&past);
    assert_eq!(release.level.as_str(), "minor");
    assert_eq!(release.breaking_changes, vec![]);
}

#[test]
fn breaking_scan_on_a_second_host_says_it_keeps_no_notes() {
    let store = Memory::default();
    let answer = broke_between(&format!("### Breaking changes\n- {RENAMED}\n"));
    let scanned =
        |answer, at_time| sluice_scan("0.97.2", answer, &store, &MemoryNotes::default(), at_time);
    scanned(Ok(answer), "2026-12-08T09:00:00Z");
    let elsewhere = scanned(Err("no answer"), "2026-12-08T09:01:00Z");
    let (_, release) = newer_sluice(&elsewhere);
    assert_eq!(release.level.as_str(), "major");
    let change = &release.breaking_changes[0];
    assert_eq!(change.lines, Vec::<String>::new());
    assert_eq!(change.unread.as_deref(), Some(NONE_KEPT));
}

/// The text of a scan of sluice pinned at 0.97.2, where 0.97.5 broke with
/// `notes`.
fn text_of_a_break(notes: &str) -> String {
    render::text(&sluice_scan(
        "0.97.2",
        Ok(broke_between(notes)),
        &Memory::default(),
        &MemoryNotes::default(),
        "2026-12-08T09:00:00Z",
    ))
}

/// Each line under its release, before that release's own notes.
#[test]
fn breaking_text_gives_each_line() {
    let text = text_of_a_break(&format!(
        "### Breaking changes\n- {RENAMED}\n- Drop --all\n"
    ));
    let lines: Vec<&str> = text.lines().map(str::trim).collect();
    let first = lines
        .iter()
        .position(|l| *l == format!("breaking change in 0.97.5: {RENAMED}"))
        .unwrap_or_else(|| panic!("{text}"));
    assert_eq!(lines[first + 1], "breaking change in 0.97.5: Drop --all");
    assert!(lines[first - 1].contains("0.98.0"), "{text}");
    assert!(lines[first - 1].contains("major"), "{text}");
    let notes = lines.iter().position(|l| l.contains("## Fixes")).unwrap();
    assert!(notes > first + 1, "{text}");
}

#[test]
fn breaking_text_says_where_notes_name_none() {
    let text = text_of_a_break("## Fixes\n");
    let said = "breaking change in 0.97.5: its notes do not say what";
    assert!(text.lines().any(|l| l.trim() == said), "{text}");
}

/// timber cannot read of the new head: sluice is unread at each run with
/// the reason, the last answer stands, and the failure is one event however
/// many runs it lasts.
#[test]
fn breaking_unread_scan_keeps_the_last_answer_and_one_event() {
    let (store, notes) = (Memory::default(), MemoryNotes::default());
    let before = support::stable_of("sluice", &["0.97.5"], &[("0.97.5", "## Fixes\n")]);
    sluice_scan("0.97.2", Ok(before), &store, &notes, "2026-12-08T09:00:00Z");
    for at_time in ["2026-12-08T09:01:00Z", "2026-12-08T09:02:00Z"] {
        let run = sluice_scan("0.97.2", Ok(head_unread()), &store, &notes, at_time);
        let (sluice, release) = newer_sluice(&run);
        let Status::Unread { reason } = &sluice.status else {
            panic!("sluice is read: {sluice:?}")
        };
        for word in ["0.98.0 is not offered", "the store did not answer"] {
            assert!(reason.contains(word), "{reason}");
        }
        assert_eq!(release.version, "0.97.5");
        assert_eq!(store.events(REPOSITORY).len(), 2);
    }
}

#[test]
fn breaking_unread_capture_fails_the_package() {
    let store = Memory::default();
    for at_time in ["2026-12-08T09:00:00Z", "2026-12-08T09:01:00Z"] {
        let notes = MemoryNotes::default();
        let run = headwater_boomdrive::run(&[RepositoryReport {
            repository: REPOSITORY.into(),
            report: sluice_scan("0.97.2", Ok(head_unread()), &store, &notes, at_time),
        }]);
        assert_eq!(run.captures, vec![]);
        let [failed] = run.failed.as_slice() else {
            panic!("{:?}", run.failed)
        };
        assert_eq!(failed.what, "pkg:github/boomdrivedev/sluice");
        for word in [
            REPOSITORY,
            "0.98.0 is not offered",
            "the store did not answer",
        ] {
            assert!(failed.why.contains(word), "{}", failed.why);
        }
    }
}

/// A checkout of `repository` whose flake pins sluice at 0.97.2, on
/// timber's `stable`.
fn sluice_checkout_of(repository: &str) -> tempfile::TempDir {
    let dir = tempfile::tempdir().unwrap();
    let lock = r#"{"nodes": {
      "sluice": {"original": {"type": "github", "owner": "boomdrivedev", "repo": "sluice", "ref": "v0.97.2"}},
      "root": {"inputs": {"sluice": "sluice"}}}, "root": "root", "version": 7}"#;
    checkout(dir.path(), lock, Some(CONFIG));
    let origin = format!("https://github.com/{repository}");
    git_in(dir.path(), &["remote", "add", "origin", &origin]);
    dir
}

/// timber's answer about sluice, `stable` at `head`.
fn stable_at(head: &str) -> Value {
    support::stable_of("sluice", &[head], &[(head, "## Fixes\n")])
}

/// timber's answer that its copy does not hold the event 4190.
fn event_not_held() -> Value {
    support::unreadable(
        "event 4190 of the store timber_d1",
        "this computer does not hold it yet: its copy holds events up to 4189. Ask again later.",
    )
}

/// A capture's lines and failures over `checkouts` in the drive `d1`, run
/// by the event 4190 where `triggered`.
fn triggered_capture(
    home: &Path,
    checkouts: &[&Path],
    triggered: bool,
) -> (Vec<String>, Vec<(String, String)>) {
    let variables = [("HEADWATER_DRIVE", "d1"), ("CAPTURE_TRIGGER", "4190")];
    let variables = if triggered {
        &variables[..]
    } else {
        &variables[..1]
    };
    capture_in(home, checkouts, variables)
}

/// Waits until a run started now is asked in a later second than any before
/// it, since the held state orders answers by the second they were asked in.
fn a_second_later() {
    std::thread::sleep(std::time::Duration::from_secs(1));
}

/// Whether one of a capture's lines offers sluice's `version`.
fn offers_sluice(lines: &[String], version: &str) -> bool {
    let key = format!("release/github/boomdrivedev/sluice/{version}");
    lines.iter().any(|line| {
        matches!(weir_capture::read_line(line), Ok(weir_capture::Line::Offer(offer)) if offer.key.as_str() == key)
    })
}

#[test]
fn trigger_capture_names_the_event_for_each_checkout() {
    let home = tempfile::tempdir().unwrap();
    let (web_app, infra) = (
        sluice_checkout_of("acme/web-app"),
        sluice_checkout_of("acme/infra"),
    );
    let questions = support::serve(&home.path().join("state"), stable_at("0.97.5"));
    triggered_capture(home.path(), &[web_app.path(), infra.path()], true);
    let asked: Vec<Value> = questions.try_iter().collect();
    assert_eq!(asked.len(), 2);
    for question in asked {
        assert_eq!(
            (&question["drive"], &question["event"]),
            (&json!("d1"), &json!(4190))
        );
    }
}

/// `stable` is at 0.97.5, then the event 4190 moves it to 0.98.0: the run
/// that the event triggered offers 0.98.0.
#[test]
fn trigger_capture_offers_the_move_that_timber_holds() {
    let home = tempfile::tempdir().unwrap();
    let web_app = sluice_checkout_of("acme/web-app");
    for (head, triggered) in [("0.97.5", false), ("0.98.0", true)] {
        let _questions = support::serve(&home.path().join("state"), stable_at(head));
        let (lines, failed) = triggered_capture(home.path(), &[web_app.path()], triggered);
        assert!(offers_sluice(&lines, head), "{lines:?}");
        assert_eq!(failed, vec![]);
        a_second_later();
    }
}

/// Holds that `failed` names sluice once for each of `repositories`, with
/// timber's words of the event.
fn fails_sluice(failed: &[(String, String)], repositories: &[&str]) {
    assert_eq!(failed.len(), repositories.len(), "{failed:?}");
    for ((what, why), repository) in failed.iter().zip(repositories) {
        assert_eq!(what, "pkg:github/boomdrivedev/sluice");
        assert!(why.starts_with(&format!("{repository}: timber: ")), "{why}");
        assert!(why.contains("event 4190 of the store timber_d1"), "{why}");
    }
}

#[test]
fn trigger_capture_with_nothing_kept_still_fails_the_package() {
    let home = tempfile::tempdir().unwrap();
    let web_app = sluice_checkout_of("acme/web-app");
    let _questions = support::serve(&home.path().join("state"), event_not_held());
    let (lines, failed) = triggered_capture(home.path(), &[web_app.path()], true);
    assert_eq!(lines.len(), 1, "{lines:?}");
    fails_sluice(&failed, &["acme/web-app"]);
}

/// Two checkouts whose sluice is kept at 0.97.5, and an event that timber
/// does not hold: timber is asked once, and each checkout's sluice fails
/// and is offered as before.
#[test]
fn trigger_capture_fails_each_package_and_keeps_its_offers() {
    let home = tempfile::tempdir().unwrap();
    let (web_app, infra) = (
        sluice_checkout_of("acme/web-app"),
        sluice_checkout_of("acme/infra"),
    );
    let checkouts = [web_app.path(), infra.path()];
    let _before = support::serve(&home.path().join("state"), stable_at("0.97.5"));
    triggered_capture(home.path(), &checkouts, false);
    a_second_later();
    let questions = support::serve(&home.path().join("state"), event_not_held());
    let (lines, failed) = triggered_capture(home.path(), &checkouts, true);
    assert_eq!(questions.try_iter().count(), 1);
    assert!(offers_sluice(&lines, "0.97.5"), "{lines:?}");
    fails_sluice(&failed, &["acme/web-app", "acme/infra"]);
}

#[test]
fn trigger_capture_refuses_a_value_that_is_no_number() {
    let home = tempfile::tempdir().unwrap();
    let web_app = sluice_checkout_of("acme/web-app");
    let questions = support::serve(&home.path().join("state"), stable_at("0.97.5"));
    for value in ["soon", "0", "-1", "+7", "9007199254740992"] {
        let out = headwater_in(home.path())
            .args(["capture", "--raw-dir"])
            .arg(home.path().join("raw"))
            .arg("--repo")
            .arg(web_app.path())
            .env("CAPTURE_TRIGGER", value)
            .output()
            .unwrap();
        assert!(!out.status.success(), "{value}");
        assert!(out.stdout.is_empty(), "{value}");
        let said = String::from_utf8_lossy(&out.stderr);
        assert!(said.contains("CAPTURE_TRIGGER"), "{said}");
        assert!(said.contains(value), "{said}");
    }
    assert_eq!(questions.try_iter().count(), 0);
    assert!(!home.path().join("state/headwater").exists());
}

#[test]
fn trigger_scan_names_no_event() {
    let home = tempfile::tempdir().unwrap();
    let web_app = sluice_checkout_of("acme/web-app");
    let questions = support::serve(&home.path().join("state"), stable_at("0.97.5"));
    let out = headwater_in(home.path())
        .args(["scan", "--drive", "d1", "--repo"])
        .arg(web_app.path())
        .env("CAPTURE_TRIGGER", "4190")
        .output()
        .unwrap();
    assert!(out.status.success());
    let asked: Vec<Value> = questions.try_iter().collect();
    assert_eq!(asked.len(), 1);
    assert_eq!(asked[0].get("event"), None);
}

/// The scan of `repository` at `at_time`, sluice pinned at 0.97.2, where
/// timber cannot read 0.98.0, `stable`'s head.
fn held_back_scan(repository: &str, store: &dyn Store, at_time: &str) -> Report {
    let notes = MemoryNotes::default();
    sluice_scan_of(
        repository,
        "0.97.2",
        Ok(head_unread()),
        store,
        &notes,
        at_time,
    )
}

/// Since when the report's sluice is held back.
fn first_unread(run: &Report) -> &str {
    let sluice = dependency(run, "pkg:github/boomdrivedev/sluice");
    &sluice.held_back.as_ref().unwrap().first_unread_at
}

#[test]
fn held_back_scan_counts_from_the_first_run_of_the_drive() {
    let store = Memory::default();
    let nine = held_back_scan("acme/infra", &store, "2026-12-08T09:00:00Z");
    assert_eq!(first_unread(&nine), "2026-12-08T09:00:00Z");
    let fifteen = held_back_scan("acme/web-app", &store, "2026-12-08T15:00:00Z");
    assert_eq!(first_unread(&fifteen), "2026-12-08T09:00:00Z");
}

/// A store that cannot be read.
struct Unreadable;

impl Store for Unreadable {
    fn place(&self) -> Place {
        Memory::default().place()
    }
    fn read(&self, _: &str) -> Result<(Held, Version), String> {
        Err("no such store".into())
    }
    fn record(&self, _: &str, _: Version, _: &Event) -> Result<(), WriteError> {
        Err(WriteError::Failed("no such store".into()))
    }
    fn unread_versions(&self, _: &str, _: &str) -> Result<UnreadVersions, String> {
        Err("no such store".into())
    }
}

#[test]
fn held_back_scan_with_no_store_counts_from_now() {
    let run = held_back_scan("acme/web-app", &Unreadable, "2026-12-08T15:00:00Z");
    assert_eq!(first_unread(&run), "2026-12-08T15:00:00Z");
}

#[test]
fn held_back_scan_json_gives_it() {
    let store = Memory::default();
    let run = held_back_scan("acme/web-app", &store, "2026-12-08T09:00:00Z");
    let json = serde_json::to_value(&run).unwrap();
    let held = &json["tiers"][0]["dependencies"][0]["held_back"];
    assert_eq!(held["release"]["version"], "0.98.0");
    assert_eq!(held["release"]["level"], "undecided");
    assert_eq!(held["lookup"], "timber");
    assert_eq!(held["first_unread_at"], "2026-12-08T09:00:00Z");
    let [unread] = held["unread"].as_array().unwrap().as_slice() else {
        panic!("{held}")
    };
    assert_eq!(unread["version"], "0.98.0");
    let why = unread["reason"].as_str().unwrap();
    assert!(why.contains("the store did not answer"), "{why}");
}

/// timber's answer about sluice: `stable` at 0.98.0, which holds no
/// breaking change.
fn head_read() -> Value {
    let answer = support::stable_of("sluice", &["0.98.0"], &[("0.98.0", "## Fixes\n")]);
    support::saying(answer, "0.98.0", json!({"answer": "ok", "value": false}))
}

/// What a capture at `at_time` offers of `repository`, sluice pinned at
/// 0.97.2, where timber gives `answer`: each key with its level; and each
/// package that it fails.
fn held_back_run(
    repository: &str,
    answer: Value,
    store: &dyn Store,
    at_time: &str,
) -> (Vec<(String, String)>, Vec<String>) {
    let notes = MemoryNotes::default();
    let run = headwater_boomdrive::run(&[RepositoryReport {
        repository: repository.into(),
        report: sluice_scan_of(repository, "0.97.2", Ok(answer), store, &notes, at_time),
    }]);
    let offered = run
        .captures
        .iter()
        .map(|c| {
            let level = c.offer.facts.to_json()["level"]
                .as_str()
                .unwrap()
                .to_string();
            (c.offer.key.as_str().to_string(), level)
        })
        .collect();
    (offered, run.failed.into_iter().map(|f| f.what).collect())
}

const SLUICE_0_98: &str = "release/github/boomdrivedev/sluice/0.98.0";

/// The offer of 0.98.0 as an ordinary release, a minor, and as one held
/// back.
fn ordinary() -> Vec<(String, String)> {
    vec![(SLUICE_0_98.into(), "minor".into())]
}

fn held_back_offer() -> Vec<(String, String)> {
    vec![(format!("{SLUICE_0_98}/held-back"), "undecided".into())]
}

#[test]
fn held_back_run_says_nothing_of_a_read_that_failed_once() {
    let store = Memory::default();
    let run = |answer, at_time| held_back_run("acme/web-app", answer, &store, at_time);
    let failed = vec!["pkg:github/boomdrivedev/sluice".to_string()];
    assert_eq!(run(head_unread(), "2026-12-08T09:00:00Z"), (vec![], failed));
    assert_eq!(
        run(head_read(), "2026-12-08T10:00:00Z"),
        (ordinary(), vec![])
    );
}

/// The first run that could not read it was another repository's: a minute
/// short of a day after it says nothing, and a day after it offers it.
#[test]
fn held_back_run_offers_it_a_day_after_another_repositorys_run() {
    let store = Memory::default();
    let run = |repository, at_time| held_back_run(repository, head_unread(), &store, at_time).0;
    assert_eq!(run("acme/infra", "2026-12-08T09:00:00Z"), vec![]);
    assert_eq!(run("acme/web-app", "2026-12-09T08:59:00Z"), vec![]);
    assert_eq!(
        run("acme/web-app", "2026-12-09T09:00:00Z"),
        held_back_offer()
    );
}

#[test]
fn held_back_run_offers_the_ordinary_capture_once_read() {
    let store = Memory::default();
    let run = |answer, at_time| held_back_run("acme/web-app", answer, &store, at_time).0;
    assert_eq!(run(head_unread(), "2026-12-08T09:00:00Z"), vec![]);
    assert_eq!(
        run(head_unread(), "2026-12-09T09:00:00Z"),
        held_back_offer()
    );
    assert_eq!(run(head_read(), "2026-12-09T10:00:00Z"), ordinary());
}

/// Offered or not, the package fails each run while the version cannot be
/// read, so that its source runs again.
#[test]
fn held_back_run_still_fails_the_package() {
    let store = Memory::default();
    for at_time in [
        "2026-12-08T09:00:00Z",
        "2026-12-09T09:00:00Z",
        "2026-12-10T09:00:00Z",
    ] {
        let (_, failed) = held_back_run("acme/web-app", head_unread(), &store, at_time);
        assert_eq!(failed, ["pkg:github/boomdrivedev/sluice"], "{at_time}");
    }
}

/// The addresses of cli's files at `v<version>`, for two systems.
fn cli_files(version: &str) -> [String; 2] {
    ["aarch64-darwin", "x86_64-linux"].map(|system| {
        format!("https://github.com/acme/cli/releases/download/v{version}/cli-{system}.tar.gz")
    })
}

/// Servers that answer each file of cli 1.3.0 with the status beside it, in
/// the order of [`cli_files`], and fail the test that asks for another; and
/// each address asked.
struct Files {
    statuses: [u16; 2],
    asked: Mutex<Vec<String>>,
}

impl Files {
    fn answering(statuses: [u16; 2]) -> Files {
        Files {
            statuses,
            asked: Mutex::default(),
        }
    }

    fn asked(&self) -> Vec<String> {
        let mut asked = self.asked.lock().unwrap().clone();
        asked.sort();
        asked
    }
}

impl Http for Files {
    fn get(&self, url: &str, _: &[(&str, &str)]) -> Result<Answer, String> {
        panic!("the body of {url} was asked for")
    }
    fn status(&self, url: &str) -> Result<u16, String> {
        self.asked.lock().unwrap().push(url.to_string());
        let n = cli_files("1.3.0").iter().position(|file| file == url);
        Ok(self.statuses[n.unwrap_or_else(|| panic!("{url} was asked for"))])
    }
}

const CLI_ON_STABLE: &str =
    "[[timber]]\nidentities = [\"pkg:github/acme/cli\"]\nchannel = \"stable\"\n";

/// Two minutes after `stable` moved to cli 1.3.0, and an hour after.
const MINUTES_AFTER: &str = "2026-11-18T11:08:41Z";
const AN_HOUR_AFTER: &str = "2026-11-18T12:06:41Z";

/// The scan at `at_time` of a flake that takes cli's files for two systems
/// at `v1.2.3`, under `binding`, where timber's `stable` moved to 1.3.0 and
/// GitHub lists no release.
fn cli_scan(binding: &str, http: &Files, store: &dyn Store, at_time: &str) -> Report {
    let [darwin, linux] = cli_files("1.2.3")
        .map(|url| json!({"flake": false, "original": {"type": "tarball", "url": url}}));
    let lock = json!({
        "nodes": {
            "cli-aarch64-darwin": darwin,
            "cli-x86_64-linux": linux,
            "root": {"inputs": {
                "cli-aarch64-darwin": "cli-aarch64-darwin",
                "cli-x86_64-linux": "cli-x86_64-linux"
            }}
        },
        "root": "root",
        "version": 7
    })
    .to_string();
    let files = headwater_core::Files::inline([("flake.lock", lock.as_str())]);
    let mut reading = github_reading(binding, &[]);
    reading.deps = headwater_core::flake::read(&files).unwrap();
    let mut answer = support::stable_of(
        "cli",
        &["1.2.3", "1.3.0"],
        &[("1.2.3", ""), ("1.3.0", "- a fix\n")],
    );
    answer["value"]["repositories"][0]["repository"]["owner"] = json!("acme");
    report(
        &reading,
        Ok("acme/web-app"),
        Lookups {
            github: NoReleases,
            timber: Answering(Ok(answer)),
            drive: on_d1(),
            run: Offline,
            http,
            python_index: None,
            osv: NoOsv,
        },
        store,
        &MemoryNotes::default(),
        &at(at_time),
    )
}

/// The missing files of the one newer release of cli, each with its reason.
fn missing_of(run: &Report) -> Vec<(String, String)> {
    let newer = dependency(run, "pkg:github/acme/cli").newer.as_deref();
    let Some([release]) = newer else {
        panic!("{newer:?}")
    };
    assert_eq!(release.version, "1.3.0");
    release
        .missing_files
        .iter()
        .map(|file| (file.address.clone(), file.reason.clone()))
        .collect()
}

#[test]
fn missing_files_scan_names_one_of_two() {
    let http = Files::answering([404, 200]);
    let run = cli_scan(CLI_ON_STABLE, &http, &Memory::default(), MINUTES_AFTER);
    let [darwin, _] = cli_files("1.3.0");
    assert_eq!(missing_of(&run), [(darwin, "HTTP 404".to_string())]);
    assert_eq!(http.asked(), cli_files("1.3.0"));
}

#[test]
fn missing_files_scan_names_one_not_known() {
    let http = Files::answering([503, 200]);
    let run = cli_scan(CLI_ON_STABLE, &http, &Memory::default(), MINUTES_AFTER);
    let [darwin, _] = cli_files("1.3.0");
    assert_eq!(missing_of(&run), [(darwin, "HTTP 503".to_string())]);
}

#[test]
fn missing_files_scan_asks_for_none_after_the_hour() {
    let http = Files::answering([404, 404]);
    let run = cli_scan(CLI_ON_STABLE, &http, &Memory::default(), AN_HOUR_AFTER);
    assert_eq!(missing_of(&run), []);
    assert!(http.asked().is_empty());
}

#[test]
fn missing_files_scan_asks_for_none_with_no_channel() {
    let http = Files::answering([404, 404]);
    let run = cli_scan("", &http, &Memory::default(), MINUTES_AFTER);
    let cli = dependency(&run, "pkg:github/acme/cli");
    assert_eq!(cli.pin.version.as_deref(), Some("1.2.3"));
    assert!(http.asked().is_empty());
}

#[test]
fn missing_files_text_gives_a_line_each() {
    let http = Files::answering([404, 503]);
    let run = cli_scan(CLI_ON_STABLE, &http, &Memory::default(), MINUTES_AFTER);
    let text = render::text(&run);
    let [darwin, linux] = cli_files("1.3.0");
    let lines = format!(
        "      not there yet: {darwin} (HTTP 404)\n      not there yet: {linux} (HTTP 503)\n"
    );
    assert!(
        under(&text, "pkg:github/acme/cli").contains(&lines),
        "{text}"
    );
}

/// Two runs of one checkout over one store, a minute apart.
#[test]
fn missing_files_run_offers_it_once_the_file_is_there() {
    let store = Memory::default();
    let offered = |statuses, at_time| {
        let http = Files::answering(statuses);
        let run = headwater_boomdrive::run(&[RepositoryReport {
            repository: "acme/web-app".into(),
            report: cli_scan(CLI_ON_STABLE, &http, &store, at_time),
        }]);
        let keys: Vec<String> = run
            .captures
            .iter()
            .map(|c| c.offer.key.as_str().to_string())
            .collect();
        let failed: Vec<String> = run.failed.into_iter().map(|f| f.what).collect();
        (keys, failed)
    };
    assert_eq!(
        offered([404, 200], "2026-11-18T11:07:41Z"),
        (vec![], vec!["pkg:github/acme/cli".to_string()])
    );
    assert_eq!(
        offered([200, 200], MINUTES_AFTER),
        (vec!["release/github/acme/cli/1.3.0".to_string()], vec![])
    );
}
