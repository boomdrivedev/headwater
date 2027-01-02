//! The bump's run, its seam to git and the system shell, each test in a
//! scratch git repository of its own whose watch list pins acme-cli and
//! zod. Each plan is built by hand, its moves rewriting the watch list's
//! pins with `sed`, since the watch list spells no move of its own and no
//! test reaches the network.

use std::collections::BTreeMap;
use std::path::Path;
use std::process::Command;

use headwater_boomdrive::bump::{
    self, plan, run, take_in, End, Ended, Head, Params, Plan, Planned, Steps, Stopped, Verdict,
};
use headwater_core::config::DependencyChannel;
use headwater_core::release_files::FileAnswer;
use headwater_core::seams::{ComponentNotes, NotesAnswer};
use headwater_core::{read_repository, CommitType, Identity, Rules};

/// The time of each plan here.
const NOW: &str = "2026-12-24T09:02:00Z";

const WATCH: &str = ".config/headwater-watch.toml";

const WATCH_LIST: &str = r#"[[entry]]
name = "acme-cli"
purl = "pkg:npm/acme-cli"
pin = "1.2.0"

[[entry]]
name = "zod"
purl = "pkg:npm/zod"
pin = "3.22.0"
"#;

fn git(dir: &Path, args: &[&str]) -> String {
    let out = Command::new("git")
        .arg("-C")
        .arg(dir)
        .args(args)
        .output()
        .unwrap();
    assert!(
        out.status.success(),
        "git {args:?}: {}",
        String::from_utf8_lossy(&out.stderr)
    );
    String::from_utf8(out.stdout).unwrap()
}

/// A scratch repository with a committer of its own, signing nothing, and
/// no commit.
fn repository() -> tempfile::TempDir {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path();
    git(path, &["init", "-q"]);
    git(path, &["config", "user.name", "headwater's tests"]);
    git(path, &["config", "user.email", "tests@headwater.invalid"]);
    git(path, &["config", "commit.gpgsign", "false"]);
    dir
}

/// A scratch repository whose one commit holds the watch list.
fn checkout() -> tempfile::TempDir {
    let dir = repository();
    let path = dir.path();
    std::fs::create_dir_all(path.join(".config")).unwrap();
    std::fs::write(path.join(WATCH), WATCH_LIST).unwrap();
    git(path, &["add", WATCH]);
    git(path, &["commit", "-q", "-m", "chore: the watch list"]);
    dir
}

/// A move that rewrites the watch list's pin `from` to `to`.
fn pin_move(from: &str, to: &str) -> String {
    format!("sed 's/\"{from}\"/\"{to}\"/' {WATCH} > watch.new && mv watch.new {WATCH}")
}

fn planned(id: &str, pin: &str, version: &str, moves: Vec<String>) -> Planned {
    let identity = Identity::parse(id).unwrap();
    Planned {
        name: identity.name().to_string(),
        identity,
        pin: Some(pin.into()),
        version: version.into(),
        rules: Rules::Semver,
        steps: Steps::None,
        verdict: Verdict::Move(moves),
        files: vec![],
        commit: CommitType::Chore,
    }
}

fn ends(ended: &Ended) -> Vec<&End> {
    let Ended::Ran(outcomes) = ended else {
        panic!("the run was refused: {ended:?}");
    };
    outcomes.iter().map(|o| &o.end).collect()
}

/// The end of a dependency moved by `moves`, whose commit is what they made.
fn moved(moves: Vec<String>) -> End {
    End::Moved { moves, hook: None }
}

fn commits(dir: &Path) -> String {
    git(dir, &["rev-list", "--count", "HEAD"])
        .trim()
        .to_string()
}

fn tracked_changes(dir: &Path) -> String {
    git(dir, &["status", "--porcelain", "--untracked-files=no"])
}

/// A move that reaches its release is one commit of the watch list alone,
/// the untracked file it wrote left out.
#[test]
fn bump_run_commits_a_move_that_reaches_its_release() {
    let dir = checkout();
    let path = dir.path();
    let moves = vec![format!(
        "{} && mkdir -p cache && echo built > cache/acme && echo moved acme-cli",
        pin_move("1.2.0", "1.3.0")
    )];
    let plan = Plan {
        planned: vec![planned("pkg:npm/acme-cli", "1.2.0", "1.3.0", moves.clone())],
    };
    let mut out = Vec::new();
    let ended = run(&plan, path, &mut out);
    assert_eq!(ends(&ended), vec![&moved(moves.clone())]);
    assert!(String::from_utf8(out).unwrap().contains("moved acme-cli\n"));
    assert_eq!(commits(path), "2");
    assert_eq!(
        git(path, &["log", "-1", "--format=%s%n%n%b"]).trim_end(),
        format!(
            "chore(deps): bump acme-cli from 1.2.0 to 1.3.0\n\n{}",
            moves[0]
        )
    );
    assert_eq!(
        git(path, &["show", "--name-only", "--format=", "HEAD"]),
        format!("{WATCH}\n")
    );
    assert_eq!(tracked_changes(path), "");
    assert!(path.join("cache/acme").exists());
}

/// A move that edits the watch list and fails has its change restored, so
/// zod's commit after it holds zod's change alone.
#[test]
fn bump_run_a_failed_move_leaves_no_change_behind() {
    let dir = checkout();
    let path = dir.path();
    let failing = format!(
        "{} && echo 'npm ERR! network' >&2 && exit 1",
        pin_move("1.2.0", "1.3.0")
    );
    let plan = Plan {
        planned: vec![
            planned("pkg:npm/acme-cli", "1.2.0", "1.3.0", vec![failing.clone()]),
            planned(
                "pkg:npm/zod",
                "3.22.0",
                "3.23.8",
                vec![pin_move("3.22.0", "3.23.8")],
            ),
        ],
    };
    let mut out = Vec::new();
    let ended = run(&plan, path, &mut out);
    assert_eq!(
        ends(&ended),
        vec![
            &End::NotMoved(format!("{failing} exited 1")),
            &moved(vec![pin_move("3.22.0", "3.23.8")]),
        ]
    );
    assert!(String::from_utf8(out).unwrap().contains("npm ERR! network"));
    assert_eq!(
        std::fs::read_to_string(path.join(WATCH)).unwrap(),
        WATCH_LIST.replace("\"3.22.0\"", "\"3.23.8\"")
    );
    assert_eq!(commits(path), "2");
    assert_eq!(
        git(path, &["log", "-1", "--format=%s"]).trim(),
        "chore(deps): bump zod from 3.22.0 to 3.23.8"
    );
    let changed: Vec<String> = git(path, &["diff", "--unified=0", "HEAD~1", "HEAD"])
        .lines()
        .filter(|l| {
            (l.starts_with('-') || l.starts_with('+'))
                && !l.starts_with("---")
                && !l.starts_with("+++")
        })
        .map(str::to_string)
        .collect();
    assert_eq!(changed, vec!["-pin = \"3.22.0\"", "+pin = \"3.23.8\""]);
    assert_eq!(tracked_changes(path), "");
}

/// A move that exits 0 short of its release leaves its dependency not
/// moved, with no commit and no change.
#[test]
fn bump_run_a_move_short_of_its_release_is_not_moved() {
    let dir = checkout();
    let path = dir.path();
    let plan = Plan {
        planned: vec![planned(
            "pkg:npm/acme-cli",
            "1.2.0",
            "1.3.0",
            vec![pin_move("1.2.0", "1.2.5")],
        )],
    };
    let ended = run(&plan, path, &mut Vec::new());
    assert_eq!(
        ends(&ended),
        vec![&End::NotMoved("its pin 1.2.5 is short of 1.3.0".into())]
    );
    assert_eq!(commits(path), "1");
    assert_eq!(tracked_changes(path), "");
}

/// A move that exits 0 past its release, a major that no rule judged,
/// leaves its dependency not moved, with no commit and no change.
#[test]
fn judged_version_run_a_move_past_its_release_is_not_moved() {
    let dir = checkout();
    let path = dir.path();
    let plan = Plan {
        planned: vec![planned(
            "pkg:npm/acme-cli",
            "1.2.0",
            "1.3.0",
            vec![pin_move("1.2.0", "2.0.0")],
        )],
    };
    let ended = run(&plan, path, &mut Vec::new());
    assert_eq!(
        ends(&ended),
        vec![&End::NotMoved("its pin 2.0.0 past 1.3.0".into())]
    );
    assert_eq!(ended.exit(), 1);
    assert_eq!(commits(path), "1");
    assert_eq!(tracked_changes(path), "");
    assert_eq!(
        std::fs::read_to_string(path.join(WATCH)).unwrap(),
        WATCH_LIST
    );
}

/// The run that moves acme-cli to 1.3.0 in a scratch repository that
/// tracks `README.md` too and holds each of `hooks`, a git hook's name and
/// its script; and the lines that its report gives before the count.
fn run_with_hooks(hooks: &[(&str, &str)]) -> (tempfile::TempDir, Ended, Vec<String>) {
    use std::os::unix::fs::PermissionsExt;
    let dir = checkout();
    let path = dir.path();
    std::fs::write(path.join("README.md"), "# acme\n").unwrap();
    git(path, &["add", "README.md"]);
    git(path, &["commit", "-q", "-m", "docs: the readme"]);
    git(path, &["config", "core.hooksPath", ".git/hooks"]);
    std::fs::create_dir_all(path.join(".git/hooks")).unwrap();
    for (name, script) in hooks {
        let hook = path.join(".git/hooks").join(name);
        std::fs::write(&hook, format!("#!/bin/sh\n{script}\n")).unwrap();
        std::fs::set_permissions(&hook, std::fs::Permissions::from_mode(0o755)).unwrap();
    }
    let plan = Plan {
        planned: vec![planned(
            "pkg:npm/acme-cli",
            "1.2.0",
            "1.3.0",
            vec![pin_move("1.2.0", "1.3.0")],
        )],
    };
    let ended = run(&plan, path, &mut Vec::new());
    assert_eq!(commits(path), "3");
    let mut lines = ended.lines();
    assert_eq!(
        lines.pop().unwrap(),
        "headwater bump: 1 moved, 0 met, 0 not moved, 0 with a step by hand"
    );
    assert!(lines.remove(0).starts_with("moved pkg:npm/acme-cli "));
    (dir, ended, lines)
}

/// A `pre-commit` hook writes and stages a file: the bump names it, and
/// acme-cli stays moved, with the exit it would have.
#[test]
fn judged_version_hook_changes_a_file_in_the_commit() {
    let (_dir, ended, lines) =
        run_with_hooks(&[("pre-commit", "echo acme > deps.txt && git add deps.txt")]);
    assert_eq!(
        lines,
        vec!["not as moved pkg:npm/acme-cli 1.3.0: its commit differs from its moves in deps.txt, changed by a git hook of the repository"]
    );
    assert_eq!(ended.exit(), 0);
}

/// A `post-commit` hook rewrites a tracked file and commits nothing: the
/// bump names it, in the one line, beside what a `pre-commit` hook staged,
/// and leaves it as the hook wrote it.
#[test]
fn judged_version_hook_leaves_a_change_behind() {
    let rewrites = ("post-commit", "echo changed > README.md");
    let (dir, ended, lines) = run_with_hooks(&[rewrites]);
    assert_eq!(
        lines,
        vec!["not as moved pkg:npm/acme-cli 1.3.0: the checkout holds a change not committed in README.md, changed by a git hook of the repository"]
    );
    assert_eq!(ended.exit(), 0);
    assert_eq!(tracked_changes(dir.path()), " M README.md\n");

    let stages = ("pre-commit", "echo acme > deps.txt && git add deps.txt");
    let (_dir, ended, lines) = run_with_hooks(&[stages, rewrites]);
    assert_eq!(lines.len(), 1, "{lines:?}");
    assert!(lines[0].contains("deps.txt") && lines[0].contains("README.md"));
    assert_eq!(ended.exit(), 0);
}

/// No hook, or one that changes nothing: the bump says nothing of one.
#[test]
fn judged_version_hook_none_says_nothing() {
    for hooks in [&[][..], &[("pre-commit", "exit 0")]] {
        let (_dir, ended, lines) = run_with_hooks(hooks);
        assert_eq!(lines, Vec::<String>::new());
        assert_eq!(ended.exit(), 0);
    }
}

/// A checkout whose watch list holds an edit not committed is refused,
/// naming the file, before any move runs.
#[test]
fn bump_run_refuses_a_checkout_with_changes() {
    let dir = checkout();
    let path = dir.path();
    std::fs::write(path.join(WATCH), format!("{WATCH_LIST}# an edit\n")).unwrap();
    let plan = Plan {
        planned: vec![planned(
            "pkg:npm/acme-cli",
            "1.2.0",
            "1.3.0",
            vec!["touch ran".into()],
        )],
    };
    let ended = run(&plan, path, &mut Vec::new());
    assert_eq!(
        ended,
        Ended::Refused(format!(
            "the checkout: its tracked files hold changes its commit does not: {WATCH}"
        ))
    );
    assert_eq!(ended.exit(), 2);
    assert!(!path.join("ran").exists());
    assert_eq!(commits(path), "1");
}

const SCHEMAS_AT: &str = "3713d3138a934704e357f70c646e2c693f96c8ba";
const STABLE_HEAD: &str = "1a77e0c4d2b3f6a7e8c9d0b1a2f3e4d5c6b7a8f9";
const LATER_HEAD: &str = "c0ffee00c0ffee00c0ffee00c0ffee00c0ffee00";

/// `devenv.lock` locking the schema sets at `commit`, its input naming
/// that revision.
fn devenv_lock(commit: &str) -> String {
    format!(
        r#"{{"nodes": {{
  "schemas": {{"locked": {{"type": "github", "owner": "boomdrivedev", "repo": "schemas", "rev": "{commit}"}},
               "original": {{"type": "github", "owner": "boomdrivedev", "repo": "schemas", "rev": "{commit}"}}}},
  "root": {{"inputs": {{"schemas": "schemas"}}}}}},
  "root": "root", "version": 7}}
"#
    )
}

/// A scratch repository whose one commit holds `devenv.yaml` and
/// `devenv.lock` naming the schema sets at `3713d313…`, and a `[[git]]`
/// entry holding them to `stable`; and, untracked beside them, a lock
/// prepared at `prepared`, which the plan's move copies in.
fn schemas_checkout(prepared: &str) -> tempfile::TempDir {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path();
    git(path, &["init", "-q"]);
    git(path, &["config", "user.name", "headwater's tests"]);
    git(path, &["config", "user.email", "tests@headwater.invalid"]);
    git(path, &["config", "commit.gpgsign", "false"]);
    std::fs::write(
        path.join("devenv.yaml"),
        format!("inputs:\n  schemas:\n    url: github:boomdrivedev/schemas/{SCHEMAS_AT}\n    flake: false\n"),
    )
    .unwrap();
    std::fs::write(path.join("devenv.lock"), devenv_lock(SCHEMAS_AT)).unwrap();
    std::fs::create_dir_all(path.join(".config")).unwrap();
    std::fs::write(
        path.join(".config/headwater.toml"),
        "[[git]]\nidentities = [\"pkg:github/boomdrivedev/schemas\"]\nbranch = \"stable\"\n",
    )
    .unwrap();
    git(
        path,
        &[
            "add",
            "devenv.yaml",
            "devenv.lock",
            ".config/headwater.toml",
        ],
    );
    git(path, &["commit", "-q", "-m", "chore: schemas at 3713d313"]);
    std::fs::write(path.join("prepared.lock"), devenv_lock(prepared)).unwrap();
    dir
}

/// The plan that moves the schema sets from `3713d313…` to `stable`'s head
/// by copying in the prepared lock.
fn schemas_plan() -> Plan {
    let identity = Identity::parse("pkg:github/boomdrivedev/schemas").unwrap();
    Plan {
        planned: vec![Planned {
            name: "schemas".into(),
            identity,
            pin: Some(SCHEMAS_AT.into()),
            version: STABLE_HEAD.into(),
            rules: Rules::None,
            steps: Steps::None,
            verdict: Verdict::Move(vec!["cp prepared.lock devenv.lock".into()]),
            files: vec![],
            commit: CommitType::Chore,
        }],
    }
}

/// The lock records the release after the move: the move is one commit.
#[test]
fn branch_pin_run_a_lock_at_the_release_is_committed() {
    let dir = schemas_checkout(STABLE_HEAD);
    let path = dir.path();
    let ended = run(&schemas_plan(), path, &mut Vec::new());
    assert_eq!(
        ends(&ended),
        vec![&moved(vec!["cp prepared.lock devenv.lock".into()])]
    );
    assert_eq!(commits(path), "2");
    assert_eq!(
        git(path, &["log", "-1", "--format=%s"]).trim_end(),
        format!("chore(deps): bump schemas from {SCHEMAS_AT} to {STABLE_HEAD}")
    );
    assert_eq!(
        git(path, &["show", "--name-only", "--format=", "HEAD"]),
        "devenv.lock\n"
    );
}

/// The branch moved during the bump, and the lock records a later head:
/// schemas is not moved, naming the commit its lock records and the
/// release, and `devenv.lock` is as the last commit holds it.
#[test]
fn branch_pin_run_a_lock_at_another_commit_is_not_moved() {
    let dir = schemas_checkout(LATER_HEAD);
    let path = dir.path();
    let ended = run(&schemas_plan(), path, &mut Vec::new());
    assert_eq!(
        ends(&ended),
        vec![&End::NotMoved(format!(
            "its locks record {LATER_HEAD}, not {STABLE_HEAD}"
        ))]
    );
    assert_eq!(commits(path), "1");
    assert_eq!(tracked_changes(path), "");
    assert_eq!(
        std::fs::read_to_string(path.join("devenv.lock")).unwrap(),
        devenv_lock(SCHEMAS_AT)
    );
}

const SYSTEMS: [&str; 3] = ["aarch64-darwin", "aarch64-linux", "x86_64-linux"];

/// The commit flume's source input is locked at.
const FLUME_AT: &str = "5b1f0a2e3c4d5e6f7a8b9c0d1e2f3a4b5c6d7e8f";

/// `flake.nix` and `flake.lock` pinning flume's source by the input
/// `flume` at `source`, and its archive inputs for each of `SYSTEMS` at
/// the tags of `archives`, each on timber's registry.
fn flume_flake(source: &str, archives: [&str; 3]) -> (String, String) {
    let mut nix =
        format!("{{\n  inputs = {{\n    flume.url = \"github:boomdrivedev/flume/{source}\";\n");
    let mut nodes = format!(
        r#"{{"nodes": {{
  "flume": {{"locked": {{"type": "github", "owner": "boomdrivedev", "repo": "flume", "rev": "{FLUME_AT}"}},
             "original": {{"type": "github", "owner": "boomdrivedev", "repo": "flume", "ref": "{source}"}}}},
"#
    );
    let mut root = String::from(r#""flume": "flume""#);
    for (system, tag) in SYSTEMS.into_iter().zip(archives) {
        let url = format!(
            "https://registry.timber.dev/boomdrive/boomdrive/boomdrivedev/flume/{tag}/flume-{system}.tar.gz"
        );
        nix.push_str(&format!(
            "    flume-{system} = {{\n      url = \"{url}\";\n      flake = false;\n    }};\n"
        ));
        nodes.push_str(&format!(
            r#"  "flume-{system}": {{"flake": false,
             "locked": {{"narHash": "sha256-AAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAA=", "type": "tarball", "url": "{url}"}},
             "original": {{"type": "tarball", "url": "{url}"}}}},
"#
        ));
        root.push_str(&format!(r#", "flume-{system}": "flume-{system}""#));
    }
    nix.push_str("  };\n}\n");
    let lock = format!("{nodes}  \"root\": {{\"inputs\": {{{root}}}}}}},\n  \"root\": \"root\", \"version\": 7}}\n");
    (nix, lock)
}

/// A scratch repository whose one commit holds `flake.nix` and
/// `flake.lock` pinning flume's source and its three archive inputs at
/// `v0.56.0`, and a `[[timber]]` entry holding flume to `stable`; and,
/// untracked beside them, `flake.nix` and `flake.lock` prepared with
/// flume's source at `v0.57.0` and its archives at the tags of `prepared`,
/// which the plan's move copies in.
fn flume_checkout(prepared: [&str; 3]) -> tempfile::TempDir {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path();
    git(path, &["init", "-q"]);
    git(path, &["config", "user.name", "headwater's tests"]);
    git(path, &["config", "user.email", "tests@headwater.invalid"]);
    git(path, &["config", "commit.gpgsign", "false"]);
    let (nix, lock) = flume_flake("v0.56.0", ["v0.56.0"; 3]);
    std::fs::write(path.join("flake.nix"), nix).unwrap();
    std::fs::write(path.join("flake.lock"), lock).unwrap();
    std::fs::create_dir_all(path.join(".config")).unwrap();
    std::fs::write(
        path.join(".config/headwater.toml"),
        "[[timber]]\nidentities = [\"pkg:github/boomdrivedev/flume\"]\nchannel = \"stable\"\n",
    )
    .unwrap();
    git(
        path,
        &["add", "flake.nix", "flake.lock", ".config/headwater.toml"],
    );
    git(path, &["commit", "-q", "-m", "chore: flume at v0.56.0"]);
    let (nix, lock) = flume_flake("v0.57.0", prepared);
    std::fs::write(path.join("prepared.nix"), nix).unwrap();
    std::fs::write(path.join("prepared.lock"), lock).unwrap();
    dir
}

const FLUME_MOVE: &str = "cp prepared.nix flake.nix && cp prepared.lock flake.lock";

/// The plan that moves flume's source and its archives from 0.56.0 to
/// `stable`'s head, 0.57.0, by copying in the prepared files.
fn flume_plan() -> Plan {
    Plan {
        planned: vec![Planned {
            name: "flume".into(),
            ..planned(
                "pkg:github/boomdrivedev/flume",
                "0.56.0",
                "0.57.0",
                vec![FLUME_MOVE.into()],
            )
        }],
    }
}

/// Every input of flume reaches the release: the move is one commit of
/// `flake.lock` and `flake.nix`.
#[test]
fn archive_input_run_every_input_at_the_release_is_one_commit() {
    let dir = flume_checkout(["v0.57.0"; 3]);
    let path = dir.path();
    let ended = run(&flume_plan(), path, &mut Vec::new());
    assert_eq!(ends(&ended), vec![&moved(vec![FLUME_MOVE.into()])]);
    assert_eq!(commits(path), "2");
    assert_eq!(
        git(path, &["log", "-1", "--format=%s"]).trim_end(),
        "chore(deps): bump flume from 0.56.0 to 0.57.0"
    );
    assert_eq!(
        git(path, &["show", "--name-only", "--format=", "HEAD"]),
        "flake.lock\nflake.nix\n"
    );
    assert_eq!(tracked_changes(path), "");
}

/// `flume-aarch64-linux` is left at `v0.56.0`: flume is not moved, its pin
/// short of the release, and `flake.nix` and `flake.lock` are as the last
/// commit holds them.
#[test]
fn archive_input_run_an_archive_left_behind_is_not_moved() {
    let dir = flume_checkout(["v0.57.0", "v0.56.0", "v0.57.0"]);
    let path = dir.path();
    let ended = run(&flume_plan(), path, &mut Vec::new());
    assert_eq!(
        ends(&ended),
        vec![&End::NotMoved("its pin 0.56.0 is short of 0.57.0".into())]
    );
    assert_eq!(commits(path), "1");
    assert_eq!(tracked_changes(path), "");
    let (nix, lock) = flume_flake("v0.56.0", ["v0.56.0"; 3]);
    assert_eq!(
        std::fs::read_to_string(path.join("flake.nix")).unwrap(),
        nix
    );
    assert_eq!(
        std::fs::read_to_string(path.join("flake.lock")).unwrap(),
        lock
    );
}

/// flume's `[[timber]]` entry gives `commit = "fix"`, as a flake that
/// carries flume to others does: the plan of the checkout takes the type
/// from it, and the move's commit opens with it.
#[test]
fn timber_at_once_commit_opens_with_the_entrys_type() {
    let dir = flume_checkout(["v0.57.0"; 3]);
    let path = dir.path();
    std::fs::write(
        path.join(".config/headwater.toml"),
        "[[timber]]\nidentities = [\"pkg:github/boomdrivedev/flume\"]\nchannel = \"stable\"\ncommit = \"fix\"\n",
    )
    .unwrap();
    git(path, &["commit", "-qam", "chore: flume's moves are fixes"]);
    let params = Params::read(
        r#"[{"identity": "pkg:github/boomdrivedev/flume", "version": "0.57.0", "host-steps": "none"}]"#,
    )
    .unwrap();
    let mut plan = plan(&params, &read_repository(path), &[], NOW);
    plan.planned[0].verdict = Verdict::Move(vec![FLUME_MOVE.into()]);
    let ended = run(&plan, path, &mut Vec::new());
    assert_eq!(ends(&ended), vec![&moved(vec![FLUME_MOVE.into()])]);
    assert_eq!(
        git(path, &["log", "-1", "--format=%s"]).trim_end(),
        "fix(deps): bump flume from 0.56.0 to 0.57.0"
    );
}

/// `id` pinned at `pin`, with nothing left to do for `version` by
/// `verdict`.
fn left(id: &str, pin: &str, version: &str, verdict: Verdict) -> Planned {
    Planned {
        verdict,
        ..planned(id, pin, version, vec![])
    }
}

/// zod, pinned at 3.22.0, whose channel moved to 3.23.8 and then back.
fn zod_moved_back() -> Planned {
    let verdict = Verdict::MovedBack {
        channel: DependencyChannel::Timber {
            channel: "stable".into(),
            component: None,
        },
        version: "3.23.8".into(),
        to: "3.22.0".into(),
        head: "3.22.0".into(),
    };
    left("pkg:npm/zod", "3.22.0", "3.23.8", verdict)
}

fn head(dir: &Path) -> String {
    git(dir, &["rev-parse", "HEAD"])
}

/// A bump of all three cases runs nothing: the checkout's commit and files
/// are what they were.
#[test]
fn nothing_left_run_changes_no_file_and_no_commit() {
    let dir = checkout();
    let path = dir.path();
    let plan = Plan {
        planned: vec![
            left("pkg:npm/acme-cli", "1.2.0", "1.2.0", Verdict::Met),
            zod_moved_back(),
            left(
                "pkg:github/acme/schemas",
                "c0ffee0",
                "1a77e0c",
                Verdict::MovedOn {
                    channel: DependencyChannel::Git {
                        branch: "stable".into(),
                    },
                    head: "c0ffee0".into(),
                },
            ),
        ],
    };
    assert!(plan.nothing_left());
    let before = head(path);
    let mut out = Vec::new();
    let ended = run(&plan, path, &mut out);
    assert!(matches!(
        ends(&ended)[..],
        [End::Met, End::Out(_), End::Out(_)]
    ));
    assert_eq!(ended.exit(), 4);
    assert_eq!(out, b"");
    assert_eq!(head(path), before);
    assert_eq!(git(path, &["status", "--porcelain"]), "");
}

/// A dependency out of its channel holds back no other: acme-cli moves, in
/// one commit, and the bump passes.
#[test]
fn nothing_left_run_moves_the_others() {
    let dir = checkout();
    let path = dir.path();
    let moves = vec![pin_move("1.2.0", "1.3.0")];
    let plan = Plan {
        planned: vec![
            zod_moved_back(),
            planned("pkg:npm/acme-cli", "1.2.0", "1.3.0", moves.clone()),
        ],
    };
    assert!(!plan.nothing_left());
    let ended = run(&plan, path, &mut Vec::new());
    assert_eq!(
        ends(&ended),
        vec![
            &End::Out(zod_moved_back().nothing_left().unwrap()),
            &moved(moves)
        ]
    );
    assert_eq!(ended.exit(), 0);
    assert_eq!(commits(path), "2");
    assert_eq!(
        std::fs::read_to_string(path.join(WATCH)).unwrap(),
        WATCH_LIST.replace("\"1.2.0\"", "\"1.3.0\"")
    );
}

/// An agent's repair on the place's branch stays: the bump has nothing left
/// to do, and the branch still differs from the base by the repair alone.
#[test]
fn nothing_left_run_keeps_a_repair() {
    let dir = checkout();
    let path = dir.path();
    let base = head(path);
    git(path, &["switch", "-q", "-c", "bump/acme-cli"]);
    std::fs::create_dir(path.join("src")).unwrap();
    std::fs::write(path.join("src/app.ts"), "export const mended = true;\n").unwrap();
    git(path, &["add", "src/app.ts"]);
    git(path, &["commit", "-q", "-m", "fix: the app"]);
    let repair = head(path);
    let plan = Plan {
        planned: vec![left("pkg:npm/acme-cli", "1.2.0", "1.2.0", Verdict::Met)],
    };
    assert_eq!(run(&plan, path, &mut Vec::new()).exit(), 4);
    assert_eq!(head(path), repair);
    assert_eq!(
        git(path, &["diff", "--name-only", base.trim(), "HEAD"]),
        "src/app.ts\n"
    );
    assert_eq!(git(path, &["status", "--porcelain"]), "");
}

/// The lock beside the watch list, a line for each tool, so that git finds
/// it in conflict where two bumps each move one, and merges the watch list
/// cleanly.
const LOCK: &str = "tools.lock";

const APP: &str = "src/app.rs";

/// The text of the watch list and of the lock with forge and anvil pinned
/// at these versions.
fn tools(forge: &str, anvil: &str) -> (String, String) {
    let entry = |name: &str, pin: &str| {
        format!(
            "[[entry]]\nname = \"{name}\"\npurl = \"pkg:github/acme/{name}\"\npin = \"{pin}\"\n"
        )
    };
    (
        format!("{}\n{}", entry("forge", forge), entry("anvil", anvil)),
        format!("forge {forge}\nanvil {anvil}\n"),
    )
}

/// A scratch repository that pins forge at 1.4.0 and anvil at 2.0.0 in both
/// files, and holds `src/app.rs` and `hosts.toml`, on its branch `bump`,
/// which was cut from its branch `base`.
fn two_tools() -> tempfile::TempDir {
    let dir = checkout();
    let path = dir.path();
    let (watch, lock) = tools("1.4.0", "2.0.0");
    std::fs::create_dir(path.join("src")).unwrap();
    for (file, text) in [
        (WATCH, watch.as_str()),
        (LOCK, lock.as_str()),
        (APP, "fn main() {}\n"),
        ("hosts.toml", "forge = 1\n"),
    ] {
        std::fs::write(path.join(file), text).unwrap();
        git(path, &["add", file]);
    }
    git(path, &["commit", "-q", "-m", "chore: forge and anvil"]);
    git(path, &["branch", "-M", "base"]);
    git(path, &["switch", "-q", "-c", "bump"]);
    dir
}

/// The files' text as the checkout holds them.
fn held(path: &Path) -> (String, String) {
    let read = |file: &str| std::fs::read_to_string(path.join(file)).unwrap();
    (read(WATCH), read(LOCK))
}

/// The move of `name`, which fails where the lock does not hold it at
/// `from`, and moves nothing where the watch list does not.
fn tool_move(name: &str, from: &str, to: &str) -> String {
    format!(
        "grep -q '{name} {from}' {LOCK} && sed 's/{name} {from}/{name} {to}/' {LOCK} > lock.new && mv lock.new {LOCK} && {}",
        pin_move(from, to)
    )
}

/// The parameters of a launch that names each of `releases`, a tool and its
/// version, with no step by hand.
fn launch(releases: &[(&str, &str)]) -> Params {
    let facts: Vec<String> = releases
        .iter()
        .map(|(name, version)| {
            format!(
                r#"{{"identity": "pkg:github/acme/{name}", "version": "{version}", "host-steps": "none"}}"#
            )
        })
        .collect();
    Params::read(&format!("[{}]", facts.join(","))).unwrap()
}

/// The plan of `releases` over the checkout, each tool that is not met given
/// its move from the checkout's pin, which the watch list does not spell.
fn plan_tools(path: &Path, releases: &[(&str, &str)], heads: &[Head]) -> Plan {
    let mut plan = plan(&launch(releases), &read_repository(path), heads, NOW);
    for planned in &mut plan.planned {
        match &planned.verdict {
            Verdict::Met => {}
            Verdict::Cannot(why) if why.ends_with("spells no move") => {
                let from = planned.pin.as_deref().unwrap();
                planned.verdict =
                    Verdict::Move(vec![tool_move(&planned.name, from, &planned.version)]);
            }
            other => panic!("{}: {other:?}", planned.name),
        }
    }
    plan
}

/// The bump's run of `releases` over the checkout as it is.
fn bump_tools(path: &Path, releases: &[(&str, &str)]) -> Ended {
    run(&plan_tools(path, releases, &[]), path, &mut Vec::new())
}

/// The base's revision after `change`, made on the branch `base`, the
/// checkout then on `bump` again.
fn on_base(path: &Path, change: impl FnOnce()) -> String {
    git(path, &["switch", "-q", "base"]);
    change();
    let revision = head(path).trim().to_string();
    git(path, &["switch", "-q", "bump"]);
    revision
}

/// The base's revision after another bump of `releases` landed there, with a
/// landing's commit of its own: the same move from the same parent within
/// one second is the same commit, which the branch would then hold already.
fn base_takes(path: &Path, releases: &[(&str, &str)]) -> String {
    on_base(path, || {
        assert_eq!(bump_tools(path, releases).exit(), 0);
        git(
            path,
            &["commit", "-q", "--allow-empty", "-m", "chore(land): a bump"],
        );
    })
}

/// One commit of `file` at `text`.
fn write_commit(path: &Path, file: &str, text: &str, subject: &str) {
    std::fs::write(path.join(file), text).unwrap();
    git(path, &["add", file]);
    git(path, &["commit", "-q", "-m", subject]);
}

/// What `take_in` says, the revision taken in.
fn taken(path: &Path, revision: &str) -> String {
    let mut out = Vec::new();
    take_in(path, revision, &mut out).unwrap();
    assert_eq!(git(path, &["status", "--porcelain"]), "");
    String::from_utf8(out).unwrap()
}

fn subject(path: &Path) -> String {
    git(path, &["log", "-1", "--format=%s"]).trim().to_string()
}

fn parents(path: &Path, commit: &str) -> Vec<String> {
    git(path, &["show", "-s", "--format=%P", commit])
        .split_whitespace()
        .map(str::to_string)
        .collect()
}

/// Another bump moved anvil in the same two files: the merge's parents are
/// the branch's head and the base's revision, and forge's move then runs
/// again, so both files hold both moves.
#[test]
fn made_again_take_in_two_tools_in_one_lock() {
    let dir = two_tools();
    let path = dir.path();
    let base = base_takes(path, &[("anvil", "2.1.0")]);
    assert_eq!(bump_tools(path, &[("forge", "1.5.0")]).exit(), 0);
    let moved = head(path).trim().to_string();

    let short = &base[..12];
    assert_eq!(
        taken(path, &base),
        format!("took in {short}: the base's copy of {WATCH}, {LOCK}\n")
    );
    assert_eq!(parents(path, "HEAD"), vec![moved, base.clone()]);
    assert_eq!(
        git(path, &["log", "-1", "--format=%B"]).trim_end(),
        format!(
            "chore(deps): take in {short} after a conflict\n\nThe base's copy of each file that the bump moved:\n\n{WATCH}\n{LOCK}"
        )
    );

    let ended = bump_tools(path, &[("forge", "1.5.0")]);
    assert_eq!(ended.exit(), 0);
    assert_eq!(subject(path), "chore(deps): bump forge from 1.4.0 to 1.5.0");
    assert_eq!(held(path), tools("1.5.0", "2.1.0"));
}

/// git finds only the lock in conflict, and the merge holds the base's copy
/// of the watch list too, so forge's pin and its lock are again one.
#[test]
fn made_again_take_in_a_clean_file_is_the_bases() {
    let dir = two_tools();
    let path = dir.path();
    let base = base_takes(path, &[("anvil", "2.1.0")]);
    bump_tools(path, &[("forge", "1.5.0")]);
    let tried = Command::new("git")
        .arg("-C")
        .arg(path)
        .args(["merge", "--no-commit", &base])
        .output()
        .unwrap();
    assert!(!tried.status.success());
    assert_eq!(
        git(path, &["diff", "--name-only", "--diff-filter=U"]),
        format!("{LOCK}\n")
    );
    git(path, &["merge", "--abort"]);

    taken(path, &base);
    assert_eq!(held(path), tools("1.4.0", "2.1.0"));
}

/// An agent's step in a file that no move changed stays in the merge.
#[test]
fn made_again_take_in_keeps_a_carried_step_in_its_own_file() {
    let dir = two_tools();
    let path = dir.path();
    let base = base_takes(path, &[("anvil", "2.1.0")]);
    bump_tools(path, &[("forge", "1.5.0")]);
    write_commit(path, "hosts.toml", "forge = 2\n", "chore: forge's step");
    taken(path, &base);
    assert_eq!(
        git(path, &["diff", "--name-only", &base, "HEAD"]),
        "hosts.toml\n"
    );
}

/// The same revision a second time makes no second merge.
#[test]
fn made_again_take_in_twice_merges_once() {
    let dir = two_tools();
    let path = dir.path();
    let base = base_takes(path, &[("anvil", "2.1.0")]);
    bump_tools(path, &[("forge", "1.5.0")]);
    taken(path, &base);
    let merged = head(path);
    assert_eq!(
        taken(path, &base),
        format!(
            "took in nothing: the branch holds {} already\n",
            &base[..12]
        )
    );
    assert_eq!(head(path), merged);
}

fn refused(path: &Path, revision: &str) -> String {
    match take_in(path, revision, &mut Vec::new()) {
        Err(Stopped::Refused(words)) => words,
        other => panic!("{revision}: {other:?}"),
    }
}

/// Only a full commit id reaches git.
#[test]
fn made_again_take_in_refuses_a_value_of_another_form() {
    let dir = two_tools();
    let path = dir.path();
    let before = state(path);
    for value in ["--abort", "", "main"] {
        assert_eq!(
            refused(path, value),
            format!("FLUME_CONFLICT_REVISION: {value:?} is no full commit id")
        );
    }
    assert_eq!(state(path), before);
}

/// A checkout with a change not committed is refused, and so is one with a
/// merge under way, which the bump did not begin and does not end.
#[test]
fn made_again_take_in_refuses_a_checkout_under_work() {
    let dir = two_tools();
    let path = dir.path();
    let base = base_takes(path, &[("anvil", "2.1.0")]);
    std::fs::write(path.join(APP), "fn main() { work() }\n").unwrap();
    assert!(refused(path, &base).ends_with(APP));
    git(path, &["checkout", "-q", "--", APP]);

    git(path, &["merge", "-q", "--no-commit", "-s", "ours", &base]);
    assert_eq!(tracked_changes(path), "");
    assert_eq!(
        refused(path, &base),
        "the checkout: a merge is under way in it"
    );
    assert!(path.join(".git/MERGE_HEAD").exists());
}

/// The branch's head, the files' state, and whether a merge is under way.
fn state(path: &Path) -> (String, String, bool) {
    (
        head(path),
        git(path, &["status", "--porcelain"]),
        path.join(".git/MERGE_HEAD").exists(),
    )
}

/// Why the bump leaves the conflict with `revision` to an agent, the branch
/// and the checkout as they were.
fn left_to_agent(path: &Path, revision: &str) -> String {
    let before = state(path);
    assert_eq!((before.1.as_str(), before.2), ("", false));
    let mut out = Vec::new();
    let stopped = take_in(path, revision, &mut out).unwrap_err();
    assert_eq!(state(path), before);
    assert_eq!(out, b"");
    let Stopped::Contested(why) = stopped else {
        panic!("refused: {stopped:?}");
    };
    let named = format!("the conflict with {}: ", &revision[..12]);
    why.strip_prefix(&named).expect(&why).to_string()
}

/// An agent and the base changed one line of a file that no move changed.
#[test]
fn made_again_left_another_file_in_conflict() {
    let dir = two_tools();
    let path = dir.path();
    let base = on_base(path, || {
        bump_tools(path, &[("anvil", "2.1.0")]);
        write_commit(path, APP, "fn main() { base() }\n", "fix: the base's app");
    });
    bump_tools(path, &[("forge", "1.5.0")]);
    write_commit(path, APP, "fn main() { mended() }\n", "fix: the app");
    assert_eq!(
        left_to_agent(path, &base),
        format!("{APP} is in conflict, and no move changed it")
    );
}

/// An agent's repair of the watch list, which the move changed too and git
/// merges cleanly, would be lost under the base's copy.
#[test]
fn made_again_left_a_repair_in_a_moved_file() {
    let dir = two_tools();
    let path = dir.path();
    let base = base_takes(path, &[("anvil", "2.1.0")]);
    bump_tools(path, &[("forge", "1.5.0")]);
    let repaired = format!("# forge is ours\n{}", held(path).0);
    write_commit(path, WATCH, &repaired, "fix: say whose forge is");
    assert_eq!(
        left_to_agent(path, &base),
        format!("{WATCH} holds a change that no move made")
    );
}

/// An agent merged the base and kept its repair, then moved forge again by
/// hand, so the move's own copy holds the repair: the next conflict finds it
/// in the copy that the move began from.
#[test]
fn made_again_left_a_repair_under_a_later_move() {
    let dir = two_tools();
    let path = dir.path();
    let forge = [("forge", "1.5.0")];
    let first = base_takes(path, &[("forge", "1.4.1")]);
    bump_tools(path, &forge);
    let repaired = |text: String| format!("# forge is ours\n{text}");
    write_commit(
        path,
        WATCH,
        &repaired(held(path).0),
        "fix: say whose forge is",
    );
    let why = format!("{WATCH} holds a change that no move made");
    assert_eq!(left_to_agent(path, &first), why);

    let merged = Command::new("git")
        .arg("-C")
        .arg(path)
        .args(["merge", "--no-commit", &first])
        .output()
        .unwrap();
    assert!(!merged.status.success());
    let (watch, lock) = tools("1.4.1", "2.0.0");
    std::fs::write(path.join(WATCH), repaired(watch)).unwrap();
    git(path, &["add", WATCH]);
    write_commit(path, LOCK, &lock, "chore: take in the base");
    assert_eq!(parents(path, "HEAD").len(), 2);
    assert_eq!(bump_tools(path, &forge).exit(), 0);
    assert_eq!(subject(path), "chore(deps): bump forge from 1.4.1 to 1.5.0");

    let second = base_takes(path, &[("forge", "1.6.0")]);
    assert_eq!(left_to_agent(path, &second), why);
}

/// Two moves in the same files, made again twice with no repair: the moves
/// before the revision last taken in began from an older base, and refuse
/// nothing.
#[test]
fn made_again_twice_with_no_repair_is_taken_in() {
    let dir = two_tools();
    let path = dir.path();
    let both = [("forge", "1.5.0"), ("anvil", "2.2.0")];
    assert_eq!(bump_tools(path, &both).exit(), 0);
    let first = base_takes(path, &[("anvil", "2.1.0")]);
    taken(path, &first);
    assert_eq!(bump_tools(path, &both).exit(), 0);
    assert_eq!(held(path), tools("1.5.0", "2.2.0"));

    let second = base_takes(path, &both);
    taken(path, &second);
    assert_eq!(bump_tools(path, &both).exit(), 4);
    assert_eq!(git(path, &["diff", &second, "HEAD"]), "");
}

/// A repair that was taken back leaves the file as the move left it.
#[test]
fn made_again_a_repair_taken_back_is_no_change() {
    let dir = two_tools();
    let path = dir.path();
    let base = base_takes(path, &[("anvil", "2.1.0")]);
    bump_tools(path, &[("forge", "1.5.0")]);
    let moved = held(path).0;
    write_commit(path, WATCH, &format!("# ours\n{moved}"), "fix: a word");
    write_commit(path, WATCH, &moved, "revert: a word");
    taken(path, &base);
    assert_eq!(held(path), tools("1.4.0", "2.1.0"));
}

#[test]
fn made_again_left_a_file_the_base_removed() {
    let dir = two_tools();
    let path = dir.path();
    let base = on_base(path, || {
        git(path, &["rm", "-q", LOCK]);
        git(path, &["commit", "-q", "-m", "chore: no lock"]);
    });
    bump_tools(path, &[("forge", "1.5.0")]);
    assert_eq!(
        left_to_agent(path, &base),
        format!("{LOCK} is no file in the base now")
    );
}

#[test]
fn made_again_left_a_revision_not_held() {
    let dir = two_tools();
    let path = dir.path();
    bump_tools(path, &[("forge", "1.5.0")]);
    let absent = "4f2a91c0b7de4f2a91c0b7de4f2a91c0b7de4f2a";
    let why = left_to_agent(path, absent);
    assert!(
        why.starts_with("git rev-list failed: ") && why.contains(absent),
        "{why}"
    );
}

/// The repository's hook refuses the merge's commit: the merge is ended.
#[test]
fn made_again_left_a_hook_that_refuses_the_merge() {
    use std::os::unix::fs::PermissionsExt;
    let dir = two_tools();
    let path = dir.path();
    let base = base_takes(path, &[("anvil", "2.1.0")]);
    bump_tools(path, &[("forge", "1.5.0")]);
    git(path, &["config", "core.hooksPath", ".git/hooks"]);
    let hook = path.join(".git/hooks/pre-commit");
    std::fs::create_dir_all(hook.parent().unwrap()).unwrap();
    std::fs::write(&hook, "#!/bin/sh\necho no merges >&2\nexit 1\n").unwrap();
    std::fs::set_permissions(&hook, std::fs::Permissions::from_mode(0o755)).unwrap();
    assert_eq!(
        left_to_agent(path, &base),
        "its merge's commit failed: git commit failed: no merges"
    );
}

/// A conflict left to an agent has an exit of its own, and its report says
/// why.
#[test]
fn made_again_left_exits_5() {
    let why = "the conflict with 4f2a91c0b7de: src/app.rs is in conflict";
    let ended = Ended::from(Stopped::Contested(why.into()));
    assert_eq!(ended.exit(), 5);
    assert_eq!(
        ended.lines(),
        vec![
            format!("left to an agent: {why}"),
            "headwater bump: 0 moved, 0 met, 0 not moved, 0 with a step by hand".to_string(),
        ]
    );
    assert_eq!(Ended::from(Stopped::Refused("params".into())).exit(), 2);
}

/// forge's timber channel moved on to 1.6.0 meanwhile: the bump made again
/// goes to 1.5.0, which its launch names.
#[test]
fn made_again_moves_to_the_version_named() {
    let dir = two_tools();
    let path = dir.path();
    let base = base_takes(path, &[("anvil", "2.1.0")]);
    bump_tools(path, &[("forge", "1.5.0")]);
    taken(path, &base);
    std::fs::write(
        path.join(".config/headwater.toml"),
        "[[timber]]\nidentities = [\"pkg:github/acme/forge\"]\nchannel = \"stable\"\n",
    )
    .unwrap();
    let moves = vec!["1.5.0".to_string(), "1.6.0".to_string()];
    let stable = Head {
        identity: Identity::parse("pkg:github/acme/forge").unwrap(),
        channel: DependencyChannel::Timber {
            channel: "stable".into(),
            component: None,
        },
        head: Ok(moves.last().cloned()),
        notes: ComponentNotes {
            versions: moves
                .iter()
                .map(|version| (version.clone(), NotesAnswer::WroteNothing))
                .collect(),
            refused: vec![],
        },
        moved_at: BTreeMap::new(),
        moves,
    };
    let plan = plan_tools(path, &[("forge", "1.5.0")], &[stable]);
    assert_eq!(plan.planned[0].version, "1.5.0");
    assert_eq!(run(&plan, path, &mut Vec::new()).exit(), 0);
    assert_eq!(held(path), tools("1.5.0", "2.1.0"));
}

/// The base took an older version of forge from another bump: the move runs
/// again from there.
#[test]
fn made_again_older_version_merged_first() {
    let dir = two_tools();
    let path = dir.path();
    let base = base_takes(path, &[("forge", "1.4.1")]);
    bump_tools(path, &[("forge", "1.5.0")]);
    taken(path, &base);
    assert_eq!(bump_tools(path, &[("forge", "1.5.0")]).exit(), 0);
    assert_eq!(subject(path), "chore(deps): bump forge from 1.4.1 to 1.5.0");
    assert_eq!(held(path), tools("1.5.0", "2.0.0"));
}

/// Another bump moved forge to the version named and merged first: forge is
/// met, anvil, of the same launch, moves again, and the exit submits it.
#[test]
fn made_again_one_of_two_tools_merged_first() {
    let dir = two_tools();
    let path = dir.path();
    let both = [("forge", "1.5.0"), ("anvil", "2.1.0")];
    let base = base_takes(path, &both[..1]);
    assert_eq!(bump_tools(path, &both).exit(), 0);
    taken(path, &base);
    let merged = head(path);

    let ended = bump_tools(path, &both);
    assert!(
        matches!(ends(&ended)[..], [End::Met, End::Moved { .. }]),
        "{ended:?}"
    );
    assert_eq!(ended.exit(), 0);
    assert_eq!(parents(path, "HEAD"), vec![merged.trim()]);
    assert_eq!(subject(path), "chore(deps): bump anvil from 2.0.0 to 2.1.0");
    assert_eq!(held(path), tools("1.5.0", "2.1.0"));
}

/// Two conflicts one after the other: the head descends from each move, each
/// merge and each revision, so no commit was moved.
#[test]
fn made_again_twice_keeps_every_commit() {
    let dir = two_tools();
    let path = dir.path();
    let forge = [("forge", "1.5.0")];
    assert_eq!(bump_tools(path, &forge).exit(), 0);
    let mut kept = vec![head(path)];
    for anvil in ["2.1.0", "2.2.0"] {
        let base = base_takes(path, &[("anvil", anvil)]);
        taken(path, &base);
        kept.extend([base, head(path)]);
        assert_eq!(bump_tools(path, &forge).exit(), 0);
        kept.push(head(path));
        assert_eq!(held(path), tools("1.5.0", anvil));
    }
    assert_eq!(kept.len(), 7);
    for commit in kept {
        git(
            path,
            &["merge-base", "--is-ancestor", commit.trim(), "HEAD"],
        );
    }
}

/// A checkout whose watch list pins acme-cli and zod, and that tracks each of
/// `files`, a path and its text.
fn checkout_with(files: &[(&str, &str)]) -> tempfile::TempDir {
    let dir = checkout();
    let path = dir.path();
    for (file, text) in files {
        std::fs::write(path.join(file), text).unwrap();
        git(path, &["add", file]);
    }
    git(path, &["commit", "-q", "-m", "chore: the files"]);
    dir
}

/// A `flake.lock` of one input, an archive at `url`, which no tag names.
fn archive_lock(url: &str) -> String {
    serde_json::json!({"nodes": {
        "tool": {"locked": {"type": "tarball", "url": url, "narHash": "sha256-A"},
            "original": {"type": "tarball", "url": url}},
        "root": {"inputs": {"tool": "tool"}}
    }, "root": "root", "version": 7})
    .to_string()
}

/// Where a declaration left unread leaves the bump of one dependency.
enum Unread {
    /// It may be the dependency's own, which is not moved, naming this place.
    Own(&'static str),
    /// It is of a type that it can declare, so the bump names it.
    Beside,
    /// It cannot declare the dependency's type, so the bump says nothing.
    Silent,
}

/// A dependency is not moved for each declaration left unread that may be its
/// own, by its file, its address or its name, and for no other: each case
/// names a file, its text, a dependency, and what the bump makes of it.
#[test]
fn unread_run_only_its_own_declaration_keeps_a_dependency() {
    use Unread::{Beside, Own, Silent};
    let forge = archive_lock("https://example.com/acme/forge/latest/forge.tar.gz");
    let manifest = "[package]\nname = \"app\"\n\n[dependencies]\n";
    let not_on_github = |key: &str| {
        format!("{manifest}{key} = {{ git = \"https://gitlab.com/acme/{key}.git\" }}\n")
    };
    let anvil = not_on_github("anvil");
    let python = "[project]\nname = \"app\"\ndependencies = [\"foo__.Bar @ file:///bar.whl\"]\n";
    let react = r#"{"dependencies": {"react": "catalog:"}}"#;
    let scoped = r#"{"dependencies": {"@acme/react": "catalog:"}}"#;
    let preact = r#"{"dependencies": {"preact": "catalog:"}}"#;
    let cases = [
        // A whole file, for each type that it can declare.
        ("package.json", "{", "pkg:npm/react", Own("package.json")),
        (
            "package.json",
            "{",
            "pkg:github/acme/forge",
            Own("package.json"),
        ),
        ("package.json", "{", "pkg:cargo/serde", Silent),
        (
            "flake.lock",
            "{",
            "pkg:github/acme/forge",
            Own("flake.lock"),
        ),
        ("flake.lock", "{", "pkg:npm/react", Silent),
        ("mise.toml", "[tools", "pkg:npm/react", Own("mise.toml")),
        ("go.mod", "required x\n", "pkg:npm/react", Silent),
        // An address that names a repository.
        (
            "flake.lock",
            &forge,
            "pkg:github/acme/forge",
            Own("flake.lock#/nodes/tool"),
        ),
        ("flake.lock", &forge, "pkg:github/acme/anvil", Beside),
        (
            "Cargo.toml",
            &anvil,
            "pkg:github/acme/anvil",
            Own("Cargo.toml#/dependencies/anvil"),
        ),
        ("Cargo.toml", &anvil, "pkg:cargo/anvil", Beside),
        // A name, where no address names a repository.
        (
            "package.json",
            react,
            "pkg:npm/react",
            Own("package.json#/dependencies/react"),
        ),
        ("package.json", scoped, "pkg:npm/react", Beside),
        (
            "package.json",
            scoped,
            "pkg:npm/%40acme/react",
            Own("package.json#/dependencies/@acme/react"),
        ),
        ("package.json", preact, "pkg:npm/react", Beside),
        // Python's names, any run of `-`, `_` and `.` as one.
        (
            "pyproject.toml",
            python,
            "pkg:pypi/foo-bar",
            Own("pyproject.toml#/project/dependencies/foo__.Bar"),
        ),
        ("pyproject.toml", python, "pkg:pypi/bar", Beside),
        // A line that names nothing the description reads.
        (
            "Dockerfile",
            "FROM $BASE\n",
            "pkg:docker/library/rust",
            Beside,
        ),
        ("Dockerfile", "FROM $BASE\n", "pkg:npm/react", Silent),
    ];
    for (file, text, id, unread) in cases {
        let dir = checkout_with(&[(file, text)]);
        let reading = bump::read(dir.path()).unwrap();
        let [one] = &reading.deps.unread[..] else {
            panic!("{file}: {:?}", reading.deps.unread)
        };
        let params =
            Params::read(&format!(r#"[{{"identity": "{id}", "version": "99.0.0"}}]"#)).unwrap();
        let plan = plan(&params, &reading, &[], NOW);
        let Verdict::Cannot(why) = &plan.planned[0].verdict else {
            panic!("{file} {id}: {plan:?}")
        };
        let place = format!("{} ({})", one.location, one.description);
        let beside = bump::unread_beside(&params, &reading);
        match unread {
            Own(location) => {
                assert_eq!(one.location, location);
                let words = format!("{place} may declare it and is unread: {}", one.reason);
                assert_eq!((why, beside), (&words, vec![]), "{file} {id}");
            }
            Beside => {
                assert_eq!(why, "declared nowhere in the checkout", "{file} {id}");
                assert_eq!(beside, vec![format!("unread {place}: {}", one.reason)]);
            }
            Silent => {
                assert_eq!(why, "declared nowhere in the checkout", "{file} {id}");
                assert_eq!(beside, Vec::<String>::new(), "{file} {id}");
            }
        }
    }
}

/// The run that moves acme-cli to 1.3.0 in a checkout that tracks each of
/// `files`, by a move that runs `beside` too.
fn run_beside(files: &[(&str, &str)], beside: &str) -> (tempfile::TempDir, Ended) {
    let dir = checkout_with(files);
    let moves = vec![format!("{} && {beside}", pin_move("1.2.0", "1.3.0"))];
    let plan = Plan {
        planned: vec![planned("pkg:npm/acme-cli", "1.2.0", "1.3.0", moves)],
    };
    let ended = run(&plan, dir.path(), &mut Vec::new());
    (dir, ended)
}

/// A move that reaches its release and leaves unread what was read before it,
/// a file, an entry or the binding, is no move: nothing is committed, and
/// each file is as it was.
#[test]
fn unread_run_a_move_that_breaks_a_file_is_not_moved() {
    let cases = [
        (
            "mise.toml",
            "[tools]\n",
            "[tools",
            "after its moves, mise.toml (mise) is unread: ",
        ),
        (
            "package.json",
            r#"{"dependencies": {"a": "catalog:", "b": "1.0.0"}}"#,
            r#"{"dependencies": {"a": "catalog:", "b": "catalog:"}}"#,
            "after its moves, package.json#/dependencies/b (npm) is unread: ",
        ),
        // An entry is known by its name, whatever else of its file the move
        // mends.
        (
            "package.json",
            r#"{"dependencies": {"react": "catalog:"}, "devDependencies": {"react": "18.2.0"}}"#,
            r#"{"dependencies": {"react": "18.2.0"}, "devDependencies": {"react": "catalog:"}}"#,
            "after its moves, package.json#/devDependencies/react (npm) is unread: ",
        ),
        (
            "Dockerfile",
            "FROM $BASE\nFROM acme/app:1.0.0\n",
            "FROM $BASE\nFROM $BASE",
            "after its moves, Dockerfile:2 (container-images) is unread: ",
        ),
        (
            ".config/headwater.toml",
            "",
            "[tiers",
            "after its moves, .config/headwater.toml: ",
        ),
    ];
    for (file, before, after, words) in cases {
        let (dir, ended) = run_beside(&[(file, before)], &format!("echo '{after}' > {file}"));
        let path = dir.path();
        let [End::NotMoved(why)] = ends(&ended)[..] else {
            panic!("{file}: {ended:?}")
        };
        assert!(why.starts_with(words), "{why}");
        assert_eq!(
            why.matches("is unread").count(),
            words.matches("is unread").count()
        );
        assert_eq!(commits(path), "2");
        assert_eq!(tracked_changes(path), "");
    }
}

/// What was unread all along undoes no move: an entry, a line that the move
/// shifts, and a node of a lock that the move names anew.
#[test]
fn unread_run_what_was_unread_all_along_undoes_no_move() {
    let lock = archive_lock("https://example.com/acme/forge/latest/forge.tar.gz");
    let (dir, ended) = run_beside(
        &[
            ("package.json", r#"{"dependencies": {"a": "catalog:"}}"#),
            ("Dockerfile", "FROM $BASE\nFROM $BASE\n"),
            ("flake.lock", &lock),
        ],
        "echo '# syntax' | cat - Dockerfile > new && mv new Dockerfile \
         && sed 's/\"tool\":{/\"tool_2\":{/; s/\"tool\":\"tool\"/\"tool\":\"tool_2\"/' flake.lock > new && mv new flake.lock",
    );
    let path = dir.path();
    assert!(matches!(ends(&ended)[..], [End::Moved { .. }]), "{ended:?}");
    assert_eq!(commits(path), "3");
    let unread = read_repository(path).deps.unread;
    let places: Vec<&str> = unread.iter().map(|one| one.location.as_str()).collect();
    for place in ["Dockerfile:2", "Dockerfile:3", "flake.lock#/nodes/tool_2"] {
        assert!(places.contains(&place), "{places:?}");
    }
}

/// `flake.nix` and `flake.lock` that take cli's source and its file for
/// `x86_64-linux` at `v<version>`.
fn cli_flake(version: &str) -> (String, String) {
    let file = cli_file(version);
    let nix = format!(
        "{{\n  inputs = {{\n    cli.url = \"github:acme/cli/v{version}\";\n    cli-x86_64-linux = {{\n      url = \"{file}\";\n      flake = false;\n    }};\n  }};\n}}\n"
    );
    let lock = serde_json::json!({
        "nodes": {
            "cli": {"original": {"type": "github", "owner": "acme", "repo": "cli", "ref": format!("v{version}")}},
            "cli-x86_64-linux": {"flake": false, "original": {"type": "tarball", "url": file}},
            "root": {"inputs": {"cli": "cli", "cli-x86_64-linux": "cli-x86_64-linux"}}
        },
        "root": "root",
        "version": 7
    });
    (nix, lock.to_string())
}

fn cli_file(version: &str) -> String {
    format!("https://github.com/acme/cli/releases/download/v{version}/cli-x86_64-linux.tar.gz")
}

/// The first run finds the file not there, and the next one, in the same
/// checkout, finds it. The plan is the checkout's own, but that its lock is
/// a prepared file copied in, in place of `nix`.
#[test]
fn not_yet_run_leaves_every_line_and_the_next_try_moves_it() {
    let dir = checkout();
    let path = dir.path();
    let (nix, lock) = cli_flake("1.2.3");
    std::fs::write(path.join("flake.nix"), &nix).unwrap();
    std::fs::write(path.join("flake.lock"), &lock).unwrap();
    std::fs::write(
        path.join(".config/headwater.toml"),
        "[[timber]]\nidentities = [\"pkg:github/acme/cli\"]\nchannel = \"stable\"\n",
    )
    .unwrap();
    git(path, &["add", "."]);
    git(path, &["commit", "-q", "-m", "chore: cli at v1.2.3"]);
    let (moved_nix, moved_lock) = cli_flake("1.3.0");
    std::fs::write(path.join("prepared.lock"), &moved_lock).unwrap();
    let held = || {
        ["flake.nix", "flake.lock"].map(|file| std::fs::read_to_string(path.join(file)).unwrap())
    };
    let params = Params::read(
        r#"[{"identity": "pkg:github/acme/cli", "version": "1.3.0", "host-steps": "none"}]"#,
    )
    .unwrap();
    let stable = Head {
        identity: Identity::github("acme", "cli"),
        channel: DependencyChannel::Timber {
            channel: "stable".into(),
            component: None,
        },
        head: Ok(Some("1.3.0".into())),
        moves: vec!["1.3.0".into()],
        moved_at: BTreeMap::from([("1.3.0".to_string(), "2026-12-24T09:00:00Z".to_string())]),
        notes: ComponentNotes {
            versions: vec![("1.3.0".into(), NotesAnswer::WroteNothing)],
            refused: vec![],
        },
    };
    let bump = |answer: FileAnswer| {
        let stable = std::slice::from_ref(&stable);
        let plan = headwater_boomdrive::bump::plan(&params, &read_repository(path), stable, NOW);
        assert_eq!(plan.files(), [cli_file("1.3.0")]);
        let mut plan = plan.with_files(&BTreeMap::from([(cli_file("1.3.0"), answer)]));
        if let Verdict::Move(moves) = &mut plan.planned[0].verdict {
            for spelled in moves {
                assert!(spelled.ends_with("nix flake lock"), "{spelled}");
                *spelled = spelled.replace("nix flake lock", "cp prepared.lock flake.lock");
            }
        }
        run(&plan, path, &mut Vec::new())
    };

    let before = head(path);
    let ended = bump(FileAnswer::NotThere("HTTP 404".into()));
    assert_eq!(ended.exit(), 4);
    assert_eq!(held(), [nix, lock]);
    assert_eq!(head(path), before);
    assert_eq!(tracked_changes(path), "");

    let ended = bump(FileAnswer::There);
    assert_eq!(ended.exit(), 0, "{:?}", ended.lines());
    assert_eq!(held(), [moved_nix, moved_lock]);
    assert_eq!(parents(path, "HEAD"), [before.trim()]);
    assert_eq!(subject(path), "chore(deps): bump cli from 1.2.3 to 1.3.0");
    assert_eq!(tracked_changes(path), "");
}

/// The folder that the bumps here are for, beside another of its kind.
const NEXT: &str = "playgrounds/next";

/// A scratch repository whose one commit holds the watch list in
/// `playgrounds/next`, and `versions.txt` at its root.
fn playground() -> tempfile::TempDir {
    let dir = repository();
    let path = dir.path();
    std::fs::create_dir_all(path.join(NEXT).join(".config")).unwrap();
    std::fs::write(path.join(NEXT).join(WATCH), WATCH_LIST).unwrap();
    std::fs::write(path.join("versions.txt"), "acme-cli 1.2.0\n").unwrap();
    git(path, &["add", "."]);
    git(path, &["commit", "-q", "-m", "chore: the playground"]);
    dir
}

/// The parameters of a launch that moves forge to 1.5.0 in `folder`.
fn launch_in(folder: &str) -> Params {
    Params::read(&format!(
        r#"[{{"identity": "pkg:github/acme/forge", "version": "1.5.0", "host-steps": "none", "folder": "{folder}"}}]"#
    ))
    .unwrap()
}

/// Each name that git tracks no file under is refused, a link to a folder
/// that it tracks among them, and that folder itself is taken.
#[test]
fn folder_run_refuses_what_git_tracks_no_file_under() {
    let dir = playground();
    let path = dir.path();
    std::os::unix::fs::symlink(NEXT, path.join("current")).unwrap();
    git(path, &["add", "current"]);
    git(path, &["commit", "-q", "-m", "chore: the current one"]);
    std::fs::create_dir(path.join("scratch")).unwrap();
    std::fs::write(path.join("scratch/notes.txt"), "acme\n").unwrap();
    for folder in ["playgrounds/nxt", "versions.txt", "scratch", "current"] {
        let refused = bump::folder(path, &launch_in(folder)).expect_err(folder);
        assert_eq!(
            refused.to_string(),
            format!(
                "params[0].folder: \"{folder}\" is no folder of the checkout that holds a file git tracks"
            )
        );
    }
    assert_eq!(bump::folder(path, &launch_in(NEXT)), Ok(path.join(NEXT)));
}

/// A move that reaches its release and also changes a file at the
/// repository's root is not made: nothing is committed, and both files are as
/// they were.
#[test]
fn folder_run_a_move_that_reaches_outside_is_not_moved() {
    let dir = playground();
    let path = dir.path();
    let plan = Plan {
        planned: vec![planned(
            "pkg:npm/acme-cli",
            "1.2.0",
            "1.3.0",
            vec![format!(
                "{} && echo 'acme-cli 1.3.0' > ../../versions.txt",
                pin_move("1.2.0", "1.3.0")
            )],
        )],
    };
    let ended = run(&plan, &path.join(NEXT), &mut Vec::new());
    assert_eq!(
        ends(&ended),
        vec![&End::NotMoved(format!(
            "its moves changed files outside {NEXT}: versions.txt"
        ))]
    );
    assert_eq!(commits(path), "1");
    assert_eq!(tracked_changes(path), "");
}

/// A move that fails after it changed a file at the repository's root has
/// that change undone, so zod's commit after it holds the watch list alone.
#[test]
fn folder_run_a_failed_move_is_undone_outside_too() {
    let dir = playground();
    let path = dir.path();
    let failing = "echo 'acme-cli 1.3.0' > ../../versions.txt && exit 1".to_string();
    let zod = vec![pin_move("3.22.0", "3.23.8")];
    let plan = Plan {
        planned: vec![
            planned("pkg:npm/acme-cli", "1.2.0", "1.3.0", vec![failing.clone()]),
            planned("pkg:npm/zod", "3.22.0", "3.23.8", zod.clone()),
        ],
    };
    let ended = run(&plan, &path.join(NEXT), &mut Vec::new());
    assert_eq!(
        ends(&ended),
        vec![&End::NotMoved(format!("{failing} exited 1")), &moved(zod)]
    );
    assert_eq!(commits(path), "2");
    assert_eq!(
        git(path, &["show", "--name-only", "--format=", "HEAD"]),
        format!("{NEXT}/{WATCH}\n")
    );
    assert_eq!(tracked_changes(path), "");
}

/// The commit of a move in a folder has the subject of any move, and its body
/// begins with the folder.
#[test]
fn folder_run_commit_names_its_folder() {
    let dir = playground();
    let path = dir.path();
    let moves = vec![pin_move("1.2.0", "1.3.0")];
    let plan = Plan {
        planned: vec![planned("pkg:npm/acme-cli", "1.2.0", "1.3.0", moves.clone())],
    };
    let ended = run(&plan, &path.join(NEXT), &mut Vec::new());
    assert_eq!(ends(&ended), vec![&moved(moves.clone())]);
    assert_eq!(
        git(path, &["log", "-1", "--format=%B"]).trim_end(),
        format!(
            "chore(deps): bump acme-cli from 1.2.0 to 1.3.0\n\nIn the folder {NEXT}:\n\n{}",
            moves[0]
        )
    );
}

/// Two folders pin forge and anvil alike, and the base took another bump of
/// each: the bump made again keeps the merge, moves forge in its own folder
/// from the base's copy, and leaves the other as the base holds it.
#[test]
fn folder_run_made_again_moves_its_folder_alone() {
    let dir = repository();
    let path = dir.path();
    let (next, beta) = (path.join(NEXT), path.join("playgrounds/beta"));
    let (watch, lock) = tools("1.4.0", "2.0.0");
    for folder in [&next, &beta] {
        std::fs::create_dir_all(folder.join(".config")).unwrap();
        std::fs::write(folder.join(WATCH), &watch).unwrap();
        std::fs::write(folder.join(LOCK), &lock).unwrap();
    }
    git(path, &["add", "."]);
    git(path, &["commit", "-q", "-m", "chore: two playgrounds"]);
    git(path, &["branch", "-M", "base"]);
    git(path, &["switch", "-q", "-c", "bump"]);

    let forge = [("forge", "1.5.0")];
    assert_eq!(bump_tools(&next, &forge).exit(), 0);
    let first = head(path).trim().to_string();
    let base = on_base(path, || {
        assert_eq!(bump_tools(&next, &[("anvil", "2.1.0")]).exit(), 0);
        assert_eq!(bump_tools(&beta, &forge).exit(), 0);
    });

    assert_eq!(
        taken(path, &base),
        format!(
            "took in {}: the base's copy of {NEXT}/{WATCH}, {NEXT}/{LOCK}\n",
            &base[..12]
        )
    );
    assert_eq!(held(&next), tools("1.4.0", "2.1.0"));
    assert_eq!(bump_tools(&next, &forge).exit(), 0);
    assert_eq!(held(&next), tools("1.5.0", "2.1.0"));
    assert_eq!(held(&beta), tools("1.5.0", "2.0.0"));
    assert_eq!(parents(path, "HEAD^"), vec![first, base.clone()]);
    assert_eq!(
        git(path, &["diff", "--name-only", &base, "HEAD"]),
        format!("{NEXT}/{WATCH}\n{NEXT}/{LOCK}\n")
    );
}
