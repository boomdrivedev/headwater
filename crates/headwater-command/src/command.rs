//! The command line of `headwater`: what a repository depends on, and every
//! newer release of each, with upstream's notes and its level; the check
//! that holds each pin to its dependency channel; and the Boomdrive
//! plugin's adapter and bump.

use std::io::Write;
use std::path::PathBuf;
use std::process::ExitCode;

use clap::{CommandFactory, FromArgMatches, Parser, Subcommand};
use headwater_boomdrive::bump::{self, Ended, Params};
use headwater_core::reading::repository;
use headwater_core::{Onto, Options};
use headwater_lookups::{HostHttp, HostTimber};
use headwater_store::open::command_drive;
use headwater_store::{DriveStore, NotesFolder};
use time::format_description::well_known::Rfc3339;
use time::OffsetDateTime;

use crate::bump::planned;
use crate::version::{self, Build};
use crate::{ack, adapter, capture, check, render, scan};

#[derive(Parser)]
#[command(
    name = "headwater",
    version,
    about = "Every release newer than what a repository pins, with upstream's notes and how big a step it is"
)]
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
        /// The drive whose store keeps the held state, HEADWATER_DRIVE, else
        /// local, by default; and the one timber is asked about,
        /// HEADWATER_DRIVE, else the drive that keeps the checkout's
        /// repository, else the host's default, by default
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
    /// the pin of any checkout of the drive it reads, offered to each
    /// repository that takes it, in the capture contract, then the
    /// completion
    Capture {
        /// The raw place a run hands the adapter, empty, for the notes and
        /// the lookups' answers
        #[arg(long)]
        raw_dir: PathBuf,
        /// The cursor of the last run, which headwater does not need: the
        /// pin alone decides what is new
        #[arg(long)]
        cursor: Option<String>,
        /// A checkout of the drive to read, each flag one; the
        /// configuration's `repositories`, else its `repository`, else the
        /// current directory
        #[arg(long)]
        repo: Vec<PathBuf>,
        /// The drive whose store keeps the held state, the configuration's
        /// `drive`, else HEADWATER_DRIVE, else local; and the one timber is
        /// asked about, the first two of these, else the drive that keeps
        /// each checkout's repository, else the host's default
        #[arg(long)]
        drive: Option<String>,
    },
    /// Write the Boomdrive plugin's adapter onto this computer, as millpond
    /// reads one: `adapter.toml`, which names this program by the full path
    /// it was started by, and its configuration's schema beside it; and print
    /// the full path of `adapter.toml`, for `declarations` of millpond's own
    /// configuration. Run it by the path that an update keeps, such as the
    /// link in a profile's `bin`
    Adapter {
        /// The folder to write the two files into, made where there is none
        #[arg(long)]
        into: PathBuf,
    },
    /// Hold each pin of each dependency that has a dependency channel to
    /// that channel; the exit is 0 where every pin is held, 1 where one is
    /// refused or unreached or a declaration in the check's scope is unread,
    /// and 2 where the input is refused. With --base, a pin that the base
    /// holds at the same version is named and fails nothing
    Check {
        /// The checkout to read; the current directory by default
        #[arg(long, default_value = ".")]
        repo: PathBuf,
        /// Print the answer as one JSON document
        #[arg(long)]
        json: bool,
        /// The drive timber is asked about; HEADWATER_DRIVE, else the drive
        /// that keeps the checkout's repository, else the host's default,
        /// by default
        #[arg(long)]
        drive: Option<String>,
        /// The revision the change is merged into, read from the clone alone:
        /// a refused or unreached pin that it holds at the same version does
        /// not make the exit 1, save where the change moves the pin's
        /// channel or takes it out of the settings; the exit is 2 where git
        /// cannot read the revision
        #[arg(long, value_name = "REVISION", allow_hyphen_values = true)]
        base: Option<String>,
        /// The branch that the change lands on: where it is the default
        /// branch, the one that the clone's HEAD names, a bolt's channel,
        /// alpha/<name>, in the settings makes the exit 1; the exit is 2
        /// where the clone has no such branch or its HEAD names none
        #[arg(long, value_name = "BRANCH")]
        onto: Option<String>,
    },
    /// The kind headwater/bump's one script: move each dependency the
    /// parameters name to the newest version they name of it, on a timber
    /// channel the newest of those the channel holds, as the checkout spells
    /// its move, and commit each; the exit says whether the place may land
    /// with no agent: 0 where it may, 1 where a dependency was not moved, one
    /// that a declaration that cannot be read may declare among them, 2 where
    /// the parameters or the checkout were refused, a binding that cannot be
    /// read among them, 3 where a step by hand is named or notes are unread, 4
    /// where nothing is left to do, each version named being in the checkout
    /// already or left by its channel, or a file of it being not there yet,
    /// and 5 where a conflict is left to an agent.
    ///
    /// The parameters can name one folder, by the fact `folder` of each
    /// release, a path relative to --repo: the bump then goes by the pins and
    /// the settings of that folder alone, and changes no tracked file outside
    /// it.
    ///
    /// Where FLUME_CONFLICT_REVISION names a revision, the base's that the
    /// place's submission is in conflict with, the bump first merges it into
    /// the checkout's branch, with the base's copy of each file that its
    /// moves changed, and then moves each dependency again. It exits 5, the
    /// branch as it was, where another file is in conflict or a file that it
    /// moved holds another change
    Bump {
        /// The checkout to move; the current directory by default
        #[arg(long, default_value = ".")]
        repo: PathBuf,
        /// The drive timber is asked about; HEADWATER_DRIVE, else the drive
        /// that keeps the checkout's repository, else the host's default,
        /// by default
        #[arg(long)]
        drive: Option<String>,
        /// The parameters file a launch gives: a JSON list of each
        /// release's facts, which can name one folder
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

fn options(build: Build, notes_bytes: Option<usize>, disregard_acknowledgements: bool) -> Options {
    Options {
        notes_bytes: notes_bytes.filter(|n| *n > 0),
        asked_at: now(),
        headwater: build.tree.to_string(),
        disregard_acknowledgements,
    }
}

/// `headwater ack`: the acknowledgement the request asks of the checkout
/// `repo`, kept in the drive's store; why where it is refused or not kept.
fn ack(
    build: Build,
    repo: &std::path::Path,
    drive: Option<&str>,
    request: &ack::Request,
) -> Result<headwater_core::held::Acknowledgement, String> {
    let drive = command_drive(drive)?;
    let named = repository(repo)?;
    let given = ack::acknowledgement(repo, &named, request, ack::asker(repo).as_deref(), &now())?;
    ack::record(&DriveStore::of_host(drive, build.of_store()), &given)?;
    Ok(given)
}

/// Takes the revision that Flume says the place is in conflict with into the
/// checkout `repo`; nothing where it names none.
fn take_in(repo: &std::path::Path, out: &mut dyn Write) -> Result<(), bump::Stopped> {
    match std::env::var_os(bump::CONFLICT_REVISION) {
        None => Ok(()),
        Some(revision) => bump::take_in(repo, &revision.to_string_lossy(), out),
    }
}

/// The arguments of this process, read with `line` as what `--version`
/// prints after the program's name.
fn arguments(line: String) -> Cli {
    let matches = Cli::command().version(line).get_matches();
    Cli::from_arg_matches(&matches).unwrap_or_else(|error| error.exit())
}

/// Runs the command line that this process was started with, as the program
/// that `build` names, and gives the status that it exits with.
pub fn main(build: Build) -> ExitCode {
    let installed = std::env::current_exe()
        .ok()
        .and_then(|executable| version::installed(&executable));
    let cli = arguments(version::line(build, installed.as_ref()));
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
            let store = match command_drive(drive.as_deref()) {
                Ok(store) => store,
                Err(why) => {
                    eprintln!("headwater scan: {why}");
                    return ExitCode::FAILURE;
                }
            };
            let named = repository(&repo);
            let report = scan::scan(
                &repo,
                named.as_deref().map_err(String::as_str),
                scan::Lookups::of_host(drive),
                &DriveStore::of_host(store, build.of_store()),
                &NotesFolder::of_host(),
                &options(build, part, disregard_acknowledgements),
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
            let configured = match capture::configured(repo, drive) {
                Ok(read) => read,
                Err(why) => {
                    eprintln!("headwater capture: {why}");
                    return ExitCode::FAILURE;
                }
            };
            let timber = HostTimber::triggered_by(configured.event);
            let run = capture::run(
                &configured.checkouts,
                || scan::Lookups::with_timber(configured.named.clone(), &timber),
                &DriveStore::of_host(configured.store, build.of_store()),
                &NotesFolder::of_host(),
                &options(build, None, false),
            );
            match run.print(&raw_dir, &mut out) {
                Ok(()) => ExitCode::SUCCESS,
                Err(error) => {
                    eprintln!("headwater capture: {error}");
                    ExitCode::FAILURE
                }
            }
        }
        Command::Adapter { into } => match adapter::install(&into) {
            Ok(declaration) => match writeln!(out, "{}", declaration.display()) {
                Ok(()) => ExitCode::SUCCESS,
                Err(_) => ExitCode::FAILURE,
            },
            Err(why) => {
                eprintln!("headwater adapter: {why}");
                ExitCode::FAILURE
            }
        },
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
            match ack(build, &repo, drive.as_deref(), &request) {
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
        Command::Check {
            repo,
            json,
            drive,
            base,
            onto,
        } => {
            // The branch is read first, so that one that cannot be told
            // asks nothing.
            let onto = onto.map(|branch| Onto::read(&repo, &branch)).transpose();
            let checked = onto.and_then(|onto| {
                let lookups = check::Lookups::of_host(drive);
                let checked = match &base {
                    None => check::check(&repo, lookups),
                    Some(revision) => check::check_with_base(&repo, revision, lookups),
                }?;
                Ok(match onto {
                    Some(onto) => checked.landing(onto),
                    None => checked,
                })
            });
            let checked = match checked {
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
        Command::Bump {
            repo,
            drive,
            params,
        } => {
            let mut beside = Vec::new();
            let ended = match std::fs::read_to_string(&params) {
                Err(error) => Ended::Refused(format!(
                    "params: {} cannot be read: {error}",
                    params.display()
                )),
                Ok(text) => match Params::read(&text) {
                    Err(refusal) => Ended::Refused(refusal.to_string()),
                    // The revision comes in before the checkout is read, so
                    // the plan starts from the base's pins.
                    Ok(params) => match take_in(&repo, &mut out) {
                        Err(stopped) => stopped.into(),
                        // The base may have added the folder or removed it.
                        Ok(()) => match bump::folder(&repo, &params) {
                            Err(refusal) => Ended::Refused(refusal.to_string()),
                            Ok(checkout) => {
                                if let Some(folder) = &params.folder {
                                    let _ = writeln!(out, "folder {folder}");
                                }
                                match bump::read(&checkout) {
                                    Err(unread) => Ended::Refused(unread),
                                    Ok(reading) => {
                                        beside = bump::unread_beside(&params, &reading);
                                        let plan = planned(
                                            &params,
                                            &reading,
                                            &checkout,
                                            check::Lookups::of_host(drive),
                                            &HostHttp::default(),
                                            &now(),
                                        );
                                        bump::run(&plan, &checkout, &mut out)
                                    }
                                }
                            }
                        },
                    },
                },
            };
            for line in beside.into_iter().chain(ended.lines()) {
                if writeln!(out, "{line}").is_err() {
                    return ExitCode::FAILURE;
                }
            }
            ExitCode::from(ended.exit())
        }
    }
}
