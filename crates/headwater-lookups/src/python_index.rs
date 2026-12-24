//! The Python index release lookup, asked over HTTP: for each `pkg:pypi`
//! identity, the index its declaration carries, else the one
//! `UV_DEFAULT_INDEX`, `UV_INDEX_URL` or `PIP_INDEX_URL` names, else
//! PyPI's, asked through its JSON simple API (PEP 691) at
//! `<index>/<name>/`. Each version is dated by its first file's upload
//! time and withdrawn where every file of it is yanked. The only
//! credentials it sends are the user information of the index URL the
//! environment names, to that index's host alone, and it keeps none.

use std::collections::BTreeMap;

use headwater_core::seams::{Listed, Listing, Query, ReleaseLookup};
use headwater_core::{Identity, Rules};
use serde_json::Value;

use crate::seams::{at_once, Http};

/// The profile's name in a binding and a report.
pub const LOOKUP: &str = "python-index";

/// PyPI's simple index.
pub const PYPI: &str = "https://pypi.org/simple";

/// The variables that name an index, in the order one is chosen.
pub const VARIABLES: [&str; 3] = ["UV_DEFAULT_INDEX", "UV_INDEX_URL", "PIP_INDEX_URL"];

const ACCEPT: &str = "application/vnd.pypi.simple.v1+json";

/// The index URL `variable` names, the first of [`VARIABLES`] it gives a
/// value that is not empty.
pub fn environment_index_from(variable: impl Fn(&str) -> Option<String>) -> Option<String> {
    VARIABLES
        .iter()
        .find_map(|name| variable(name).filter(|v| !v.is_empty()))
}

/// The lookup, over any HTTP client.
pub struct PythonIndex<'a, H: Http> {
    pub http: &'a H,
    /// The index URL the asker's environment names, credentials and all.
    pub environment: Option<String>,
}

impl<H: Http> PythonIndex<'_, H> {
    /// The index URL the asker's environment names, the first of
    /// [`VARIABLES`] that is set.
    pub fn environment_index() -> Option<String> {
        environment_index_from(|name| std::env::var(name).ok())
    }

    fn list(&self, query: &Query) -> Listing {
        if query.identity.kind() != "pypi" {
            return Listing::Unreached(format!(
                "a Python index answers for no {} identity",
                query.identity.kind()
            ));
        }
        let environment = self.environment.as_deref().map(without_credentials);
        let index = query
            .registry
            .as_deref()
            .map(|r| without_credentials(r).0)
            .or_else(|| environment.as_ref().map(|(url, _)| url.clone()))
            .unwrap_or_else(|| PYPI.to_string());
        let index = index.trim_end_matches('/');
        let name = query.identity.name();
        let url = format!("{index}/{name}/");
        let mut headers = vec![("Accept", ACCEPT.to_string())];
        if let Some((env_url, Some(credentials))) = &environment {
            if host(env_url) == host(&url) {
                headers.push(("Authorization", format!("Basic {}", base64(credentials))));
            }
        }
        let headers: Vec<(&str, &str)> = headers.iter().map(|(n, v)| (*n, v.as_str())).collect();
        let answer = match self.http.get(&url, &headers) {
            Ok(answer) => answer,
            Err(why) => return Listing::Unreached(why),
        };
        if answer.status != 200 {
            return Listing::Unreached(format!("{url} answered HTTP {}", answer.status));
        }
        let Ok(page) = serde_json::from_slice::<Value>(&answer.body) else {
            return Listing::Unreached(format!("{url} gave no answer of the JSON simple API"));
        };
        let on_pypi = index == PYPI;
        Listing::Listed(versions(&page, |version| {
            if on_pypi {
                format!("https://pypi.org/project/{name}/{version}/")
            } else {
                url.clone()
            }
        }))
    }
}

/// Each version a page lists, PEP 700's `versions` where given, else its
/// files', with its first file's upload time and whether every file of it
/// is yanked.
fn versions(page: &Value, link: impl Fn(&str) -> String) -> Vec<Listed> {
    #[derive(Default)]
    struct Files {
        first: Option<String>,
        all_yanked: bool,
        any: bool,
    }
    let mut by_version: BTreeMap<String, Files> = BTreeMap::new();
    let mut order: Vec<String> = Vec::new();
    for file in page
        .get("files")
        .and_then(Value::as_array)
        .into_iter()
        .flatten()
    {
        let Some(version) = file
            .get("filename")
            .and_then(Value::as_str)
            .and_then(version_of)
        else {
            continue;
        };
        let yanked = match file.get("yanked") {
            Some(Value::Bool(yanked)) => *yanked,
            Some(Value::String(_)) => true,
            _ => false,
        };
        let entry = by_version.entry(version.clone()).or_insert_with(|| {
            order.push(version.clone());
            Files {
                all_yanked: true,
                ..Files::default()
            }
        });
        entry.any = true;
        entry.all_yanked &= yanked;
        if entry.first.is_none() {
            entry.first = file
                .get("upload-time")
                .and_then(Value::as_str)
                .map(str::to_string);
        }
    }
    let listed: Vec<String> = match page.get("versions").and_then(Value::as_array) {
        Some(versions) => versions
            .iter()
            .filter_map(Value::as_str)
            .map(|v| Rules::Pep440.normal(v))
            .collect(),
        None => order,
    };
    listed
        .into_iter()
        .map(|version| {
            let files = by_version.get(&version);
            Listed {
                tag: version.clone(),
                date: files.and_then(|f| f.first.clone()),
                link: link(&version),
                prerelease: None,
                withdrawn: files.is_some_and(|f| f.any && f.all_yanked),
                notes: None,
                upstream_facts: Default::default(),
                version,
                breaking: vec![],
                breaking_unread: vec![],
            }
        })
        .collect()
}

/// The version a distribution's file name spells, in PEP 440's normal
/// spelling: a wheel's second field, or what follows an sdist's last `-`.
fn version_of(filename: &str) -> Option<String> {
    let spelled = if filename.ends_with(".whl") || filename.ends_with(".egg") {
        filename.split('-').nth(1)?
    } else {
        let stem = [".tar.gz", ".tar.bz2", ".tar.xz", ".tgz", ".zip", ".tar"]
            .iter()
            .find_map(|ext| filename.strip_suffix(ext))?;
        stem.rsplit_once('-')?.1
    };
    Rules::Pep440
        .reads(spelled)
        .then(|| Rules::Pep440.normal(spelled))
}

/// A URL without its user information, and that information decoded.
fn without_credentials(url: &str) -> (String, Option<String>) {
    let Some((scheme, rest)) = url.split_once("://") else {
        return (url.to_string(), None);
    };
    let authority_end = rest.find('/').unwrap_or(rest.len());
    match rest[..authority_end].rsplit_once('@') {
        Some((credentials, host)) => (
            format!("{scheme}://{host}{}", &rest[authority_end..]),
            Some(percent_decoded(credentials)),
        ),
        None => (url.to_string(), None),
    }
}

/// A URL's host.
fn host(url: &str) -> &str {
    let rest = url.split_once("://").map_or(url, |(_, rest)| rest);
    rest.split(['/', '?', '#']).next().unwrap_or(rest)
}

fn percent_decoded(text: &str) -> String {
    let bytes = text.as_bytes();
    let mut out = Vec::with_capacity(bytes.len());
    let mut at = 0;
    while at < bytes.len() {
        let hex = |b: u8| (b as char).to_digit(16);
        match (bytes[at], bytes.get(at + 1), bytes.get(at + 2)) {
            (b'%', Some(&h), Some(&l)) if hex(h).is_some() && hex(l).is_some() => {
                out.push((hex(h).unwrap_or(0) * 16 + hex(l).unwrap_or(0)) as u8);
                at += 3;
            }
            (byte, _, _) => {
                out.push(byte);
                at += 1;
            }
        }
    }
    String::from_utf8_lossy(&out).into_owned()
}

/// Standard base64, padded, for HTTP's Basic scheme.
fn base64(text: &str) -> String {
    const ALPHABET: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
    let mut out = String::new();
    for chunk in text.as_bytes().chunks(3) {
        let n = chunk
            .iter()
            .enumerate()
            .fold(0u32, |n, (i, b)| n | u32::from(*b) << (16 - 8 * i));
        for i in 0..4 {
            if i <= chunk.len() {
                out.push(ALPHABET[(n >> (18 - 6 * i) & 63) as usize] as char);
            } else {
                out.push('=');
            }
        }
    }
    out
}

impl<H: Http> ReleaseLookup for PythonIndex<'_, H> {
    fn name(&self) -> &str {
        LOOKUP
    }

    fn list_releases(&self, queries: &[Query]) -> Vec<(Identity, Listing)> {
        at_once(queries, |query| (query.identity.clone(), self.list(query)))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_file_names_its_version() {
        assert_eq!(
            version_of("fastapi-0.115.4-py3-none-any.whl").as_deref(),
            Some("0.115.4")
        );
        assert_eq!(
            version_of("fastapi-0.115.4.tar.gz").as_deref(),
            Some("0.115.4")
        );
        assert_eq!(
            version_of("typing_extensions-4.8.0rc1.tar.gz").as_deref(),
            Some("4.8.0rc1")
        );
        assert_eq!(version_of("README"), None);
    }

    #[test]
    fn thirty_eight_credentials_are_the_urls_user_information() {
        let (url, credentials) = without_credentials("https://me:p%40ss@pypi.example.com/simple");
        assert_eq!(url, "https://pypi.example.com/simple");
        assert_eq!(credentials.as_deref(), Some("me:p@ss"));
        assert_eq!(base64("me:p@ss"), "bWU6cEBzcw==");
        assert_eq!(base64("ab"), "YWI=");
        assert_eq!(
            host("https://pypi.example.com/simple/x/"),
            "pypi.example.com"
        );
    }
}
