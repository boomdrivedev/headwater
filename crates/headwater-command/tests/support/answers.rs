//! What `headwater capture` prints, one file for each sort of its lines, made
//! by headwater's own code from made-up upstreams with no network. The
//! example `answers` writes the files into `answers/`, and the test `answers`
//! holds the folder to them, so that a tool which reads the lines tests its
//! reader on what headwater prints.
//!
//! A file holds the bytes of one line, its newline too. A refusal prints no
//! line and says why on standard error, so its file holds those words, and
//! its name the status that the command exited with.

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::process::Command;

use headwater_command::capture;
use headwater_command::scan::Lookups;
use headwater_core::notes::MemoryNotes;
use headwater_core::store::Memory;
use headwater_core::Options;
use headwater_lookups::github::GraphQl;
use headwater_lookups::osv::OsvApi;
use headwater_lookups::seams::{Answer, Http, Ran, Run};
use headwater_lookups::timber::VersionsSource;
use serde_json::{json, Value};
use weir_capture::{read_line, Line};

#[path = "mod.rs"]
#[allow(dead_code, reason = "this needs the program alone")]
mod support;

/// The folder of the kept files, at the root of the repository.
pub fn folder() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../../answers")
}

/// The run's time, and a day before it, when a run of the drive first could
/// not read vault's version.
const NOW: &str = "2026-12-09T09:00:00Z";
const DAY_AGO: &str = "2026-12-08T09:00:00Z";

/// The file of each capture that the run of [`incomplete`] offers, by its
/// key.
const OFFERS: [(&str, &str); 10] = [
    ("release/github/acme/app/0.97.5", "release"),
    ("release/github/acme/queue/1.5.0", "breaking"),
    ("release/github/acme/mail/1.1.0", "notes-unread"),
    ("release/github/acme/vault/2.4.0/held-back", "held-back"),
    ("release/npm/acme-csv/2.0.1", "advisory"),
    ("release/npm/acme-html/1.2.1", "advisory-left-open"),
    ("release/npm/acme-xml/3.1.1", "advisories-unread"),
    ("release/npm/acme-toml/0.4.1", "release-advisories-unread"),
    ("release/npm/acme-yaml/5.0.0", "no-notes"),
    ("release/npm/acme-logo/1.0.1", "offered-to-none"),
];

/// Each file by its path in [`folder`], with its bytes.
pub fn made() -> BTreeMap<String, Vec<u8>> {
    let mut files = BTreeMap::new();
    let mut keep = |name: &str, bytes: &[u8]| {
        let before = files.insert(format!("capture/{name}"), bytes.to_vec());
        assert!(before.is_none(), "two lines are of the sort {name}");
    };
    let printed = incomplete();
    for line in printed.split_inclusive('\n') {
        let name = match read_line(line).unwrap() {
            Line::Offer(offer) => {
                let key = offer.key.as_str();
                let named = OFFERS.iter().find(|(of, _)| *of == key);
                named.unwrap_or_else(|| panic!("{key} has no file")).1
            }
            Line::Done(_) => "incomplete",
            Line::Cursor(_) => panic!("headwater prints no cursor"),
        };
        keep(&format!("{name}.json"), line.as_bytes());
    }
    keep("complete.json", complete().as_bytes());
    let (status, words) = refused();
    keep(&format!("refused.exit-{status}.txt"), &words);
    assert_eq!(files.len(), OFFERS.len() + 3, "a sort was not printed");
    files
}

/// The lines of a run over a path that is no clone, `acme/web-app` and
/// `acme/infra`, a day after a run that could not read vault's version.
fn incomplete() -> String {
    let web_app = checkout(
        "acme/web-app",
        &[
            ("flake.lock", WEB_APP_LOCK),
            ("flake.nix", WEB_APP_FLAKE),
            ("package.json", PACKAGE_JSON),
            ("package-lock.json", PACKAGE_LOCK),
            (".config/headwater.toml", CONFIG),
        ],
    );
    let infra = checkout(
        "acme/infra",
        &[
            ("flake.lock", INFRA_LOCK),
            ("flake.nix", INFRA_FLAKE),
            (".config/headwater.toml", CONFIG),
        ],
    );
    let (store, notes) = (Memory::default(), MemoryNotes::default());
    let infra = infra.path().to_path_buf();
    printed(std::slice::from_ref(&infra), &store, &notes, DAY_AGO);
    let checkouts = ["/work/no-clone".into(), web_app.path().into(), infra];
    printed(&checkouts, &store, &notes, NOW)
}

/// The one line of a run over `acme/docs`, whose one pin is the newest.
fn complete() -> String {
    let docs = checkout(
        "acme/docs",
        &[
            (
                "flake.lock",
                r#"{"nodes": {
  "app": {"original": {"type": "github", "owner": "acme", "repo": "app", "ref": "v0.97.5"}},
  "root": {"inputs": {"app": "app"}}}, "root": "root", "version": 7}"#,
            ),
            (".config/headwater.toml", CONFIG),
        ],
    );
    let (store, notes) = (Memory::default(), MemoryNotes::default());
    let line = printed(&[docs.path().into()], &store, &notes, NOW);
    assert_eq!(line.lines().count(), 1, "{line}");
    line
}

/// The status and the words of a run whose event has no number.
fn refused() -> (i32, Vec<u8>) {
    let home = tempfile::tempdir().unwrap();
    let out = Command::new(support::program())
        .args(["capture", "--raw-dir", "raw"])
        .current_dir(home.path())
        .env("HOME", home.path())
        .env("CAPTURE_TRIGGER", "soon")
        .output()
        .unwrap();
    assert!(out.stdout.is_empty(), "a refused run printed a line");
    (out.status.code().unwrap(), out.stderr)
}

/// What a run over `checkouts` at `at` prints.
fn printed(checkouts: &[PathBuf], store: &Memory, notes: &MemoryNotes, at: &str) -> String {
    let lookups = || Lookups {
        github: &Upstreams,
        timber: &Upstreams,
        drive: Box::new(|_| Ok("d1".to_string())),
        run: &Upstreams,
        http: &Upstreams,
        python_index: None,
        osv: &Upstreams,
    };
    let options = Options {
        notes_bytes: None,
        asked_at: at.into(),
        headwater: "4b825dc642cb6eb9a060e54bf8d69288fbee4904".into(),
        disregard_acknowledgements: false,
    };
    let raw = tempfile::tempdir().unwrap();
    let mut out = Vec::new();
    capture::run(checkouts, lookups, store, notes, &options)
        .print(raw.path(), &mut out)
        .unwrap();
    String::from_utf8(out).unwrap()
}

/// A clone whose `origin` names `repository`, its git tracking `files`.
fn checkout(repository: &str, files: &[(&str, &str)]) -> tempfile::TempDir {
    let dir = tempfile::tempdir().unwrap();
    for (path, text) in files {
        let file = dir.path().join(path);
        std::fs::create_dir_all(file.parent().unwrap()).unwrap();
        std::fs::write(file, text).unwrap();
    }
    let origin = format!("https://github.com/{repository}");
    for args in [
        &["init", "-q"][..],
        &["add", "."],
        &["remote", "add", "origin", &origin],
    ] {
        let mut git = Command::new("git");
        let status = git.arg("-C").arg(dir.path()).args(args).status().unwrap();
        assert!(status.success(), "git {args:?}");
    }
    dir
}

const CONFIG: &str = r#"[tiers.tools]
prefixes = ["pkg:github/acme/"]
cadence = "1d"

[[timber]]
identities = ["pkg:github/acme/app", "pkg:github/acme/queue", "pkg:github/acme/mail", "pkg:github/acme/vault", "pkg:github/acme/cli"]
channel = "stable"

[updates]
ignore = ["pkg:npm/acme-logo"]
"#;

const WEB_APP_FLAKE: &str = r#"{
  inputs = {
    app.url = "github:acme/app/v0.97.2";
    queue.url = "github:acme/queue/v1.4.0";
    mail.url = "github:acme/mail/v1.0.0";
    vault.url = "github:acme/vault/v2.3.0";
    cli.url = "https://github.com/acme/cli/releases/download/v1.2.3/cli-x86_64-linux.tar.gz";
    fonts.url = "https://example.invalid/fonts.tar.gz";
  };
  outputs = _: { };
}
"#;

const WEB_APP_LOCK: &str = r#"{"nodes": {
  "app": {"original": {"type": "github", "owner": "acme", "repo": "app", "ref": "v0.97.2"}},
  "queue": {"original": {"type": "github", "owner": "acme", "repo": "queue", "ref": "v1.4.0"}},
  "mail": {"original": {"type": "github", "owner": "acme", "repo": "mail", "ref": "v1.0.0"}},
  "vault": {"original": {"type": "github", "owner": "acme", "repo": "vault", "ref": "v2.3.0"}},
  "cli": {"flake": false, "original": {"type": "tarball", "url": "https://github.com/acme/cli/releases/download/v1.2.3/cli-x86_64-linux.tar.gz"}},
  "fonts": {"original": {"type": "tarball", "url": "https://example.invalid/fonts.tar.gz"}},
  "root": {"inputs": {"app": "app", "queue": "queue", "mail": "mail", "vault": "vault", "cli": "cli", "fonts": "fonts"}}},
  "root": "root", "version": 7}"#;

const INFRA_FLAKE: &str = r#"{
  inputs = {
    app.url = "github:acme/app/v0.97.4";
    vault.url = "github:acme/vault/v2.3.0";
  };
  outputs = _: { };
}
"#;

const INFRA_LOCK: &str = r#"{"nodes": {
  "app": {"original": {"type": "github", "owner": "acme", "repo": "app", "ref": "v0.97.4"}},
  "vault": {"original": {"type": "github", "owner": "acme", "repo": "vault", "ref": "v2.3.0"}},
  "root": {"inputs": {"app": "app", "vault": "vault"}}}, "root": "root", "version": 7}"#;

const PACKAGE_JSON: &str = r#"{"dependencies": {
  "acme-csv": "^2.0.0", "acme-html": "^1.2.0", "acme-logo": "^1.0.0", "acme-toml": "^0.4.0",
  "acme-xml": "^3.1.0", "acme-yaml": "^4.1.0"}}"#;

const PACKAGE_LOCK: &str = r#"{"lockfileVersion": 3, "packages": {
  "node_modules/acme-csv": {"version": "2.0.0"},
  "node_modules/acme-html": {"version": "1.2.0"},
  "node_modules/acme-logo": {"version": "1.0.0"},
  "node_modules/acme-toml": {"version": "0.4.0"},
  "node_modules/acme-xml": {"version": "3.1.0"},
  "node_modules/acme-yaml": {"version": "4.1.0"}}}"#;

/// Every upstream that a run asks, made up.
struct Upstreams;

/// timber: the channel `stable` of each repository is at one version.
impl VersionsSource for Upstreams {
    fn versions(&self, drive: &str, owner: &str, name: &str) -> Result<Value, String> {
        let read = |value: Value| json!({"answer": "ok", "value": value});
        let unread = |what: &str, said: &str| json!({"answer": "unreadable", "unreadable": {"what": what, "said": said}});
        let day = "2026-12-08T08:00:00Z";
        let (version, moved_at, notes, breaking) = match name {
            "app" => (
                "0.97.5",
                day,
                read(json!("## Fixes\n\n- A long name is no longer cut.\n")),
                read(json!(false)),
            ),
            "queue" => (
                "1.5.0",
                day,
                read(json!(
                    "## Breaking changes\n\n- Rename queue.toml to jobs.toml\n\n## Moving a host\n\n- Move queue.toml to jobs.toml on each host.\n"
                )),
                read(json!(true)),
            ),
            "mail" => (
                "1.1.0",
                day,
                unread("the notes of mail 1.1.0", "the store did not answer"),
                read(json!(false)),
            ),
            "vault" => (
                "2.4.0",
                day,
                read(json!("## Fixes\n\n- A key is read once.\n")),
                unread("the word on vault 2.4.0", "the store did not answer"),
            ),
            // Five minutes before the run, so its file is asked for.
            "cli" => (
                "1.3.0",
                "2026-12-09T08:55:00Z",
                read(json!("## Fixes\n\n- A flag is read.\n")),
                read(json!(false)),
            ),
            _ => return Err(format!("no version of {owner}/{name} is made up")),
        };
        let index = format!("sha256:{version}");
        Ok(read(json!({"drive": drive, "repositories": [{
            "repository": {"owner": owner, "name": name}, "read": "source",
            "channels": [{"component": "repository", "channel": "stable",
                "head": read(json!({"version": version, "index": index, "moved_at": moved_at}))}],
            "versions": [{"component": "repository", "version": version, "index": index,
                "tag": format!("v{version}"), "moves": [{"channel": "stable", "moved_at": moved_at}],
                "notes": notes, "runs": read(json!([])), "breaking": breaking}]}]})))
    }
}

/// npm: each package has one version after its pin.
impl Run for Upstreams {
    fn run(&self, program: &str, args: &[&str], _: &Path, _: &[(&str, &str)]) -> Ran {
        let answer = match (program, args) {
            ("npm", ["--version"]) => json!("11.0.0"),
            ("npm", ["view", package, "time", "versions", "--json"]) => {
                let version = match *package {
                    "acme-csv" => "2.0.1",
                    "acme-html" => "1.2.1",
                    "acme-logo" => "1.0.1",
                    "acme-toml" => "0.4.1",
                    "acme-xml" => "3.1.1",
                    "acme-yaml" => "5.0.0",
                    _ => return Ran::NotFound,
                };
                json!({"versions": [version], "time": {version: "2026-12-07T10:00:00.000Z"}})
            }
            _ => return Ran::NotFound,
        };
        Ran::Ended {
            success: true,
            stdout: answer.to_string().into_bytes(),
            stderr: vec![],
        }
    }
}

/// The server of cli's file, which is not there yet.
impl Http for Upstreams {
    fn get(&self, url: &str, _: &[(&str, &str)]) -> Result<Answer, String> {
        Err(format!("no answer of {url} is made up"))
    }
    fn status(&self, _: &str) -> Result<u16, String> {
        Ok(404)
    }
}

/// OSV: two advisories name acme-csv's pin and one of them its release too, as
/// it does acme-html's pin and its release; one that names acme-xml's pin, and
/// acme-toml's release but not its pin, cannot be read.
impl OsvApi for &Upstreams {
    fn post(&self, _: &str, body: &Value) -> Result<Value, String> {
        let results: Vec<Value> = body["queries"]
            .as_array()
            .unwrap()
            .iter()
            .map(|query| {
                let package = query["package"]["purl"].as_str().unwrap();
                match (package, query["version"].as_str().unwrap()) {
                    ("pkg:npm/acme-csv", "2.0.0") => {
                        json!({"vulns": [{"id": FIXED}, {"id": OPEN}]})
                    }
                    ("pkg:npm/acme-csv", "2.0.1") | ("pkg:npm/acme-html", _) => {
                        json!({"vulns": [{"id": OPEN}]})
                    }
                    ("pkg:npm/acme-toml", "0.4.0") => json!({"vulns": [{"id": FIXED}]}),
                    ("pkg:npm/acme-xml", "3.1.0") | ("pkg:npm/acme-toml", "0.4.1") => {
                        json!({"vulns": [{"id": UNREAD}]})
                    }
                    _ => json!({}),
                }
            })
            .collect();
        Ok(json!({ "results": results }))
    }
    fn get(&self, path: &str) -> Result<Value, String> {
        match path.strip_prefix("/v1/vulns/") {
            Some(id @ (FIXED | OPEN)) => Ok(json!({"id": id, "summary": "A made-up weakness"})),
            _ => Err("HTTP 503".into()),
        }
    }
}

const FIXED: &str = "GHSA-2222-3333-4444";
const OPEN: &str = "GHSA-3333-4444-5555";
const UNREAD: &str = "GHSA-5555-6666-7777";

/// GitHub, which no package here is asked of.
impl GraphQl for &Upstreams {
    fn query(&self, _: &str) -> Result<Value, String> {
        Err("no answer of GitHub is made up".into())
    }
}
