//! The mise release lookup, run on the asker's host: for each identity a
//! mise declaration names, `mise ls-remote --json --prerelease <tool>`, the
//! tool as the declaration writes it, run with the checkout as its working
//! directory, so mise reads the repository's own configuration. Each
//! version comes with its date, its link and its prerelease mark where
//! mise gives them; a tool whose release mise links to nothing is linked
//! to its identity's release page.

use std::path::PathBuf;
use std::sync::OnceLock;

use headwater_core::seams::{Listed, Listing, Query, ReleaseLookup};
use headwater_core::{Identity, Rules};
use serde_json::Value;

use crate::npm::{not_running, probe};
use crate::seams::{at_once, line, Ran, Run};

/// The profile's name in a binding and a report.
pub const LOOKUP: &str = "mise";

const PROGRAM: &str = "mise";

/// The lookup, over any runner, for one checkout.
pub struct Mise<'a, R: Run> {
    run: &'a R,
    checkout: PathBuf,
    /// Whether its probe ran to a success, or why not, once asked.
    probed: OnceLock<Result<(), String>>,
}

impl<R: Run> Mise<'_, R> {
    pub fn new(run: &R, checkout: impl Into<PathBuf>) -> Mise<'_, R> {
        Mise {
            run,
            checkout: checkout.into(),
            probed: OnceLock::new(),
        }
    }

    /// Whether mise runs: its probe, `mise --version`, run once.
    pub fn runs(&self) -> bool {
        self.probe().is_ok()
    }

    /// Its probe's answer, or why mise does not run.
    pub fn probe(&self) -> &Result<(), String> {
        self.probed
            .get_or_init(|| probe(self.run, PROGRAM, &["--version"], &self.checkout))
    }

    fn list(&self, query: &Query) -> Listing {
        let Some(tool) = query.tool.as_deref() else {
            return Listing::Unreached(format!(
                "no mise declaration names a tool for {}",
                query.identity
            ));
        };
        let args = ["ls-remote", "--json", "--prerelease", tool];
        let stdout = match self.run.run(PROGRAM, &args, &self.checkout, &[]) {
            Ran::NotFound => {
                return Listing::Unreached("mise is not found on the asker's path".to_string())
            }
            Ran::Stopped(words) => return Listing::Unreached(words),
            Ran::Ended {
                success: false,
                stderr,
                ..
            } => {
                return Listing::Unreached(format!(
                    "`{}` refused: {}",
                    line(PROGRAM, &args),
                    String::from_utf8_lossy(&stderr).trim()
                ))
            }
            Ran::Ended { stdout, .. } => stdout,
        };
        let Ok(Value::Array(versions)) = serde_json::from_slice::<Value>(&stdout) else {
            return Listing::Unreached(format!("`{}` gave no JSON list", line(PROGRAM, &args)));
        };
        let rules = Rules::of(&query.identity, &query.tag_scheme);
        Listing::Listed(
            versions
                .iter()
                .filter_map(|given| {
                    let version = given.get("version")?.as_str()?;
                    let text = |field: &str| given.get(field).and_then(Value::as_str);
                    let tag = query.tag_scheme.tag_of(version);
                    let link = text("release_url").map_or_else(
                        || match query.identity.github_repository() {
                            Some((owner, repo)) => {
                                format!("https://github.com/{owner}/{repo}/releases/tag/{tag}")
                            }
                            None => String::new(),
                        },
                        str::to_string,
                    );
                    Some(Listed {
                        tag,
                        version: rules.normal(version),
                        date: text("created_at").map(str::to_string),
                        link,
                        prerelease: given.get("prerelease").and_then(Value::as_bool),
                        withdrawn: false,
                        notes: None,
                        upstream_facts: Default::default(),
                        breaking: vec![],
                        breaking_unread: vec![],
                    })
                })
                .collect(),
        )
    }
}

impl<R: Run> ReleaseLookup for Mise<'_, R> {
    fn name(&self) -> &str {
        LOOKUP
    }

    fn list_releases(&self, queries: &[Query]) -> Vec<(Identity, Listing)> {
        if let Err(why) = self.probe() {
            return not_running(queries, why);
        }
        at_once(queries, |query| (query.identity.clone(), self.list(query)))
    }
}
