//! The Go release lookup, run on the asker's host: for each `pkg:golang`
//! identity, `go list -m -versions -retracted -json <module>`, then one
//! `go list -m -retracted -json` of every version it lists for each one's
//! date and retraction, each run with `-mod=readonly` among its arguments
//! and the checkout as its working directory, so Go asks the proxy and the
//! private modules the asker's environment names. Go applies a flag on the
//! command line after every flag of `GOFLAGS`, so the asker's own, from the
//! shell or from `go env -w`, stands as given, and Go writes nothing to the
//! checkout's module files. A retracted version is listed and marked
//! withdrawn; each is spelled in its normal form, without its `v`, and
//! linked to its page on pkg.go.dev.

use std::path::PathBuf;
use std::sync::OnceLock;

use headwater_core::seams::{Listed, Listing, Query, ReleaseLookup};
use headwater_core::{Identity, Rules};
use serde_json::Value;

use crate::npm::{not_running, probe};
use crate::seams::{at_once, line, Ran, Run};

/// The profile's name in a binding and a report.
pub const LOOKUP: &str = "go";

const PROGRAM: &str = "go";

/// The lookup, over any runner, for one checkout.
pub struct Go<'a, R: Run> {
    run: &'a R,
    checkout: PathBuf,
    /// Whether its probe ran to a success, or why not, once asked.
    probed: OnceLock<Result<(), String>>,
}

impl<R: Run> Go<'_, R> {
    pub fn new(run: &R, checkout: impl Into<PathBuf>) -> Go<'_, R> {
        Go {
            run,
            checkout: checkout.into(),
            probed: OnceLock::new(),
        }
    }

    /// Whether Go runs: its probe, `go version`, run once.
    pub fn runs(&self) -> bool {
        self.probe().is_ok()
    }

    /// Its probe's answer, or why Go does not run.
    pub fn probe(&self) -> &Result<(), String> {
        self.probed
            .get_or_init(|| probe(self.run, PROGRAM, &["version"], &self.checkout))
    }

    /// What `go list` printed for `args`, run read-only, or why it
    /// answered nothing.
    fn list_with(&self, args: &[&str]) -> Result<Vec<u8>, String> {
        let args: Vec<&str> = ["list", "-mod=readonly"]
            .into_iter()
            .chain(args.iter().copied())
            .collect();
        let args = args.as_slice();
        match self.run.run(PROGRAM, args, &self.checkout, &[]) {
            Ran::NotFound => Err("go is not found on the asker's path".to_string()),
            Ran::Stopped(words) => Err(words),
            Ran::Ended {
                success: false,
                stderr,
                ..
            } => Err(format!(
                "`{}` refused: {}",
                line(PROGRAM, args).chars().take(200).collect::<String>(),
                String::from_utf8_lossy(&stderr).trim()
            )),
            Ran::Ended { stdout, .. } => Ok(stdout),
        }
    }

    fn list(&self, identity: &Identity) -> Listing {
        if identity.kind() != "golang" {
            return Listing::Unreached(format!("Go answers for no {} identity", identity.kind()));
        }
        let module = match identity.namespace() {
            Some(namespace) => format!("{namespace}/{}", identity.name()),
            None => identity.name().to_string(),
        };
        let listed = match self.list_with(&["-m", "-versions", "-retracted", "-json", &module]) {
            Ok(stdout) => stdout,
            Err(why) => return Listing::Unreached(why),
        };
        let versions: Vec<String> = serde_json::from_slice::<Value>(&listed)
            .ok()
            .and_then(|v| v.get("Versions").cloned())
            .and_then(|v| serde_json::from_value(v).ok())
            .unwrap_or_default();
        if versions.is_empty() {
            return Listing::Listed(vec![]);
        }
        let each: Vec<String> = versions.iter().map(|v| format!("{module}@{v}")).collect();
        let mut args = vec!["-m", "-retracted", "-json"];
        args.extend(each.iter().map(String::as_str));
        let dated = match self.list_with(&args) {
            Ok(stdout) => stdout,
            Err(why) => return Listing::Unreached(why),
        };
        let releases = serde_json::Deserializer::from_slice(&dated)
            .into_iter::<Value>()
            .filter_map(Result::ok)
            .filter_map(|info| {
                let tag = info.get("Version")?.as_str()?.to_string();
                Some(Listed {
                    version: Rules::Semver.normal(&tag),
                    date: info.get("Time").and_then(Value::as_str).map(str::to_string),
                    link: format!("https://pkg.go.dev/{module}@{tag}"),
                    prerelease: None,
                    withdrawn: info.get("Retracted").is_some(),
                    notes: None,
                    upstream_facts: Default::default(),
                    tag,
                    breaking: vec![],
                    breaking_unread: vec![],
                })
            })
            .collect();
        Listing::Listed(releases)
    }
}

impl<R: Run> ReleaseLookup for Go<'_, R> {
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
