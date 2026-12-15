//! `headwater`: what a repository depends on, and every newer release of
//! each, with upstream's notes and its level; the check that holds each
//! pin to its dependency channel; and the Boomdrive plugin's adapter and
//! bump.

use std::io::Write;
use std::path::PathBuf;
use std::process::ExitCode;

use clap::{Parser, Subcommand};
use headwater::{ack, check, render, scan};
use headwater_boomdrive::bump::{self, Ended, Params};
use headwater_core::reading::repository;
use headwater_core::{read_repository, Options};
use headwater_lookups::channels::Channels;
use headwater_lookups::git::Branches;
use headwater_store::open::command_drive;
use headwater_store::{DriveStore, NotesFolder};
use time::format_description::well_known::Rfc3339;
use time::OffsetDateTime;

/// What `--version` says after the binary's name: the revision it was
/// built from and the build that made it, never a version, as the
/// family's binaries say
/// (a-build-names-its-revision-and-takes-nothing-from-outside-its-tree).
const VERSION_LINE: &str = concat!(
    "revision ",
    env!("HEADWATER_REVISION"),
    ", built by ",
    env!("HEADWATER_BUILD")
);

#[derive(Parser)]
#[command(name = "headwater", version = VERSION_LINE, about = "Every release newer than what a repository pins, with upstream's notes and how big a step it is")]
struct Cli {
    #[command(subcommand)]
    command: Command,
}

#[derive(Subcommand)]
enum Command {
    /// Read the repository's dependencies, ask where each is published, and
    /// report every newer release with its level and notes
    Scan {
        /// The checkout to read; the current directory by default
        #[arg(long, default_value = ".")]
        repo: PathBuf,
        /// Print the answer as one JSON document
        #[arg(long)]
        json: bool,
        /// The leading portion of each release's notes to give, in bytes,
        /// cut at a line's end; 0 gives them whole. Whole in JSON, 600
        /// bytes for a person, by default
        #[arg(long)]
        notes_bytes: Option<usize>,
        /// The drive whose store keeps the held state; HEADWATER_DRIVE, else
        /// local, by default
        #[arg(long)]
        drive: Option<String>,
        /// Give the report the pins alone decide: every release held as
        /// though no acknowledgement had been given
        #[arg(long)]
        disregard_acknowledgements: bool,
    },
    /// Give one release of one dependency a person's word: dismissed,
    /// skipped until a newer release is listed, or the word before it
    /// withdrawn
    Ack {
        /// The release, `<identity>@<version>`, as `pkg:npm/lodash@4.17.21`
        release: String,
        /// Leave the release out of every report
        #[arg(long)]
        dismiss: bool,
        /// Leave the release out until a newer release, not withdrawn, is
        /// listed
        #[arg(long)]
        skip: bool,
        /// Take back the word given before on the release
        #[arg(long)]
        withdraw: bool,
        /// Who gives the word; git's user.name and user.email in the
        /// checkout by default
        #[arg(long)]
        by: Option<String>,
        /// The checkout that declares the dependency; the current
        /// directory by default
        #[arg(long, default_value = ".")]
        repo: PathBuf,
        /// The drive whose store keeps the held state; HEADWATER_DRIVE, else
        /// local, by default
        #[arg(long)]
        drive: Option<String>,
        /// Print what was kept as one JSON document
        #[arg(long)]
        json: bool,
    },
    /// The Boomdrive plugin's adapter: one capture per release newer than
    /// its pin, in the capture contract, then the completion
    Capture {
        /// The raw place a run hands the adapter, empty, for the notes and
        /// the lookups' answers
        #[arg(long)]
        raw_dir: PathBuf,
        /// The cursor of the last run, which headwater does not need: the
        /// pin alone decides what is new
        #[arg(long)]
        cursor: Option<String>,
        /// The checkout to read; the configuration's `repository`, or the
        /// current directory
        #[arg(long)]
        repo: Option<PathBuf>,
        /// The drive whose store keeps the held state; the configuration's
        /// `drive`, else HEADWATER_DRIVE, else local
        #[arg(long)]
        drive: Option<String>,
    },
    /// Hold each pin of each dependency that has a dependency channel to
    /// that channel; the exit is 0 where every pin is held, 1 where one is
    /// refused or unreached, and 2 where the input is refused
    Check {
        /// The checkout to read; the current directory by default
        #[arg(long, default_value = ".")]
        repo: PathBuf,
        /// Print the answer as one JSON document
        #[arg(long)]
        json: bool,
    },
    /// The kind headwater/bump's one script: move each dependency the
    /// parameters name to its release, as the checkout spells its move,
    /// and commit each; the exit says whether the place may land with no
    /// agent
    Bump {
        /// The checkout to move; the current directory by default
        #[arg(long, default_value = ".")]
        repo: PathBuf,
        /// The parameters file a launch gives: a JSON list of each
        /// release's facts
        params: PathBuf,
    },
}

fn now() -> String {
    OffsetDateTime::now_utc()
        .replace_nanosecond(0)
        .ok()
        .and_then(|t| t.format(&Rfc3339).ok())
        .unwrap_or_default()
}

fn options(notes_bytes: Option<usize>, disregard_acknowledgements: bool) -> Options {
    Options {
        notes_bytes: notes_bytes.filter(|n| *n > 0),
        asked_at: now(),
        headwater: env!("HEADWATER_REVISION").to_string(),
        disregard_acknowledgements,
    }
}

/// `headwater ack`: the acknowledgement the request asks of the checkout
/// `repo`, kept in the drive's store; why where it is refused or not kept.
fn ack(
    repo: &std::path::Path,
    drive: Option<&str>,
    request: &ack::Request,
) -> Result<headwater_core::held::Acknowledgement, String> {
    let drive = command_drive(drive)?;
    let named = repository(repo)?;
    let given = ack::acknowledgement(repo, &named, request, ack::asker(repo).as_deref(), &now())?;
    ack::record(&DriveStore::of_host(drive), &given)?;
    Ok(given)
}

/// What a capture run reads and where it keeps its held state: the
/// checkout, the flag, else the configuration file CAPTURE_CONFIG names,
/// `{"repository": "<path>", "drive": "<drive>"}`, else here; and the
/// drive, the flag, else the configuration's, each empty one passed over,
/// else `HEADWATER_DRIVE`, else `local`.
fn capture_config(
    repo: Option<PathBuf>,
    drive: Option<String>,
) -> Result<(PathBuf, headwater_store::open::DriveId), String> {
    let config = match std::env::var_os("CAPTURE_CONFIG") {
        None => serde_json::Value::Null,
        Some(file) => {
            let text = std::fs::read_to_string(&file)
                .map_err(|e| format!("CAPTURE_CONFIG {}: {e}", PathBuf::from(&file).display()))?;
            serde_json::from_str(&text).map_err(|e| {
                format!(
                    "CAPTURE_CONFIG {}: not JSON: {e}",
                    PathBuf::from(&file).display()
                )
            })?
        }
    };
    let text = |key: &str| config.get(key).and_then(|v| v.as_str()).map(str::to_string);
    let repo = repo
        .or_else(|| text("repository").map(PathBuf::from))
        .unwrap_or_else(|| PathBuf::from("."));
    let named = drive
        .filter(|d| !d.is_empty())
        .or_else(|| text("drive").filter(|d| !d.is_empty()));
    Ok((repo, command_drive(named.as_deref())?))
}

/// `plan` with each move of a dependency that has a dependency channel
/// held to the channel's head, each channel asked once; nothing is asked
/// where no planned move has one.
fn held_to_heads(
    plan: bump::Plan,
    reading: &headwater_core::Reading,
    repo: &std::path::Path,
) -> bump::Plan {
    let asked = bump::asks(&plan, reading);
    if asked.is_empty() {
        return plan;
    }
    let lookups = check::Lookups::default();
    let channels = Channels {
        timber: lookups.timber,
        branches: Branches::new(lookups.run, repo),
    };
    let answers = channels.ask(&asked);
    let heads: Vec<bump::Head> = asked
        .into_iter()
        .map(|asked| bump::Head {
            head: answers.head(&asked.identity, &asked.channel),
            identity: asked.identity,
            channel: asked.channel,
        })
        .collect();
    bump::hold_to_heads(plan, &heads)
}

fn main() -> ExitCode {
    let cli = Cli::parse();
    let mut out = std::io::stdout().lock();
    match cli.command {
        Command::Scan {
            repo,
            json,
            notes_bytes,
            drive,
            disregard_acknowledgements,
        } => {
            let part = if json {
                notes_bytes
            } else {
                Some(notes_bytes.unwrap_or(600))
            };
            let drive = match command_drive(drive.as_deref()) {
                Ok(drive) => drive,
                Err(why) => {
                    eprintln!("headwater scan: {why}");
                    return ExitCode::FAILURE;
                }
            };
            let named = repository(&repo);
            let report = scan::scan(
                &repo,
                named.as_deref().map_err(String::as_str),
                scan::Lookups::default(),
                &DriveStore::of_host(drive),
                &NotesFolder::of_host(),
                &options(part, disregard_acknowledgements),
            );
            let written = if json {
                serde_json::to_writer_pretty(&mut out, &report)
                    .map_err(std::io::Error::other)
                    .and_then(|()| writeln!(out))
            } else {
                write!(out, "{}", render::text(&report))
            };
            match written {
                Ok(()) => ExitCode::SUCCESS,
                Err(_) => ExitCode::FAILURE,
            }
        }
        Command::Capture {
            raw_dir,
            cursor: _,
            repo,
            drive,
        } => {
            let (repo, drive) = match capture_config(repo, drive) {
                Ok(read) => read,
                Err(why) => {
                    eprintln!("headwater capture: {why}");
                    return ExitCode::FAILURE;
                }
            };
            let named = repository(&repo);
            let report = scan::scan(
                &repo,
                named.as_deref().map_err(String::as_str),
                scan::Lookups::default(),
                &DriveStore::of_host(drive),
                &NotesFolder::of_host(),
                &options(None, false),
            );
            let run = headwater_boomdrive::run(&[headwater_core::drive::RepositoryReport {
                repository: named.unwrap_or_default(),
                report,
            }]);
            match run.print(&raw_dir, &mut out) {
                Ok(()) => ExitCode::SUCCESS,
                Err(error) => {
                    eprintln!("headwater capture: {error}");
                    ExitCode::FAILURE
                }
            }
        }
        Command::Ack {
            release,
            dismiss,
            skip,
            withdraw,
            by,
            repo,
            drive,
            json,
        } => {
            use headwater_core::held::Word;
            let words = [
                (dismiss, Word::Dismissed),
                (skip, Word::Skipped),
                (withdraw, Word::Withdrawn),
            ]
            .into_iter()
            .filter_map(|(given, word)| given.then_some(word))
            .collect();
            let request = ack::Request { release, words, by };
            match ack(&repo, drive.as_deref(), &request) {
                Ok(given) => {
                    let written = if json {
                        serde_json::to_writer_pretty(&mut out, &given)
                            .map_err(std::io::Error::other)
                            .and_then(|()| writeln!(out))
                    } else {
                        writeln!(
                            out,
                            "{}: {}@{} {} by {} at {}",
                            given.repository,
                            given.identity,
                            given.version,
                            given.word.as_str(),
                            given.by,
                            given.at
                        )
                    };
                    match written {
                        Ok(()) => ExitCode::SUCCESS,
                        Err(_) => ExitCode::FAILURE,
                    }
                }
                Err(why) => {
                    eprintln!("headwater ack: {why}");
                    ExitCode::FAILURE
                }
            }
        }
        Command::Check { repo, json } => {
            let checked = match check::check(&repo, check::Lookups::default()) {
                Ok(checked) => checked,
                Err(refused) => {
                    eprintln!("headwater check: {refused}");
                    return ExitCode::from(2);
                }
            };
            let rendered = if json {
                check::json(&checked)
            } else {
                check::text(&checked)
            };
            if write!(out, "{rendered}").is_err() {
                return ExitCode::FAILURE;
            }
            if checked.passed() {
                ExitCode::SUCCESS
            } else {
                ExitCode::from(1)
            }
        }
        Command::Bump { repo, params } => {
            let ended = match std::fs::read_to_string(&params) {
                Err(error) => Ended::Refused(format!(
                    "params: {} cannot be read: {error}",
                    params.display()
                )),
                Ok(text) => match Params::read(&text) {
                    Err(refusal) => Ended::Refused(refusal.to_string()),
                    Ok(params) => {
                        let reading = read_repository(&repo);
                        let plan = held_to_heads(bump::plan(&params, &reading), &reading, &repo);
                        bump::run(&plan, &repo, &mut out)
                    }
                },
            };
            for line in ended.lines() {
                if writeln!(out, "{line}").is_err() {
                    return ExitCode::FAILURE;
                }
            }
            ExitCode::from(ended.exit())
        }
    }
}
