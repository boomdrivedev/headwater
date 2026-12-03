//! The Go release lookup (C.3, 65; design D4): for each `pkg:golang`
//! identity, `go list -m -versions -retracted -json <module>`, then one
//! `go list -m -retracted -json` of every version it lists for each one's
//! date and retraction, each run with `-mod=readonly` added after the
//! asker's own `GOFLAGS` and the checkout as its working directory, so Go asks the proxy and the private
//! modules the asker's environment names. A retracted version is listed
//! and marked withdrawn; each is spelled without its `v` (C.1) and linked
//! to its page on pkg.go.dev.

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

/// The asker's `GOFLAGS` with `-mod=readonly` added after every flag they
/// give, each kept: Go reads the list in order, so the last `-mod` holds
/// (5, 65; design D4).
pub fn read_only(asker: Option<&str>) -> String {
    match asker.map(str::trim).filter(|flags| !flags.is_empty()) {
        Some(flags) => format!("{flags} -mod=readonly"),
        None => "-mod=readonly".to_string(),
    }
}

/// The lookup, over any runner, for one checkout.
pub struct Go<'a, R: Run> {
    run: &'a R,
    checkout: PathBuf,
    /// The `GOFLAGS` each command runs with.
    goflags: String,
    /// Whether its probe ran to a success, or why not, once asked.
    probed: OnceLock<Result<(), String>>,
}

impl<R: Run> Go<'_, R> {
    pub fn new(run: &R, checkout: impl Into<PathBuf>) -> Go<'_, R> {
        Go {
            run,
            checkout: checkout.into(),
            goflags: read_only(std::env::var("GOFLAGS").ok().as_deref()),
            probed: OnceLock::new(),
        }
    }

    /// Whether Go runs: its probe, `go version`, run once (C.3).
    pub fn runs(&self) -> bool {
        self.probe().is_ok()
    }

    /// Its probe's answer, or why Go does not run.
    pub fn probe(&self) -> &Result<(), String> {
        self.probed
            .get_or_init(|| probe(self.run, PROGRAM, &["version"], &self.checkout))
    }

    /// What `go` printed for `args`, or why it answered nothing.
    fn go(&self, args: &[&str]) -> Result<Vec<u8>, String> {
        match self
            .run
            .run(PROGRAM, args, &self.checkout, &[("GOFLAGS", &self.goflags)])
        {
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
        let listed = match self.go(&["list", "-m", "-versions", "-retracted", "-json", &module]) {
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
        let mut args = vec!["list", "-m", "-retracted", "-json"];
        args.extend(each.iter().map(String::as_str));
        let dated = match self.go(&args) {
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

#[cfg(test)]
mod tests {
    use super::*;

    /// 65, design D4: Go runs read-only with every flag the asker gives
    /// kept, `-mod=readonly` after them.
    #[test]
    fn sixty_five_go_keeps_the_askers_goflags() {
        assert_eq!(read_only(None), "-mod=readonly");
        assert_eq!(read_only(Some("  ")), "-mod=readonly");
        assert_eq!(
            read_only(Some("-tags=integration")),
            "-tags=integration -mod=readonly"
        );
        assert_eq!(
            read_only(Some("-mod=mod -insecure")),
            "-mod=mod -insecure -mod=readonly"
        );
    }
}
