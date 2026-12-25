//! `headwater capture`, the Boomdrive plugin's adapter: it reads each
//! checkout of the drive its configuration names, each as the repository
//! its clone's `origin` names, and prints one capture of each release
//! newer than the pin of any of them, offered to each repository that
//! takes it.
//!
//! The checkouts are each `--repo`, else the configuration's
//! `repositories`, else its `repository`, else the current directory. A
//! checkout that names no repository, or a second checkout of a repository
//! the run already named, is never scanned: the completion fails it by its
//! path, saying why, before every failure of a repository's report. Each
//! other checkout is scanned in order, keeping its held state in the
//! drive's store as a scan of it alone keeps it.
//!
//! A run that an event of the drive's timber store triggered is handed the
//! event's number in `CAPTURE_TRIGGER`, and names it in each question it
//! asks timber, whichever checkout the question is for.

use std::ffi::OsStr;
use std::path::{Path, PathBuf};

use headwater_boomdrive::Run;
use headwater_core::drive::RepositoryReport;
use headwater_core::notes::Notes;
use headwater_core::reading::repository;
use headwater_core::store::Store;
use headwater_core::Options;
use headwater_lookups::seams::{Http, Run as Runs};
use headwater_lookups::{github, osv, timber};
use headwater_store::open::{command_drive, DriveId};
use serde_json::Value;
use weir_capture::Failure;

use crate::scan::{self, Lookups};

/// What a run's flags and configuration give: the checkouts it reads, the
/// drive whose store keeps their held state, the drive it names, where it
/// names one, which timber is then asked about too, and the number of the
/// event that triggered it, where one did.
pub struct Configured {
    pub checkouts: Vec<PathBuf>,
    pub store: DriveId,
    pub named: Option<String>,
    pub event: Option<u64>,
}

/// The variable that hands a run the number of the event that triggered
/// it, as weir names it from its commit `cd29595e` on.
const CAPTURE_TRIGGER: &str = "CAPTURE_TRIGGER";

/// The greatest number of an event, 2^53 - 1, which each reader of JSON
/// holds whole.
const LAST_EVENT: u64 = (1 << 53) - 1;

/// The number of the event that `given`, the value of `CAPTURE_TRIGGER`,
/// names, and none where it is unset or empty. A value that is no such
/// number is refused: a run that dropped it would answer from before the
/// event.
fn event(given: Option<&OsStr>) -> Result<Option<u64>, String> {
    let Some(given) = given.filter(|value| !value.is_empty()) else {
        return Ok(None);
    };
    given
        .to_str()
        .filter(|text| text.bytes().all(|b| b.is_ascii_digit()))
        .and_then(|text| text.parse().ok())
        .filter(|number| (1..=LAST_EVENT).contains(number))
        .map(Some)
        .ok_or_else(|| {
            format!(
                "{CAPTURE_TRIGGER} is {given:?}, which is no number of an event, a whole number from 1 to {LAST_EVENT}"
            )
        })
}

/// The checkouts of [`checkouts`]; the drive the run names, the flag, else
/// the configuration's, each empty one passed over; and the store's drive,
/// that one, else `HEADWATER_DRIVE`, else `local`; and the event of
/// `CAPTURE_TRIGGER`, refused before anything is read. The configuration is
/// the JSON file `CAPTURE_CONFIG` names, and none where it names none.
pub fn configured(repos: Vec<PathBuf>, drive: Option<String>) -> Result<Configured, String> {
    let event = event(std::env::var_os(CAPTURE_TRIGGER).as_deref())?;
    let config = match std::env::var_os("CAPTURE_CONFIG") {
        None => Value::Null,
        Some(file) => {
            let file = PathBuf::from(file);
            let text = std::fs::read_to_string(&file)
                .map_err(|e| format!("CAPTURE_CONFIG {}: {e}", file.display()))?;
            serde_json::from_str(&text)
                .map_err(|e| format!("CAPTURE_CONFIG {}: not JSON: {e}", file.display()))?
        }
    };
    let named = drive.filter(|d| !d.is_empty()).or_else(|| {
        config
            .get("drive")
            .and_then(Value::as_str)
            .filter(|d| !d.is_empty())
            .map(str::to_string)
    });
    Ok(Configured {
        checkouts: checkouts(repos, &config),
        store: command_drive(named.as_deref())?,
        named,
        event,
    })
}

/// The checkouts a run reads: each of `repos`, the `--repo` flags, else
/// the configuration's `repositories`, else its `repository`, else the
/// current directory.
pub fn checkouts(repos: Vec<PathBuf>, config: &Value) -> Vec<PathBuf> {
    if !repos.is_empty() {
        return repos;
    }
    let listed: Vec<PathBuf> = config
        .get("repositories")
        .and_then(Value::as_array)
        .into_iter()
        .flatten()
        .filter_map(Value::as_str)
        .map(PathBuf::from)
        .collect();
    if !listed.is_empty() {
        return listed;
    }
    match config.get("repository").and_then(Value::as_str) {
        Some(one) => vec![PathBuf::from(one)],
        None => vec![PathBuf::from(".")],
    }
}

/// A checkout and the repository of the drive its clone's `origin` names.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Named {
    pub checkout: PathBuf,
    pub repository: String,
}

/// Each checkout named by its repository, in order, and each that cannot
/// be: one that names no repository, failed with why, and a second
/// checkout of a repository already named, failed naming the repository
/// and the checkout read for it. A failure's `what` is the checkout's path.
pub fn named(checkouts: &[PathBuf]) -> (Vec<Named>, Vec<Failure>) {
    let mut named: Vec<Named> = Vec::new();
    let mut failed = Vec::new();
    for checkout in checkouts {
        let what = checkout.display().to_string();
        match repository(checkout) {
            Err(why) => failed.push(Failure { what, why }),
            Ok(repository) => match named.iter().find(|n| n.repository == repository) {
                Some(first) => failed.push(Failure {
                    what,
                    why: format!(
                        "a second checkout of {repository}, which the run reads at {}",
                        first.checkout.display()
                    ),
                }),
                None => named.push(Named {
                    checkout: checkout.clone(),
                    repository,
                }),
            },
        }
    }
    (named, failed)
}

/// The run over `checkouts`: each named checkout scanned in order with the
/// lookups `lookups` gives it, against one store of the run's drive, then
/// the plugin's run of their reports, each checkout's failure first among
/// its failures.
pub fn run<G, S, R, H, O>(
    checkouts: &[PathBuf],
    mut lookups: impl FnMut() -> Lookups<G, S, R, H, O>,
    store: &dyn Store,
    notes: &dyn Notes,
    options: &Options,
) -> Run
where
    G: github::GraphQl,
    S: timber::VersionsSource,
    R: Runs,
    H: Http,
    O: osv::OsvApi,
{
    let (named, failed) = named(checkouts);
    let reports: Vec<RepositoryReport> = named
        .into_iter()
        .map(|n| RepositoryReport {
            report: scan::scan(
                Path::new(&n.checkout),
                Ok(&n.repository),
                lookups(),
                store,
                notes,
                options,
            ),
            repository: n.repository,
        })
        .collect();
    let mut run = headwater_boomdrive::run(&reports);
    run.failed.splice(0..0, failed);
    run
}
