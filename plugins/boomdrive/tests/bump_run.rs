//! The bump's run, its seam to git and the system shell, each test in a
//! scratch git repository of its own whose watch list pins acme-cli and
//! zod. Each plan is built by hand, its moves rewriting the watch list's
//! pins with `sed`, since the watch list spells no move of its own and no
//! test reaches the network.

use std::path::Path;
use std::process::Command;

use headwater_boomdrive::bump::{run, End, Ended, Plan, Planned, Steps, Verdict};
use headwater_core::{Identity, Rules};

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
    }
}

fn ends(ended: &Ended) -> Vec<&End> {
    let Ended::Ran(outcomes) = ended else {
        panic!("the run was refused: {ended:?}");
    };
    outcomes.iter().map(|o| &o.end).collect()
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
    assert_eq!(ends(&ended), vec![&End::Moved(moves.clone())]);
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
            &End::Moved(vec![pin_move("3.22.0", "3.23.8")]),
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
