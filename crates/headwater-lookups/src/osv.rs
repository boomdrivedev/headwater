//! The OSV advisory lookup: every advisory OSV holds that names a version
//! a repository pins, asked by Package URL and version, each with its
//! identity, its severity as the advisory gives it and a link. It reaches
//! `https://api.osv.dev` over HTTPS and sends nothing of the repository
//! but the identities and versions asked, and no credential.

use std::collections::{BTreeMap, BTreeSet};
use std::time::Duration;

use headwater_core::seams::{Advisories, Advisory, AdvisoryLookup, AdvisoryQuery, Severity};
use headwater_core::Identity;
use serde_json::{json, Value};

/// The profile's name in a binding and a report.
pub const LOOKUP: &str = "osv";

/// Where OSV's API answers.
pub const API: &str = "https://api.osv.dev";

/// How long one request may take before OSV is unreached.
pub const TIMEOUT: Duration = Duration::from_secs(30);

/// Whatever answers OSV's API: the JSON body of a request to `path`, or
/// why none came, as `HTTP 503`.
pub trait OsvApi {
    fn post(&self, path: &str, body: &Value) -> Result<Value, String>;
    fn get(&self, path: &str) -> Result<Value, String>;
}

/// OSV's API over HTTPS, one agent a scan: thirty seconds a request, the
/// User-Agent `headwater`, and no credential.
pub struct OsvHttps {
    agent: ureq::Agent,
    base: String,
}

impl Default for OsvHttps {
    fn default() -> OsvHttps {
        OsvHttps::at(API)
    }
}

impl OsvHttps {
    /// The API at `base`, as `https://api.osv.dev`.
    pub fn at(base: &str) -> OsvHttps {
        let agent: ureq::Agent = ureq::Agent::config_builder()
            .timeout_global(Some(TIMEOUT))
            .user_agent("headwater")
            .http_status_as_error(false)
            .build()
            .into();
        OsvHttps {
            agent,
            base: base.trim_end_matches('/').to_string(),
        }
    }

    fn read(
        &self,
        sent: Result<ureq::http::Response<ureq::Body>, ureq::Error>,
    ) -> Result<Value, String> {
        let mut response = sent.map_err(|e| format!("{} did not answer: {e}", self.base))?;
        let status = response.status();
        if !status.is_success() {
            return Err(format!("HTTP {}", status.as_u16()));
        }
        let text = response
            .body_mut()
            .read_to_string()
            .map_err(|e| format!("its answer could not be read: {e}"))?;
        serde_json::from_str(&text).map_err(|e| format!("its answer is not JSON: {e}"))
    }
}

impl OsvApi for OsvHttps {
    fn post(&self, path: &str, body: &Value) -> Result<Value, String> {
        let sent = self
            .agent
            .post(format!("{}{path}", self.base))
            .header("Content-Type", "application/json")
            .send(body.to_string());
        self.read(sent)
    }

    fn get(&self, path: &str) -> Result<Value, String> {
        let sent = self.agent.get(format!("{}{path}", self.base)).call();
        self.read(sent)
    }
}

/// The most queries one batched request asks, OSV's own limit.
pub const BATCH: usize = 1000;

/// The most pages read of one query.
pub const MOST_PAGES: usize = 30;

/// The Package URL types whose versions OSV matches: it answers a query of
/// any other type with no advisory, which would read as not affected where
/// nobody can tell.
pub const KNOWN_TYPES: [&str; 7] = ["npm", "pypi", "cargo", "golang", "maven", "nuget", "gem"];

/// The lookup, over any transport to OSV's API.
pub struct Osv<A: OsvApi> {
    pub api: A,
}

impl<A: OsvApi> Osv<A> {
    pub fn new(api: A) -> Self {
        Osv { api }
    }
}

/// Where one query stands: the advisories' identities its pages named,
/// the token of its next page, and why it is unreached, where it is.
struct Paging {
    ids: Vec<String>,
    token: Option<String>,
    pages: usize,
    unreached: Option<String>,
}

impl<A: OsvApi> AdvisoryLookup for Osv<A> {
    fn name(&self) -> &str {
        LOOKUP
    }

    fn knows(&self, identity: &Identity) -> bool {
        KNOWN_TYPES.contains(&identity.kind())
    }

    fn read_advisories(&self, queries: &[AdvisoryQuery]) -> Vec<(AdvisoryQuery, Advisories)> {
        let mut paging: Vec<Paging> = queries
            .iter()
            .map(|_| Paging {
                ids: vec![],
                token: None,
                pages: 0,
                unreached: None,
            })
            .collect();
        // The first page of every query, a thousand a request.
        let all: Vec<usize> = (0..queries.len()).collect();
        for batch in all.chunks(BATCH) {
            self.ask(queries, &mut paging, batch);
        }
        // Each further page, its query asked again alone with its token.
        for n in 0..queries.len() {
            while paging[n].unreached.is_none() && paging[n].token.is_some() {
                if paging[n].pages >= MOST_PAGES {
                    paging[n].unreached = Some(format!(
                        "OSV names more advisories of {}@{} than {MOST_PAGES} pages hold",
                        queries[n].identity, queries[n].version
                    ));
                } else {
                    self.ask(queries, &mut paging, &[n]);
                }
            }
        }
        // Each advisory named, read once, in order, for the severity and
        // summary the batched answer leaves out.
        let named: BTreeSet<String> = paging
            .iter()
            .filter(|p| p.unreached.is_none())
            .flat_map(|p| p.ids.iter().cloned())
            .collect();
        let read: BTreeMap<String, Result<Advisory, String>> = named
            .into_iter()
            .map(|id| {
                let advisory = self.advisory(&id);
                (id, advisory)
            })
            .collect();
        queries
            .iter()
            .zip(paging)
            .map(|(query, p)| {
                if let Some(why) = p.unreached {
                    return (query.clone(), Advisories::Unreached(why));
                }
                let mut advisories = Vec::new();
                for id in &p.ids {
                    match &read[id] {
                        Ok(advisory) => advisories.push(advisory.clone()),
                        Err(why) => {
                            return (
                                query.clone(),
                                Advisories::Unreached(format!("{id} could not be read: {why}")),
                            )
                        }
                    }
                }
                (query.clone(), Advisories::Read(advisories))
            })
            .collect()
    }
}

impl<A: OsvApi> Osv<A> {
    /// One batched request of the queries numbered `batch`, each with its
    /// next page's token where it has one; every query of it unreached
    /// with the reason where OSV gives no answer that reads.
    fn ask(&self, queries: &[AdvisoryQuery], paging: &mut [Paging], batch: &[usize]) {
        let body = json!({
            "queries": batch
                .iter()
                .map(|&n| {
                    let mut query = json!({
                        "package": {"purl": queries[n].identity.to_string()},
                        "version": queries[n].version,
                    });
                    if let Some(token) = &paging[n].token {
                        query["page_token"] = json!(token);
                    }
                    query
                })
                .collect::<Vec<Value>>()
        });
        let results = self.api.post("/v1/querybatch", &body).and_then(|answer| {
            match answer.get("results").and_then(Value::as_array) {
                Some(results) if results.len() == batch.len() => Ok(results.clone()),
                Some(results) => Err(format!(
                    "OSV answered {} of {} queries",
                    results.len(),
                    batch.len()
                )),
                None => Err("OSV's answer holds no results".to_string()),
            }
        });
        let results = match results {
            Ok(results) => results,
            Err(why) => {
                for &n in batch {
                    paging[n].unreached = Some(why.clone());
                }
                return;
            }
        };
        for (&n, result) in batch.iter().zip(&results) {
            let p = &mut paging[n];
            p.pages += 1;
            for vuln in result
                .get("vulns")
                .and_then(Value::as_array)
                .into_iter()
                .flatten()
            {
                match vuln.get("id").and_then(Value::as_str) {
                    Some(id) => {
                        if !p.ids.iter().any(|held| held == id) {
                            p.ids.push(id.to_string());
                        }
                    }
                    None => p.unreached = Some("OSV named an advisory with no id".to_string()),
                }
            }
            p.token = result
                .get("next_page_token")
                .and_then(Value::as_str)
                .filter(|t| !t.is_empty())
                .map(str::to_string);
        }
    }

    /// The advisory `id` whole, as OSV gives it, computing nothing.
    fn advisory(&self, id: &str) -> Result<Advisory, String> {
        if !id
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || matches!(c, '-' | '_' | '.' | ':'))
        {
            return Err("its identity cannot name a path of OSV's API".to_string());
        }
        let vuln = self.api.get(&format!("/v1/vulns/{id}"))?;
        if vuln.get("id").and_then(Value::as_str) != Some(id) {
            return Err("OSV's answer names another advisory".to_string());
        }
        let text = |value: Option<&Value>| value.and_then(Value::as_str).map(str::to_string);
        let aliases = vuln
            .get("aliases")
            .and_then(Value::as_array)
            .into_iter()
            .flatten()
            .filter_map(Value::as_str)
            .map(str::to_string)
            .collect();
        let severity = vuln
            .get("severity")
            .and_then(Value::as_array)
            .into_iter()
            .flatten()
            .filter_map(|entry| {
                Some(Severity {
                    kind: text(entry.get("type"))?,
                    score: text(entry.get("score"))?,
                })
            })
            .collect();
        Ok(Advisory {
            id: id.to_string(),
            aliases,
            summary: text(vuln.get("summary")),
            severity,
            database_severity: text(
                vuln.get("database_specific")
                    .and_then(|d| d.get("severity")),
            ),
            withdrawn: text(vuln.get("withdrawn")),
            link: format!("https://osv.dev/vulnerability/{id}"),
        })
    }
}
