//! The OSV advisory lookup (C.5): every advisory OSV holds that names a
//! version a repository pins, asked by Package URL and version, each with
//! its identity, its severity as the advisory gives it and a link (47).
//! It reaches `https://api.osv.dev` over HTTPS and sends nothing of the
//! repository but the identities and versions asked (37), and no
//! credential (38).

use std::time::Duration;

use serde_json::Value;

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
/// User-Agent `headwater`, and no credential (38).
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
