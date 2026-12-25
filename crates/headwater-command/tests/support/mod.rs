//! The command line as a program; and timber, as a test of the binary or of its code stands in for it: its
//! answer to the question `versions`, in the form of timber's protocol 8,
//! and a serving process of the test's own on the socket of a state folder.

use std::io::{BufRead, BufReader, Write};
use std::os::unix::net::UnixListener;
use std::path::{Path, PathBuf};
use std::sync::mpsc::{channel, Receiver};

use serde_json::{json, Value};

/// The command line as a program, the example `headwater`, which cargo
/// builds in the folder beside the tests' own. Its build's name is a fixed
/// one, so a commit builds no test again.
pub fn program() -> PathBuf {
    let tests = std::env::current_exe().unwrap();
    let program = tests.ancestors().nth(2).unwrap().join("examples/headwater");
    assert!(program.is_file(), "{} is not built", program.display());
    program
}

/// timber's answer about boomdrivedev's repository `name`: its channel
/// `stable`, moved to each of `moves` in turn from 1795000000 on, a second
/// apart, and each of `versions`, by the version rules, with its notes.
pub fn stable_of(name: &str, moves: &[&str], versions: &[(&str, &str)]) -> Value {
    let at = |n: usize| 1_795_000_000 + n;
    let head = moves.len() - 1;
    let versions: Vec<Value> = versions
        .iter()
        .map(|(version, notes)| {
            let moved: Vec<Value> = moves
                .iter()
                .enumerate()
                .filter(|(_, to)| *to == version)
                .map(|(n, _)| json!({"channel": "stable", "moved_at": at(n)}))
                .collect();
            json!({"component": "repository", "version": version, "index": format!("sha256:{version}"),
                "tag": format!("v{version}"), "moves": moved,
                "notes": {"answer": "ok", "value": notes}, "runs": {"answer": "ok", "value": []}})
        })
        .collect();
    json!({"answer": "ok", "value": {"drive": "d1", "repositories": [{
        "repository": {"owner": "boomdrivedev", "name": name}, "read": "source",
        "channels": [{"component": "repository", "channel": "stable", "head": {"answer": "ok", "value":
            {"version": moves[head], "index": format!("sha256:{}", moves[head]), "moved_at": at(head)}}}],
        "versions": versions}]}})
}

/// `answer`, one of [`stable_of`]'s, where timber answers `breaking` to
/// whether its version `version` holds a breaking change.
#[allow(dead_code, reason = "the bump's tests ask of no breaking change")]
pub fn saying(mut answer: Value, version: &str, breaking: Value) -> Value {
    let versions = answer["value"]["repositories"][0]["versions"]
        .as_array_mut()
        .unwrap();
    let one = versions.iter_mut().find(|v| v["version"] == version);
    one.unwrap()["breaking"] = breaking;
    answer
}

/// timber's answer that it could not read what it was asked, with its
/// source's words `said`.
#[allow(dead_code, reason = "the bump's tests ask of no breaking change")]
pub fn unreadable(what: &str, said: &str) -> Value {
    json!({"answer": "unreadable", "unreadable": {"what": what, "said": said,
        "source": {"seam": "drive_store", "profile": "bound"}}})
}

/// A serving process of timber's on the socket of the state home `state`,
/// in place of any before it, which answers each question with `answer`;
/// and each question it reads.
pub fn serve(state: &Path, answer: Value) -> Receiver<Value> {
    let folder = state.join("timber");
    std::fs::create_dir_all(&folder).unwrap();
    let socket = folder.join("drive-store.sock");
    let _ = std::fs::remove_file(&socket);
    let listener = UnixListener::bind(socket).unwrap();
    let (asked, questions) = channel();
    std::thread::spawn(move || {
        for stream in listener.incoming() {
            let stream = stream.unwrap();
            writeln!(&stream, "{}", json!({"hello": "timber", "protocol": 8})).unwrap();
            let mut line = String::new();
            BufReader::new(&stream).read_line(&mut line).unwrap();
            asked.send(serde_json::from_str(&line).unwrap()).unwrap();
            writeln!(&stream, "{answer}").unwrap();
        }
    });
    questions
}

/// Writes the host's own `host.toml` under the configuration home `config`:
/// the drives `d1`, which keeps `repository`, and `d2`, and no default.
pub fn d1_keeps(config: &Path, repository: &str) {
    let folder = config.join("flume");
    std::fs::create_dir_all(&folder).unwrap();
    std::fs::write(
        folder.join("host.toml"),
        format!(
            "format = \"weir-host-drives/1\"\n\n[[drives]]\nid = \"d1\"\nrepositories = [\"{repository}\"]\n\n[[drives]]\nid = \"d2\"\n"
        ),
    )
    .unwrap();
}
