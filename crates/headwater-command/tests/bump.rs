//! The binary's bump, each in a scratch git repository of its own whose
//! committed watch list pins acme-cli, reaching no network: parameters out
//! of their form are refused, and a dependency whose declaration spells no
//! move is named, each with no commit. None of those checkouts names a
//! dependency channel, so each asks no lookup; each that pins sluice, held
//! to timber's `stable`, asks a serving process of the test's own.

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::process::{Command, Output};

mod support;

const CONFLICT_REVISION: &str = "FLUME_CONFLICT_REVISION";

const BINDING: &str = ".config/headwater.toml";

const WATCH_LIST: &str = r#"[[entry]]
name = "acme-cli"
purl = "pkg:npm/acme-cli"
pin = "1.2.0"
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
    std::fs::write(path.join(".config/headwater-watch.toml"), WATCH_LIST).unwrap();
    git(path, &["add", "."]);
    git(path, &["commit", "-q", "-m", "chore: the watch list"]);
    dir
}

/// The binary's bump of the checkout at `repo` with the parameters `text`,
/// written to a file beside it.
fn bump(repo: &Path, text: &str) -> Output {
    bump_after(repo, text, None)
}

/// The same, where Flume names `conflict`, the base's revision that the
/// place's submission is in conflict with, or names none.
fn bump_after(repo: &Path, text: &str, conflict: Option<&str>) -> Output {
    let params = tempfile::tempdir().unwrap();
    let file = params.path().join("params");
    std::fs::write(&file, text).unwrap();
    let mut command = Command::new(support::program());
    command
        .arg("bump")
        .arg("--repo")
        .arg(repo)
        .arg(&file)
        .env_remove(CONFLICT_REVISION);
    if let Some(revision) = conflict {
        command.env(CONFLICT_REVISION, revision);
    }
    command.output().unwrap()
}

fn commits(dir: &Path) -> String {
    git(dir, &["rev-list", "--count", "HEAD"])
        .trim()
        .to_string()
}

#[test]
fn bump_binary_refuses_parameters_out_of_form() {
    let dir = checkout();
    let out = bump(dir.path(), "{}");
    assert_eq!(out.status.code(), Some(2));
    assert_eq!(
        String::from_utf8(out.stdout).unwrap(),
        "refused params: not a list of fact objects, one for each release\n\
         headwater bump: 0 moved, 0 met, 0 not moved, 0 with a step by hand\n"
    );
    assert_eq!(commits(dir.path()), "1");
}

#[test]
fn bump_binary_names_a_dependency_with_no_move() {
    let dir = checkout();
    let out = bump(
        dir.path(),
        r#"[{"identity": "pkg:npm/acme-cli", "version": "1.3.0"}]"#,
    );
    assert_eq!(out.status.code(), Some(1));
    assert_eq!(
        String::from_utf8(out.stdout).unwrap(),
        "not moved pkg:npm/acme-cli 1.3.0: its declaration .config/headwater-watch.toml#/entry/acme-cli spells no move\n\
         headwater bump: 0 moved, 0 met, 1 not moved, 0 with a step by hand\n"
    );
    assert_eq!(commits(dir.path()), "1");
}

/// A scratch repository whose one commit holds `file`, which pins sluice,
/// at `text`, and the binding that holds sluice to timber's `stable`.
fn sluice_checkout(file: &str, text: &str) -> tempfile::TempDir {
    sluice_in(&[""], file, text)
}

/// The same, with the two files in each of `folders`, a path from the
/// repository's root.
fn sluice_in(folders: &[&str], file: &str, text: &str) -> tempfile::TempDir {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path();
    git(path, &["init", "-q"]);
    git(path, &["config", "user.name", "headwater's tests"]);
    git(path, &["config", "user.email", "tests@headwater.invalid"]);
    git(path, &["config", "commit.gpgsign", "false"]);
    for folder in folders {
        let folder = path.join(folder);
        std::fs::create_dir_all(folder.join(".config")).unwrap();
        std::fs::write(folder.join(file), text).unwrap();
        std::fs::write(
            folder.join(BINDING),
            "[[timber]]\nidentities = [\"pkg:github/boomdrivedev/sluice\"]\nchannel = \"stable\"\n",
        )
        .unwrap();
    }
    git(path, &["add", "."]);
    git(path, &["commit", "-q", "-m", "chore: sluice on stable"]);
    git(
        path,
        &["remote", "add", "origin", "https://github.com/acme/web.git"],
    );
    dir
}

/// The launch of the bump of sluice to 0.98.0.
const SLUICE: &str = r#"[{"identity": "pkg:github/boomdrivedev/sluice", "version": "0.98.0", "host-steps": "none"}]"#;

/// The binary's bump of the checkout at `repo`, asked to move sluice to
/// 0.98.0, as [`bump_beside_sluice`] runs it.
fn bump_sluice(repo: &Path, moves: &[&str]) -> (Output, Vec<String>) {
    bump_beside_sluice(repo, moves, SLUICE)
}

/// The binary's bump of the checkout at `repo` with the parameters `text`,
/// naming no drive, on a host whose drive `d1` keeps acme/web, the
/// checkout's repository, with sluice's `stable` moved to each of `moves` in
/// turn; and the drive of each question timber was asked.
fn bump_beside_sluice(repo: &Path, moves: &[&str], text: &str) -> (Output, Vec<String>) {
    let home = tempfile::tempdir().unwrap();
    let versions: Vec<(&str, &str)> = moves.iter().map(|version| (*version, "")).collect();
    let answer = support::stable_of("sluice", moves, &versions);
    let questions = support::serve(home.path(), answer);
    support::d1_keeps(home.path(), "acme/web");
    let params = tempfile::tempdir().unwrap();
    let file = params.path().join("params");
    std::fs::write(&file, text).unwrap();
    let mise = mise_that_moves();
    let path = std::env::var("PATH").unwrap();
    let out = Command::new(support::program())
        .arg("bump")
        .arg("--repo")
        .arg(repo)
        .arg(&file)
        .env("PATH", format!("{}:{path}", mise.path().display()))
        .env("XDG_STATE_HOME", home.path())
        .env("XDG_CONFIG_HOME", home.path())
        .env_remove("HEADWATER_DRIVE")
        .env_remove(CONFLICT_REVISION)
        .output()
        .unwrap();
    let drives = questions
        .try_iter()
        .map(|question| question["drive"].as_str().unwrap().to_string())
        .collect();
    (out, drives)
}

/// The checkout pins sluice at 0.98.0, and `stable` was moved back to
/// 0.97.5: the bump meets the pin, asks timber nothing, moves nothing back,
/// exits 4 and commits nothing.
#[test]
fn judged_version_binary_moves_nothing_back() {
    let dir = sluice_checkout(
        "mise.toml",
        "[tools]\n\"github:boomdrivedev/sluice\" = \"0.98.0\"\n",
    );
    let (out, drives) = bump_sluice(dir.path(), &["0.98.0", "0.97.5"]);
    assert_eq!(drives, Vec::<String>::new());
    assert_eq!(
        String::from_utf8(out.stdout).unwrap(),
        "met pkg:github/boomdrivedev/sluice: the checkout pins 0.98.0\n\
         nothing left to do: each version named is in the checkout already, its channel has left it, or a file of it is not there yet\n\
         headwater bump: 0 moved, 1 met, 0 not moved, 0 with a step by hand\n"
    );
    assert_eq!(out.status.code(), Some(4));
    assert_eq!(commits(dir.path()), "1");
    assert_eq!(git(dir.path(), &["status", "--porcelain"]), "");
}

/// A checkout whose watch list, which spells no move, pins sluice at 0.97.2,
/// under the binding that holds sluice to timber's `stable`.
fn sluice_watched() -> tempfile::TempDir {
    sluice_checkout(
        ".config/headwater-watch.toml",
        "[[entry]]\nname = \"sluice\"\npurl = \"pkg:github/boomdrivedev/sluice\"\npin = \"0.97.2\"\n",
    )
}

/// `stable` is a major ahead: the bump names sluice not moved at 0.98.0,
/// which the parameters name and it would move to, and not at 1.0.0. timber
/// is asked about the drive that keeps the checkout's repository.
#[test]
fn judged_version_binary_moves_to_the_version_named() {
    let dir = sluice_watched();
    let (out, drives) = bump_sluice(dir.path(), &["0.98.0", "1.0.0"]);
    assert_eq!(drives, vec!["d1"]);
    assert_eq!(
        String::from_utf8(out.stdout).unwrap(),
        "not moved pkg:github/boomdrivedev/sluice 0.98.0: its declaration .config/headwater-watch.toml#/entry/sluice spells no move\n\
         headwater bump: 0 moved, 0 met, 1 not moved, 0 with a step by hand\n"
    );
    assert_eq!(out.status.code(), Some(1));
    assert_eq!(commits(dir.path()), "1");
}

/// The bump of sluice from 0.97.2 with `stable` moved to each of `moves`
/// says `words` of it, asks timber once, exits 4 and changes nothing.
fn nothing_left_for_sluice(moves: &[&str], words: &str) {
    let dir = sluice_watched();
    let (out, drives) = bump_sluice(dir.path(), moves);
    assert_eq!(drives, vec!["d1"]);
    assert_eq!(
        String::from_utf8(out.stdout).unwrap(),
        format!(
            "not moved pkg:github/boomdrivedev/sluice 0.98.0: its dependency channel, timber stable, {words}, so nothing is left to do for it\n\
             nothing left to do: each version named is in the checkout already, its channel has left it, or a file of it is not there yet\n\
             headwater bump: 0 moved, 0 met, 1 not moved, 0 with a step by hand\n"
        )
    );
    assert_eq!(out.status.code(), Some(4));
    assert_eq!(commits(dir.path()), "1");
    assert_eq!(git(dir.path(), &["status", "--porcelain"]), "");
}

/// Each file under `dir` but git's own, ignored ones among them, with its
/// bytes, or with the path it names where it is a link.
fn files(dir: &Path) -> BTreeMap<PathBuf, Vec<u8>> {
    let mut held = BTreeMap::new();
    for entry in std::fs::read_dir(dir).unwrap() {
        let path = entry.unwrap().path();
        if path.is_symlink() {
            let named = std::fs::read_link(&path).unwrap();
            held.insert(path, named.into_os_string().into_encoded_bytes());
        } else if path.is_dir() {
            if !path.ends_with(".git") {
                held.extend(files(&path));
            }
        } else {
            held.insert(path.clone(), std::fs::read(&path).unwrap());
        }
    }
    held
}

/// A folder whose `mise` pins sluice at 0.98.0 in the `mise.toml` it runs
/// beside, as `mise use` would, and reaches no network.
fn mise_that_moves() -> tempfile::TempDir {
    use std::os::unix::fs::PermissionsExt;
    let dir = tempfile::tempdir().unwrap();
    let mise = dir.path().join("mise");
    let script = "#!/bin/sh\nsed 's/0\\.97\\.2/0.98.0/' mise.toml > new && mv new mise.toml\n";
    std::fs::write(&mise, script).unwrap();
    std::fs::set_permissions(&mise, std::fs::Permissions::from_mode(0o755)).unwrap();
    dir
}

/// The bump of sluice in a checkout whose `mise.toml` spells its move, and
/// whose binding `write` leaves as nothing can read it, is refused with
/// `words`: it exits 2, asks timber nothing, and leaves every file of the
/// repository as it was, the binding among them.
fn refused_for_sluice(write: impl Fn(&Path), words: &str) {
    let dir = sluice_in_mise();
    let path = dir.path();
    write(path);
    git(path, &["add", "--all"]);
    git(path, &["commit", "-q", "-m", "chore: the binding"]);
    let (before, held) = (head(path), files(path));
    let (out, drives) = bump_sluice(path, &["0.98.0"]);
    assert_eq!(files(path), held);
    assert_eq!(
        String::from_utf8(out.stdout).unwrap(),
        format!(
            "refused {words}\n\
             headwater bump: 0 moved, 0 met, 0 not moved, 0 with a step by hand\n"
        )
    );
    assert_eq!(out.status.code(), Some(2));
    assert_eq!(drives, Vec::<String>::new());
    assert_eq!(head(path), before);
    assert_eq!(git(path, &["status", "--porcelain"]), "");
}

/// A checkout whose `mise.toml`, which spells a move, pins sluice at 0.97.2.
fn sluice_in_mise() -> tempfile::TempDir {
    sluice_checkout(
        "mise.toml",
        "[tools]\n\"github:boomdrivedev/sluice\" = \"0.97.2\"\n",
    )
}

/// A binding that is refused, or is no text, names no channel, so sluice
/// would move past the one it follows: the bump says the file, its table and
/// its key, and changes no file, though the move that `mise.toml` spells would
/// run.
#[test]
fn unread_binary_a_refused_binding_moves_nothing() {
    let on_stable =
        "[[timber]]\nidentities = [\"pkg:github/boomdrivedev/sluice\"]\nchannel = \"stable\"\n";
    let under = format!("[tiers.favorites]\ncadence = \"30m\"\nidentities = []\n\n{on_stable}");
    refused_for_sluice(
        |path| std::fs::write(path.join(BINDING), &under).unwrap(),
        ".config/headwater.toml: [tiers.favorites] cadence: `30m` is under the least time, `1h`: write `1h` or more",
    );
    refused_for_sluice(
        |path| std::fs::write(path.join(BINDING), b"channel = \"\xff\"\n").unwrap(),
        ".config/headwater.toml: cannot be read: stream did not contain valid UTF-8",
    );
}

/// A link to nothing at the binding's path, or at its folder's, is no missing
/// binding: what it named may hold sluice to a channel.
#[test]
fn unread_binary_a_binding_linked_to_nothing_moves_nothing() {
    use std::os::unix::fs::symlink;
    refused_for_sluice(
        |path| {
            std::fs::remove_file(path.join(BINDING)).unwrap();
            symlink("gone.toml", path.join(BINDING)).unwrap();
        },
        ".config/headwater.toml: cannot be read: .config/headwater.toml is a link to nothing",
    );
    refused_for_sluice(
        |path| {
            std::fs::remove_dir_all(path.join(".config")).unwrap();
            symlink("gone", path.join(".config")).unwrap();
        },
        ".config/headwater.toml: cannot be read: .config is a link to nothing",
    );
}

/// react has a second declaration, which nothing can read: it alone is not
/// moved, and sluice is. The bump names the other unread declaration of npm,
/// and says nothing of the Dockerfile's, which declares an image.
#[test]
fn unread_binary_only_the_dependency_it_may_declare_is_not_moved() {
    let dir = sluice_checkout(
        "mise.toml",
        "[tools]\n\"github:boomdrivedev/sluice\" = \"0.97.2\"\n\"npm:react\" = \"18.2.0\"\n",
    );
    let path = dir.path();
    write_commit(
        path,
        "package.json",
        r#"{"dependencies": {"left-pad": "catalog:", "react": "catalog:"}}"#,
        "feat: the catalog",
    );
    write_commit(path, "Dockerfile", "FROM $BASE\n", "feat: the image");
    let react = r#"[{"identity": "pkg:npm/react", "version": "19.0.0", "host-steps": "none"},"#;
    let both = SLUICE.replacen('[', react, 1);
    let (out, drives) = bump_beside_sluice(path, &["0.98.0"], &both);
    let printed = String::from_utf8(out.stdout).unwrap();
    let report: Vec<&str> = printed.lines().filter(|l| !l.starts_with('$')).collect();
    let [beside, react, sluice, count] = report[..] else {
        panic!("{printed}")
    };
    let why = "names catalog:, neither a version of npm's registry nor a repository on GitHub";
    assert_eq!(
        beside,
        format!("unread package.json#/dependencies/left-pad (npm): left-pad {why}")
    );
    assert_eq!(
        react,
        format!("not moved pkg:npm/react 19.0.0: package.json#/dependencies/react (npm) may declare it and is unread: react {why}")
    );
    assert!(
        sluice.starts_with("moved pkg:github/boomdrivedev/sluice from 0.97.2 to 0.98.0: "),
        "{sluice}"
    );
    assert_eq!(
        count,
        "headwater bump: 1 moved, 0 met, 1 not moved, 0 with a step by hand"
    );
    assert_eq!(out.status.code(), Some(1));
    assert_eq!(drives, vec!["d1"]);
    assert_eq!(
        git(path, &["show", "--name-only", "--format=", "HEAD"]),
        "mise.toml\n"
    );
    assert_eq!(git(path, &["status", "--porcelain"]), "");
}

/// Two playgrounds pin sluice alike, and the parameters name one: the bump
/// says so, asks timber once, and moves and commits that one's pin alone.
#[test]
fn folder_binary_moves_one_of_two() {
    let dir = sluice_in(
        &["playgrounds/next", "playgrounds/beta"],
        "mise.toml",
        "[tools]\n\"github:boomdrivedev/sluice\" = \"0.97.2\"\n",
    );
    let path = dir.path();
    let beta = files(&path.join("playgrounds/beta"));
    let in_next = SLUICE.replace('}', r#", "folder": "playgrounds/next"}"#);
    let (out, drives) = bump_beside_sluice(path, &["0.98.0"], &in_next);
    assert_eq!(
        String::from_utf8(out.stdout).unwrap(),
        "folder playgrounds/next\n\
         $ mise use github:boomdrivedev/sluice@0.98.0\n\
         moved pkg:github/boomdrivedev/sluice from 0.97.2 to 0.98.0: mise use github:boomdrivedev/sluice@0.98.0\n\
         headwater bump: 1 moved, 0 met, 0 not moved, 0 with a step by hand\n"
    );
    assert_eq!(out.status.code(), Some(0));
    assert_eq!(drives, vec!["d1"]);
    assert_eq!(files(&path.join("playgrounds/beta")), beta);
    assert_eq!(commits(path), "2");
    assert_eq!(
        git(path, &["show", "--name-only", "--format=", "HEAD"]),
        "playgrounds/next/mise.toml\n"
    );
    assert_eq!(git(path, &["status", "--porcelain"]), "");
}

#[test]
fn nothing_left_binary_moved_back() {
    nothing_left_for_sluice(&["0.98.0", "0.97.5"], "moved back from 0.98.0 to 0.97.5");
}

#[test]
fn nothing_left_binary_moved_back_and_on() {
    nothing_left_for_sluice(
        &["0.98.0", "0.97.5", "0.98.1"],
        "moved back from 0.98.0 to 0.97.5, and its head is 0.98.1",
    );
}

/// One commit of `file` at `text`.
fn write_commit(dir: &Path, file: &str, text: &str, subject: &str) -> String {
    std::fs::write(dir.join(file), text).unwrap();
    git(dir, &["add", file]);
    git(dir, &["commit", "-q", "-m", subject]);
    head(dir)
}

fn head(dir: &Path) -> String {
    git(dir, &["rev-parse", "HEAD"]).trim().to_string()
}

const WATCH: &str = ".config/headwater-watch.toml";

/// The launch of the bump to 1.3.0.
const TO_1_3_0: &str =
    r#"[{"identity": "pkg:npm/acme-cli", "version": "1.3.0", "host-steps": "none"}]"#;

/// Two quick versions of acme-cli, each bumped from 1.2.0: the checkout is
/// on the branch of the bump to 1.3.0, which holds that move's commit, and
/// the base, whose revision is given, took 1.4.0. Both hold `app.rs`.
fn second_version_first() -> (tempfile::TempDir, String) {
    let dir = checkout();
    let path = dir.path();
    write_commit(path, "app.rs", "fn main() {}\n", "feat: the app");
    git(path, &["branch", "-M", "base"]);
    git(path, &["switch", "-q", "-c", "bump"]);
    write_commit(
        path,
        WATCH,
        &WATCH_LIST.replace("1.2.0", "1.3.0"),
        "chore(deps): bump acme-cli from 1.2.0 to 1.3.0",
    );
    git(path, &["switch", "-q", "base"]);
    let base = write_commit(
        path,
        WATCH,
        &WATCH_LIST.replace("1.2.0", "1.4.0"),
        "chore(deps): bump acme-cli from 1.2.0 to 1.4.0",
    );
    git(path, &["switch", "-q", "bump"]);
    (dir, base)
}

/// The newer version merged first: the bump commits the merge, finds nothing
/// left to do, and its files are the base's own.
#[test]
fn made_again_binary_second_version_merged_first() {
    let (dir, base) = second_version_first();
    let path = dir.path();
    let moved = head(path);
    let out = bump_after(path, TO_1_3_0, Some(&base));
    assert_eq!(
        String::from_utf8(out.stdout).unwrap(),
        format!(
            "took in {}: the base's copy of {WATCH}\n\
             met pkg:npm/acme-cli: the checkout pins 1.4.0\n\
             nothing left to do: each version named is in the checkout already, its channel has left it, or a file of it is not there yet\n\
             headwater bump: 0 moved, 1 met, 0 not moved, 0 with a step by hand\n",
            &base[..12]
        )
    );
    assert_eq!(out.status.code(), Some(4));
    assert_eq!(
        git(path, &["show", "-s", "--format=%P", "HEAD"]).trim(),
        format!("{moved} {base}")
    );
    assert_eq!(git(path, &["diff", &base, "HEAD"]), "");
    assert_eq!(git(path, &["status", "--porcelain"]), "");
}

/// The same, with an agent's change of another file on the branch: it is
/// then the only difference from the base, for Flume to submit.
#[test]
fn made_again_binary_a_repair_stays() {
    let (dir, base) = second_version_first();
    let path = dir.path();
    write_commit(path, "app.rs", "fn main() { mended() }\n", "fix: the app");
    let out = bump_after(path, TO_1_3_0, Some(&base));
    assert_eq!(out.status.code(), Some(4));
    assert_eq!(
        git(path, &["diff", "--name-only", &base, "HEAD"]),
        "app.rs\n"
    );
}

/// Flume names no revision: the bump merges nothing.
#[test]
fn made_again_binary_first_run_merges_nothing() {
    let (dir, _) = second_version_first();
    let path = dir.path();
    let before = head(path);
    let out = bump(path, TO_1_3_0);
    assert_eq!(
        String::from_utf8(out.stdout).unwrap(),
        "met pkg:npm/acme-cli: the checkout pins 1.3.0\n\
         nothing left to do: each version named is in the checkout already, its channel has left it, or a file of it is not there yet\n\
         headwater bump: 0 moved, 1 met, 0 not moved, 0 with a step by hand\n"
    );
    assert_eq!(out.status.code(), Some(4));
    assert_eq!(head(path), before);
}

/// Parameters out of their form are refused before the revision comes in.
#[test]
fn made_again_binary_bad_parameters_merge_nothing() {
    let (dir, base) = second_version_first();
    let path = dir.path();
    let before = head(path);
    let out = bump_after(path, "{}", Some(&base));
    assert_eq!(out.status.code(), Some(2));
    assert_eq!(head(path), before);
}

/// The base and an agent changed one line of `app.rs`: the bump names it,
/// exits 5 and leaves the branch and the checkout as they were.
#[test]
fn made_again_binary_leaves_another_conflict() {
    let (dir, _) = second_version_first();
    let path = dir.path();
    git(path, &["switch", "-q", "base"]);
    let base = write_commit(path, "app.rs", "fn main() { base() }\n", "fix: the base's");
    git(path, &["switch", "-q", "bump"]);
    let before = write_commit(path, "app.rs", "fn main() { mended() }\n", "fix: the app");
    let out = bump_after(path, TO_1_3_0, Some(&base));
    assert_eq!(
        String::from_utf8(out.stdout).unwrap(),
        format!(
            "left to an agent: the conflict with {}: app.rs is in conflict, and no move changed it\n\
             headwater bump: 0 moved, 0 met, 0 not moved, 0 with a step by hand\n",
            &base[..12]
        )
    );
    assert_eq!(out.status.code(), Some(5));
    assert_eq!(head(path), before);
    assert_eq!(git(path, &["status", "--porcelain"]), "");
    assert!(!path.join(".git/MERGE_HEAD").exists());
}
