//! `headwater ack`: a person's word on one release of one dependency the
//! checkout declares, `dismissed`, `skipped` or `withdrawn`, recorded as
//! one event of the repository's held state at the version read, and only
//! on an explicit request (20, 24, 60). It reaches no lookup. The release
//! is named by its one identity, the version in its dependency's normal
//! spelling (10), and the acknowledgement names who gives it, as `--by`
//! names them or as git names the asker, never authenticated.

use std::path::Path;
use std::process::Command;

use headwater_core::held::{Acknowledgement, Recorded, Word};
use headwater_core::store::{Store, WriteError};
use headwater_core::{read_repository, Identity};
use serde::Deserialize;

/// How many times an acknowledgement is read and recorded before it gives
/// up on a held state that keeps moving.
const TRIES: usize = 8;

/// What a request asks: the release, `<identity>@<version>`, each word it
/// gives, and who it names.
#[derive(Clone, Debug, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Request {
    pub release: String,
    pub words: Vec<Word>,
    pub by: Option<String>,
}

/// The flag that gives `word`.
pub fn flag(word: Word) -> &'static str {
    match word {
        Word::Dismissed => "--dismiss",
        Word::Skipped => "--skip",
        Word::Withdrawn => "--withdraw",
    }
}

/// Who git names in `checkout`: its `user.name` and `<user.email>`, the
/// name alone where git gives no address, and none where it names no one.
/// git is asked with `--no-optional-locks`, so it writes nothing.
pub fn asker(checkout: &Path) -> Option<String> {
    let config = |key: &str| {
        Command::new("git")
            .arg("--no-optional-locks")
            .arg("-C")
            .arg(checkout)
            .args(["config", "--get", key])
            .output()
            .ok()
            .filter(|out| out.status.success())
            .map(|out| String::from_utf8_lossy(&out.stdout).trim().to_string())
            .filter(|value| !value.is_empty())
    };
    let name = config("user.name")?;
    Some(match config("user.email") {
        Some(email) => format!("{name} <{email}>"),
        None => name,
    })
}

/// The acknowledgement `request` asks of the checkout `checkout`, given
/// at `at`, whom `git_names` names where `--by` names no one: refused,
/// naming why, where the request gives no word or two, names no release,
/// an identity that is no Package URL or that the checkout does not
/// declare, a version the dependency's rules cannot read, or no one.
pub fn acknowledgement(
    checkout: &Path,
    repository: &str,
    request: &Request,
    git_names: Option<&str>,
    at: &str,
) -> Result<Acknowledgement, String> {
    let word = match request.words.as_slice() {
        [word] => *word,
        [] => {
            return Err(
                "headwater ack takes exactly one of --dismiss, --skip and --withdraw, and was given none"
                    .to_string(),
            )
        }
        words => {
            let given: Vec<&str> = words.iter().map(|w| flag(*w)).collect();
            return Err(format!(
                "headwater ack takes exactly one of --dismiss, --skip and --withdraw, and was given {}",
                given.join(" and ")
            ));
        }
    };
    let (identity, version) = request.release.rsplit_once('@').ok_or_else(|| {
        format!(
            "`{}` names no release: headwater ack takes <identity>@<version>",
            request.release
        )
    })?;
    let identity = Identity::parse(identity)
        .ok_or_else(|| format!("`{identity}` is no Package URL of a dependency"))?;
    let reading = read_repository(checkout);
    let dependency = reading
        .deps
        .dependencies
        .iter()
        .find(|d| d.identity == identity)
        .ok_or_else(|| format!("the checkout declares no `{identity}`"))?;
    let rules = dependency.rules();
    if !rules.reads(version) {
        return Err(format!(
            "`{version}` is no version that the rules of `{identity}` read"
        ));
    }
    let by = request
        .by
        .as_deref()
        .filter(|by| !by.trim().is_empty())
        .or(git_names)
        .ok_or_else(|| {
            "no one gives the acknowledgement: --by names no one, and git names no user.name in the checkout"
                .to_string()
        })?;
    Ok(Acknowledgement {
        repository: repository.to_string(),
        identity: identity.to_string(),
        version: rules.normal(version),
        word,
        by: by.to_string(),
        at: at.to_string(),
    })
}

/// `given` recorded as one event of its repository's held state in
/// `store`, at the version read; where the held state moved meanwhile,
/// read and recorded again, to [`TRIES`] tries. Why, where it was not.
pub fn record(store: &dyn Store, given: &Acknowledgement) -> Result<(), String> {
    let event = Recorded::Acknowledged(given.clone());
    for _ in 0..TRIES {
        let (_, version) = store
            .read(&given.repository)
            .map_err(|why| format!("the held state is unread: {why}"))?;
        match store.record(&given.repository, version, &event) {
            Ok(()) => return Ok(()),
            Err(WriteError::Moved) => continue,
            Err(WriteError::Failed(why)) => {
                return Err(format!("the held state was not written: {why}"))
            }
        }
    }
    Err(format!(
        "the held state was not written: it kept moving, {TRIES} writes found it changed"
    ))
}
