//! The bump's run, its seam to git and the system shell, each test in a
//! scratch git repository of its own whose watch list pins acme-cli and
//! zod. Each plan is built by hand, its moves rewriting the watch list's
//! pins with `sed`, since the watch list spells no move of its own and no
//! test reaches the network.

use std::path::Path;
use std::process::Command;

use headwater_boomdrive::bump::{plan, run, End, Ended, Params, Plan, Planned, Steps, Verdict};
use headwater_core::config::DependencyChannel;
use headwater_core::{read_repository, CommitType, Identity, Rules};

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

/// A scratch repository with a committer of its own, signing nothing,
/// whose one commit holds the watch list.
fn checkout() -> tempfile::TempDir {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path();
    git(path, &["init", "-q"]);
    git(path, &["config", "user.name", "headwater's tests"]);
    git(path, &["config", "user.email", "tests@headwater.invalid"]);
    git(path, &["config", "commit.gpgsign", "false"]);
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
    let mut plan = plan(&params, &read_repository(path), &[]);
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
