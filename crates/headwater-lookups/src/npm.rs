//! The npm release lookup, run on the asker's host: for each `pkg:npm`
//! identity, `npm view <name> time versions --json`, run read-only with
//! the checkout as its working directory in the asker's environment, so it
//! asks the registry the repository is configured for. Each version is
//! dated by its publish time and linked to its page on npmjs.com. npm's
//! deprecation is not withdrawal, and marks nothing.

use std::path::{Path, PathBuf};
use std::sync::OnceLock;

use headwater_core::seams::{Listed, Listing, Query, ReleaseLookup};
use headwater_core::{Identity, Rules};
use serde_json::Value;

use crate::seams::{at_once, line, Ran, Run};

/// The profile's name in a binding and a report.
pub const LOOKUP: &str = "npm";

const PROGRAM: &str = "npm";

/// The lookup, over any runner, for one checkout.
pub struct Npm<'a, R: Run> {
    run: &'a R,
    checkout: PathBuf,
    /// Whether its probe ran to a success, or why not, once asked.
    probed: OnceLock<Result<(), String>>,
}

impl<R: Run> Npm<'_, R> {
    pub fn new(run: &R, checkout: impl Into<PathBuf>) -> Npm<'_, R> {
        Npm {
            run,
            checkout: checkout.into(),
            probed: OnceLock::new(),
        }
    }

    /// Whether npm runs: its probe, `npm --version`, run once.
    pub fn runs(&self) -> bool {
        self.probe().is_ok()
    }

    /// Its probe's answer, or why npm does not run.
    pub fn probe(&self) -> &Result<(), String> {
        self.probed
            .get_or_init(|| probe(self.run, PROGRAM, &["--version"], &self.checkout))
    }
}

/// Whether a program's probe runs to a success, or why not: the program is
/// not found on the asker's path, or the probe failed or was stopped.
pub fn probe(run: &impl Run, program: &str, args: &[&str], dir: &Path) -> Result<(), String> {
    let call = line(program, args);
    match run.run(program, args, dir, &[]) {
        Ran::Ended { success: true, .. } => Ok(()),
        Ran::NotFound => Err(format!("{program} is not found on the asker's path")),
        Ran::Stopped(words) => Err(format!("{program}'s probe was stopped: {words}")),
        Ran::Ended { stderr, .. } => Err(format!(
            "{program}'s probe `{call}` failed: {}",
            String::from_utf8_lossy(&stderr).trim()
        )),
    }
}

/// Every query unreached, saying why its lookup does not run.
pub fn not_running(queries: &[Query], why: &str) -> Vec<(Identity, Listing)> {
    queries
        .iter()
        .map(|q| {
            let said = format!("{why}, and so does not run");
            (q.identity.clone(), Listing::Unreached(said))
        })
        .collect()
}

/// The package's name as npm writes it: a scope's `%40` read as `@`.
pub fn package(identity: &Identity) -> String {
    match identity.namespace() {
        Some(scope) => format!("{}/{}", scope.replace("%40", "@"), identity.name()),
        None => identity.name().to_string(),
    }
}

impl<R: Run> ReleaseLookup for Npm<'_, R> {
    fn name(&self) -> &str {
        LOOKUP
    }

    fn list_releases(&self, queries: &[Query]) -> Vec<(Identity, Listing)> {
        if let Err(why) = self.probe() {
            return not_running(queries, why);
        }
        at_once(queries, |query| {
            (query.identity.clone(), self.list(&query.identity))
        })
    }
}

impl<R: Run> Npm<'_, R> {
    fn list(&self, identity: &Identity) -> Listing {
        if identity.kind() != "npm" {
            return Listing::Unreached(format!("npm answers for no {} identity", identity.kind()));
        }
        let name = package(identity);
        let args = ["view", name.as_str(), "time", "versions", "--json"];
        let (success, stdout, stderr) = match self.run.run(PROGRAM, &args, &self.checkout, &[]) {
            Ran::NotFound => {
                return Listing::Unreached("npm is not found on the asker's path".to_string())
            }
            Ran::Stopped(words) => return Listing::Unreached(words),
            Ran::Ended {
                success,
                stdout,
                stderr,
            } => (success, stdout, stderr),
        };
        let parsed: Option<Value> = serde_json::from_slice(&stdout).ok();
        if !success {
            let said = parsed
                .as_ref()
                .and_then(|v| v.get("error"))
                .map(|e| {
                    let field = |f: &str| e.get(f).and_then(Value::as_str).unwrap_or_default();
                    format!("{} {}", field("code"), field("summary"))
                })
                .unwrap_or_else(|| String::from_utf8_lossy(&stderr).trim().to_string());
            return Listing::Unreached(format!("`{}` refused: {said}", line(PROGRAM, &args)));
        }
        let Some(answer) = parsed else {
            return Listing::Unreached(format!("`{}` gave no JSON", line(PROGRAM, &args)));
        };
        let versions: Vec<&str> = match answer.get("versions") {
            Some(Value::Array(list)) => list.iter().filter_map(Value::as_str).collect(),
            Some(Value::String(one)) => vec![one.as_str()],
            _ => vec![],
        };
        let times = answer.get("time");
        Listing::Listed(
            versions
                .into_iter()
                .map(|version| Listed {
                    tag: version.to_string(),
                    version: Rules::Semver.normal(version),
                    date: times
                        .and_then(|t| t.get(version))
                        .and_then(Value::as_str)
                        .map(str::to_string),
                    link: format!("https://www.npmjs.com/package/{name}/v/{version}"),
                    prerelease: None,
                    withdrawn: false,
                    notes: None,
                    upstream_facts: Default::default(),
                    breaking: vec![],
                    breaking_unread: vec![],
                })
                .collect(),
        )
    }
}
