//! The deps.dev release lookup, asked over HTTP: for an npm, PyPI, Cargo,
//! Go, Maven, NuGet or RubyGems identity no package manager answers for,
//! `GET https://api.deps.dev/v3/systems/<system>/packages/<name>`, one
//! request an identity, naming its system and its package's name alone,
//! with no key, so it carries nothing else of the repository and no
//! credential. Each version is spelled by its ecosystem's rules, dated by
//! deps.dev's publish time, and linked to its page on deps.dev; deps.dev's
//! order and its default version decide nothing, since only the
//! ecosystem's own version order says which release is newer, and its
//! deprecation is not withdrawal.

use headwater_core::seams::{Listed, Listing, Query, ReleaseLookup};
use headwater_core::Identity;
use serde_json::Value;

use crate::npm::package;
use crate::seams::{at_once, Http};

/// The profile's name in a binding and a report.
pub const LOOKUP: &str = "deps-dev";

const API: &str = "https://api.deps.dev/v3/systems";

/// deps.dev's system for a Package URL type, where it holds one.
pub fn system(kind: &str) -> Option<&'static str> {
    Some(match kind {
        "npm" => "npm",
        "pypi" => "pypi",
        "cargo" => "cargo",
        "golang" => "go",
        "maven" => "maven",
        "nuget" => "nuget",
        "gem" => "rubygems",
        _ => return None,
    })
}

/// The package's name as deps.dev names it in its system.
fn name_of(identity: &Identity) -> String {
    match (identity.kind(), identity.namespace()) {
        ("npm", _) => package(identity),
        ("maven", Some(group)) => format!("{group}:{}", identity.name()),
        (_, Some(namespace)) => format!("{namespace}/{}", identity.name()),
        (_, None) => identity.name().to_string(),
    }
}

/// Every byte but an unreserved one percent-encoded, as a path segment.
fn encoded(text: &str) -> String {
    text.bytes()
        .map(|b| {
            if b.is_ascii_alphanumeric() || matches!(b, b'-' | b'.' | b'_' | b'~') {
                (b as char).to_string()
            } else {
                format!("%{b:02X}")
            }
        })
        .collect()
}

/// The lookup, over any HTTP client.
pub struct DepsDev<'a, H: Http> {
    pub http: &'a H,
}

impl<H: Http> DepsDev<'_, H> {
    fn list(&self, query: &Query) -> Listing {
        let identity = &query.identity;
        let Some(system) = system(identity.kind()) else {
            return Listing::Unreached(format!(
                "deps.dev holds no {} type, and nothing was sent",
                identity.kind()
            ));
        };
        let name = encoded(&name_of(identity));
        let url = format!("{API}/{system}/packages/{name}");
        let answer = match self.http.get(&url, &[]) {
            Ok(answer) => answer,
            Err(why) => return Listing::Unreached(why),
        };
        if answer.status != 200 {
            let said = String::from_utf8_lossy(&answer.body).trim().to_string();
            return Listing::Unreached(format!("deps.dev answered HTTP {}: {said}", answer.status));
        }
        let Ok(page) = serde_json::from_slice::<Value>(&answer.body) else {
            return Listing::Unreached(format!("deps.dev's answer for {identity} is not JSON"));
        };
        let rules = headwater_core::Rules::of(identity, &query.tag_scheme);
        let listed: Vec<Listed> = page
            .get("versions")
            .and_then(Value::as_array)
            .into_iter()
            .flatten()
            .filter_map(|given| {
                let version = given.get("versionKey")?.get("version")?.as_str()?;
                Some(Listed {
                    tag: version.to_string(),
                    version: rules.normal(version),
                    date: given
                        .get("publishedAt")
                        .and_then(Value::as_str)
                        .map(str::to_string),
                    link: format!("https://deps.dev/{system}/{name}/{}", encoded(version)),
                    prerelease: None,
                    withdrawn: false,
                    notes: None,
                    upstream_facts: Default::default(),
                    breaking: vec![],
                    breaking_unread: vec![],
                })
            })
            .collect();
        if listed.is_empty() {
            return Listing::Unreached(format!("deps.dev lists no version of {identity}"));
        }
        Listing::Listed(listed)
    }
}

impl<H: Http> ReleaseLookup for DepsDev<'_, H> {
    fn name(&self) -> &str {
        LOOKUP
    }

    fn list_releases(&self, queries: &[Query]) -> Vec<(Identity, Listing)> {
        at_once(queries, |query| (query.identity.clone(), self.list(query)))
    }
}
