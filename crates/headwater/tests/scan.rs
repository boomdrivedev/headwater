//! A scan from the command line's own code, over a checkout on disk and
//! recorded lookups: the binding gives each identity its lookup (51; C.3),
//! and the binary's capture of a repository no lookup is asked about.

use std::path::Path;
use std::process::Command;

use headwater::scan::{scan, Lookups};
use headwater_core::report::{DependencyReport, Status};
use headwater_core::{Options, Report};
use headwater_lookups::github::GraphQl;
use headwater_lookups::seams::{key, Recorded};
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
            run: &answers(),
            http: &answers(),
            python_index: None,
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
            run: &answers(),
            http: &answers(),
            python_index: None,
        },
        &options(),
    );
    assert_eq!(report.binding.release_lookups, vec!["github-releases"]);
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

/// timber that is never asked.
struct NoTimber;

impl StatusSource for NoTimber {
    fn status(&self, owner: &str, name: &str) -> Result<Value, String> {
        panic!("timber was asked of {owner}/{name}")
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

/// 51, 65, C.3: each identity is asked of its own ecosystem's package
/// manager where it runs, and deps.dev of none.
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
        },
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

/// 39, C.3: with no Go on the asker's path, deps.dev answers for a Go
/// module, and the Go lookup is asked about nothing.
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
        },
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

/// 51, 67: a binding of deps.dev alone asks deps.dev, and runs npm for no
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
        },
        &options(),
    );
    assert_eq!(asked_of(&report, "pkg:npm/react"), vec!["deps-dev"]);
    assert!(recorded.ran().is_empty());
    assert_eq!(report.binding.release_lookups, vec!["deps-dev"]);
}

/// 39, 68, C.3: a mise core tool is asked of mise and of GitHub's releases,
/// and a release both list carries each account.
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
        },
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

/// 51, C.3: an identity the binding names for timber, while timber is not
/// bound, is asked of its package manager, whose probe runs for it.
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
        },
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

/// 68, C.3: an npm and a PyPI identity whose declaration states an
/// upstream on GitHub are asked of GitHub's releases, the stated
/// repository named in the query and the identity in neither.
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
        },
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

/// 58: a container image is known to no lookup, and none is asked.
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
        },
        &options(),
    );
    assert_eq!(
        dependency(&report, "pkg:docker/library/node").status,
        Status::KnownToNoLookup
    );
    assert!(recorded.ran().is_empty() && recorded.asked().is_empty());
}
