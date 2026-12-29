//! The seams the package-manager lookups and deps.dev reach the world
//! through, each with its real form and a recorded one that tests replay,
//! so no test starts a package manager or reaches the network.
//!
//! - [`Run`]: a program, its arguments, its environment's additions and
//!   its working directory, to what it printed, that it is not found, or
//!   that it was stopped. [`HostRun`] runs it on the asker's host through
//!   `weir_bounded::output`, at the family's limit for a try.
//! - [`Http`]: a URL and its headers, to the status and the body, or why
//!   none came; or to the status alone, no body read. [`HostHttp`] asks it
//!   with `ureq` over rustls, the whole call bounded by the same limit.
//! - [`Recorded`]: both, answering from the files under one directory,
//!   each named by the call's key, and keeping every call it was asked,
//!   with its directory, its headers or its environment's additions.

use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::Mutex;

use serde_json::Value;
use sha2::{Digest, Sha256};
use weir_bounded::{Halt, Stopped, TRY_FOR};

/// What a command answered.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Ran {
    /// It ran to its end: whether it succeeded, and what it printed.
    Ended {
        success: bool,
        stdout: Vec<u8>,
        stderr: Vec<u8>,
    },
    /// Its program is not found on the asker's path.
    NotFound,
    /// It was stopped, in these words: which call, and after how long.
    Stopped(String),
}

/// Whatever runs a command for a lookup.
pub trait Run: Sync {
    /// `program` with `args`, in `dir`, the asker's environment as given
    /// with `env` added.
    fn run(&self, program: &str, args: &[&str], dir: &Path, env: &[(&str, &str)]) -> Ran;
}

impl<T: Run + ?Sized> Run for &T {
    fn run(&self, program: &str, args: &[&str], dir: &Path, env: &[(&str, &str)]) -> Ran {
        (**self).run(program, args, dir, env)
    }
}

/// The asker's host: each command run in a process group of its own, to
/// the family's limit for a try.
#[derive(Clone, Debug, Default)]
pub struct HostRun;

impl Run for HostRun {
    fn run(&self, program: &str, args: &[&str], dir: &Path, env: &[(&str, &str)]) -> Ran {
        let mut command = Command::new(program);
        command
            .args(args)
            .current_dir(dir)
            .envs(env.iter().copied())
            .stdin(std::process::Stdio::null());
        let call = format!("`{}`", line(program, args));
        match weir_bounded::output(&mut command, TRY_FOR, &Halt::default()) {
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => Ran::NotFound,
            Err(error) => Ran::Ended {
                success: false,
                stdout: vec![],
                stderr: format!("{call} could not start: {error}").into_bytes(),
            },
            Ok(ended) => match ended.stopped {
                Some(Stopped::AtLimit) => {
                    Ran::Stopped(weir_bounded::stopped(&call, program, TRY_FOR))
                }
                Some(Stopped::Halted) => Ran::Stopped(weir_bounded::halted(&call, program)),
                None => Ran::Ended {
                    success: ended.status.is_some_and(|s| s.success()),
                    stdout: ended.stdout,
                    stderr: ended.stderr,
                },
            },
        }
    }
}

/// How many identities a lookup asks at once, each call bounded on its
/// own.
pub const AT_ONCE: usize = 8;

/// `f` of each item, [`AT_ONCE`] at a time in scoped threads, in the
/// items' order.
pub fn at_once<T: Sync, R: Send>(items: &[T], f: impl Fn(&T) -> R + Sync) -> Vec<R> {
    let mut answers = Vec::with_capacity(items.len());
    for chunk in items.chunks(AT_ONCE) {
        std::thread::scope(|scope| {
            let running: Vec<_> = chunk.iter().map(|item| scope.spawn(|| f(item))).collect();
            for one in running {
                match one.join() {
                    Ok(answer) => answers.push(answer),
                    Err(panic) => std::panic::resume_unwind(panic),
                }
            }
        });
    }
    answers
}

/// A command as a person writes it.
pub fn line(program: &str, args: &[&str]) -> String {
    std::iter::once(program)
        .chain(args.iter().copied())
        .collect::<Vec<_>>()
        .join(" ")
}

/// What an HTTP request answered.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Answer {
    pub status: u16,
    pub body: Vec<u8>,
}

/// Whatever asks a URL for a lookup.
pub trait Http: Sync {
    /// `url` asked with `headers`: its status and body, or why none came.
    fn get(&self, url: &str, headers: &[(&str, &str)]) -> Result<Answer, String>;
    /// `url` asked by GET, following each redirect: the last status, with
    /// no body read, or why none came.
    fn status(&self, url: &str) -> Result<u16, String>;
}

impl<T: Http + ?Sized> Http for &T {
    fn get(&self, url: &str, headers: &[(&str, &str)]) -> Result<Answer, String> {
        (**self).get(url, headers)
    }

    fn status(&self, url: &str) -> Result<u16, String> {
        (**self).status(url)
    }
}

/// The most of a body read.
const MOST_BODY: u64 = 64 * 1024 * 1024;

/// `ureq` over rustls, its whole call bounded by the family's limit for a
/// try.
#[derive(Clone, Debug)]
pub struct HostHttp {
    agent: ureq::Agent,
}

impl Default for HostHttp {
    fn default() -> HostHttp {
        let config = ureq::Agent::config_builder()
            .timeout_global(Some(TRY_FOR))
            .http_status_as_error(false)
            // The agent names headwater and its home, and no version: a
            // build carries none.
            .user_agent("headwater (+https://github.com/boomdrivedev/headwater)")
            .build();
        HostHttp {
            agent: config.into(),
        }
    }
}

/// Why `url` gave no answer.
fn unanswered(url: &str, error: ureq::Error) -> String {
    match error {
        ureq::Error::Timeout(_) => weir_bounded::stopped(&format!("GET {url}"), url, TRY_FOR),
        error => format!("GET {url} gave no answer: {error}"),
    }
}

impl Http for HostHttp {
    fn get(&self, url: &str, headers: &[(&str, &str)]) -> Result<Answer, String> {
        let mut request = self.agent.get(url);
        for (name, value) in headers {
            request = request.header(*name, *value);
        }
        let stopped = |error| unanswered(url, error);
        let mut response = request.call().map_err(stopped)?;
        let status = response.status().as_u16();
        let body = response
            .body_mut()
            .with_config()
            .limit(MOST_BODY)
            .read_to_vec()
            .map_err(stopped)?;
        Ok(Answer { status, body })
    }

    /// The response is dropped with its body unread, which closes the
    /// connection.
    fn status(&self, url: &str) -> Result<u16, String> {
        let response = self
            .agent
            .get(url)
            .call()
            .map_err(|error| unanswered(url, error))?;
        Ok(response.status().as_u16())
    }
}

/// The name of a call's recorded answer: the call with every character but
/// a letter, a digit, `.` and `-` written `_`, cut and given its digest
/// where it is long.
pub fn key(call: &str) -> String {
    let plain: String = call
        .chars()
        .map(|c| {
            if c.is_ascii_alphanumeric() || matches!(c, '.' | '-') {
                c
            } else {
                '_'
            }
        })
        .collect();
    if plain.len() <= 120 {
        return plain;
    }
    let digest: String = Sha256::digest(call.as_bytes())
        .iter()
        .take(8)
        .map(|b| format!("{b:02x}"))
        .collect();
    format!("{}-{digest}", &plain[..80])
}

/// A call, with each pair it was given: a request's URL and headers, or a
/// command and its environment's additions.
pub type Call = (String, Vec<(String, String)>);

/// Answers recorded under one directory: each call's answer in
/// `<lookup>/<key>.json` of any lookup's directory beneath it. A command's
/// is `{"exit": 0, "stdout": …, "stderr": "…"}`, or `{"not_found": true}`,
/// or `{"stopped": "…"}`; a request's `{"status": 200, "body": …}`, or
/// `{"error": "…"}`. Where `stdout` or `body` is not a string, it is that
/// JSON as written. A call with no recorded answer fails the test that
/// made it.
#[derive(Debug)]
pub struct Recorded {
    root: PathBuf,
    /// Every command run, as a person writes it, with its directory.
    pub runs: Mutex<Vec<(String, PathBuf)>>,
    /// Every URL asked, with its headers.
    pub requests: Mutex<Vec<Call>>,
    /// Every command run, as a person writes it, with its environment's
    /// additions.
    pub environments: Mutex<Vec<Call>>,
}

impl Recorded {
    pub fn new(root: impl Into<PathBuf>) -> Recorded {
        Recorded {
            root: root.into(),
            runs: Mutex::default(),
            requests: Mutex::default(),
            environments: Mutex::default(),
        }
    }

    /// The recorded answer to `call`, from any lookup's directory.
    fn answer(&self, call: &str) -> Value {
        let name = format!("{}.json", key(call));
        let found = std::fs::read_dir(&self.root)
            .into_iter()
            .flatten()
            .filter_map(Result::ok)
            .map(|entry| entry.path().join(&name))
            .find(|path| path.is_file())
            .unwrap_or_else(|| {
                panic!(
                    "no answer to `{call}` is recorded as {name} under {}",
                    self.root.display()
                )
            });
        let text = std::fs::read_to_string(&found).expect("a recorded answer reads");
        serde_json::from_str(&text)
            .unwrap_or_else(|e| panic!("{} is not JSON: {e}", found.display()))
    }

    /// The commands run, as a person writes them.
    pub fn ran(&self) -> Vec<String> {
        self.runs
            .lock()
            .expect("no test panicked holding it")
            .iter()
            .map(|(line, _)| line.clone())
            .collect()
    }

    /// The URLs asked.
    pub fn asked(&self) -> Vec<String> {
        self.requests
            .lock()
            .expect("no test panicked holding it")
            .iter()
            .map(|(url, _)| url.clone())
            .collect()
    }
}

/// A recorded text: a string as it is, any other JSON as written.
fn bytes(value: Option<&Value>) -> Vec<u8> {
    match value {
        None | Some(Value::Null) => vec![],
        Some(Value::String(text)) => text.clone().into_bytes(),
        Some(other) => other.to_string().into_bytes(),
    }
}

impl Run for Recorded {
    fn run(&self, program: &str, args: &[&str], dir: &Path, env: &[(&str, &str)]) -> Ran {
        let call = line(program, args);
        self.runs
            .lock()
            .expect("no test panicked holding it")
            .push((call.clone(), dir.to_path_buf()));
        self.environments
            .lock()
            .expect("no test panicked holding it")
            .push((
                call.clone(),
                env.iter()
                    .map(|(n, v)| (n.to_string(), v.to_string()))
                    .collect(),
            ));
        let answer = self.answer(&call);
        if answer.get("not_found").and_then(Value::as_bool) == Some(true) {
            return Ran::NotFound;
        }
        if let Some(words) = answer.get("stopped").and_then(Value::as_str) {
            return Ran::Stopped(words.to_string());
        }
        Ran::Ended {
            success: answer.get("exit").and_then(Value::as_i64) == Some(0),
            stdout: bytes(answer.get("stdout")),
            stderr: bytes(answer.get("stderr")),
        }
    }
}

impl Http for Recorded {
    fn get(&self, url: &str, headers: &[(&str, &str)]) -> Result<Answer, String> {
        self.requests
            .lock()
            .expect("no test panicked holding it")
            .push((
                url.to_string(),
                headers
                    .iter()
                    .map(|(n, v)| (n.to_string(), v.to_string()))
                    .collect(),
            ));
        let answer = self.answer(url);
        if let Some(error) = answer.get("error").and_then(Value::as_str) {
            return Err(error.to_string());
        }
        Ok(Answer {
            status: answer
                .get("status")
                .and_then(Value::as_u64)
                .and_then(|s| u16::try_from(s).ok())
                .unwrap_or(200),
            body: bytes(answer.get("body")),
        })
    }

    fn status(&self, url: &str) -> Result<u16, String> {
        self.get(url, &[]).map(|answer| answer.status)
    }
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;

    #[test]
    fn forty_three_a_recorded_runner_answers_by_its_arguments() {
        let root = tempfile::tempdir().unwrap();
        let npm = root.path().join("npm");
        std::fs::create_dir(&npm).unwrap();
        let react = "npm view react time versions --json";
        std::fs::write(
            npm.join(format!("{}.json", key(react))),
            json!({"exit": 0, "stdout": {"versions": ["18.3.1"]}, "stderr": ""}).to_string(),
        )
        .unwrap();
        let gone = "npm view left-padd time versions --json";
        std::fs::write(
            npm.join(format!("{}.json", key(gone))),
            json!({"exit": 1, "stdout": "", "stderr": "npm error code E404"}).to_string(),
        )
        .unwrap();
        let stopped = "npm view slow time versions --json";
        std::fs::write(
            npm.join(format!("{}.json", key(stopped))),
            json!({"stopped": "`npm view slow` was stopped"}).to_string(),
        )
        .unwrap();

        let recorded = Recorded::new(root.path());
        let here = Path::new("/work/checkout");
        let args = |name: &'static str| ["view", name, "time", "versions", "--json"];
        assert_eq!(
            recorded.run("npm", &args("react"), here, &[]),
            Ran::Ended {
                success: true,
                stdout: br#"{"versions":["18.3.1"]}"#.to_vec(),
                stderr: vec![],
            }
        );
        assert!(matches!(
            recorded.run("npm", &args("left-padd"), here, &[]),
            Ran::Ended { success: false, stderr, .. } if stderr == b"npm error code E404"
        ));
        assert!(matches!(
            recorded.run("npm", &args("slow"), here, &[]),
            Ran::Stopped(_)
        ));
        assert_eq!(recorded.ran(), vec![react, gone, stopped]);
        assert_eq!(recorded.runs.lock().unwrap()[0].1, here);
    }

    /// Each command and each request is bounded by the family's limit for a
    /// try, thirty seconds.
    #[test]
    fn sixty_four_a_try_is_bounded_at_thirty_seconds() {
        assert_eq!(TRY_FOR, std::time::Duration::from_secs(30));
    }

    /// A lookup asks up to eight identities at once, and gives their
    /// answers in the items' order.
    #[test]
    fn sixty_five_eight_at_once_in_order() {
        use std::sync::atomic::{AtomicUsize, Ordering};
        let now = AtomicUsize::new(0);
        let most = AtomicUsize::new(0);
        let items: Vec<usize> = (0..20).collect();
        let answers = at_once(&items, |item| {
            let running = now.fetch_add(1, Ordering::SeqCst) + 1;
            most.fetch_max(running, Ordering::SeqCst);
            std::thread::sleep(std::time::Duration::from_millis(20));
            now.fetch_sub(1, Ordering::SeqCst);
            item * 2
        });
        assert_eq!(answers, items.iter().map(|i| i * 2).collect::<Vec<_>>());
        let most = most.load(Ordering::SeqCst);
        assert!((2..=AT_ONCE).contains(&most), "{most} ran at once");
    }

    #[test]
    fn a_long_call_is_keyed_by_its_digest() {
        let long = format!("go list -m -retracted -json {}", "m@v1.0.0 ".repeat(40));
        let key = key(&long);
        assert!(key.len() <= 120);
        assert!(key.starts_with("go_list_-m_-retracted_-json_m_v1.0.0_"));
        assert_eq!(
            super::key("https://pypi.org/simple/fastapi/"),
            "https___pypi.org_simple_fastapi_"
        );
    }

    #[test]
    fn a_program_not_on_the_path_is_not_found() {
        let ran = HostRun.run(
            "headwater-no-such-program",
            &["--version"],
            Path::new("."),
            &[],
        );
        assert_eq!(ran, Ran::NotFound);
    }

    /// A server of the test's own, which gives each request's first line to
    /// `answer`, writes what that gives, and holds the connection open for
    /// the next: its address.
    fn server(answer: fn(&str) -> String) -> String {
        use std::io::{BufRead, BufReader, Write};
        let listener = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
        let address = format!("http://{}", listener.local_addr().unwrap());
        std::thread::spawn(move || {
            for stream in listener.incoming() {
                std::thread::spawn(move || {
                    let mut stream = stream.unwrap();
                    let mut lines = BufReader::new(stream.try_clone().unwrap()).lines();
                    while let Some(Ok(request)) = lines.next() {
                        // The headers, up to the empty line that ends them.
                        while lines.next().is_some_and(|l| l.is_ok_and(|l| !l.is_empty())) {}
                        if stream.write_all(answer(&request).as_bytes()).is_err() {
                            break;
                        }
                    }
                });
            }
        });
        address
    }

    #[test]
    fn status_is_asked_by_get() {
        let server = server(|request| {
            let status = if request.starts_with("GET /file ") {
                "200 OK"
            } else {
                "404 Not Found"
            };
            format!("HTTP/1.1 {status}\r\nContent-Length: 0\r\n\r\n")
        });
        let http = HostHttp::default();
        assert_eq!(http.status(&format!("{server}/file")), Ok(200));
        assert_eq!(http.status(&format!("{server}/other")), Ok(404));
    }

    #[test]
    fn status_follows_a_redirect_by_get() {
        let server = server(|request| {
            match request {
                "GET /file HTTP/1.1" => {
                    "HTTP/1.1 302 Found\r\nLocation: /stored\r\nContent-Length: 0\r\n\r\n"
                }
                "GET /stored HTTP/1.1" => "HTTP/1.1 200 OK\r\nContent-Length: 0\r\n\r\n",
                _ => "HTTP/1.1 404 Not Found\r\nContent-Length: 0\r\n\r\n",
            }
            .to_string()
        });
        assert_eq!(
            HostHttp::default().status(&format!("{server}/file")),
            Ok(200)
        );
    }

    /// The server announces one gigabyte, sends none of it and holds the
    /// connection open, so an answer that waited for the body would come
    /// only as a timeout, which is no status.
    #[test]
    fn status_reads_no_body() {
        let server =
            server(|_| "HTTP/1.1 200 OK\r\nContent-Length: 1073741824\r\n\r\n".to_string());
        assert_eq!(
            HostHttp::default().status(&format!("{server}/file")),
            Ok(200)
        );
    }
}
