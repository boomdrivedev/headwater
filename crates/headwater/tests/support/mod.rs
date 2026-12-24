//! timber, as a test of the binary or of its code stands in for it: its
//! answer to the question `versions`, in the form of timber's protocol 8,
//! and a serving process of the test's own on the socket of a state folder.

use std::io::{BufRead, BufReader, Write};
use std::os::unix::net::UnixListener;
use std::path::Path;
use std::sync::mpsc::{channel, Receiver};

use serde_json::{json, Value};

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

/// A serving process of timber's on the socket of the state home `state`,
/// which answers each question with `answer`; and each question it reads.
pub fn serve(state: &Path, answer: Value) -> Receiver<Value> {
    let folder = state.join("timber");
    std::fs::create_dir_all(&folder).unwrap();
    let listener = UnixListener::bind(folder.join("drive-store.sock")).unwrap();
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
