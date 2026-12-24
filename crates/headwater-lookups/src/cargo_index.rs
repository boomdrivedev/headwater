//! The Cargo index release lookup, asked over HTTP: for each `pkg:cargo`
//! identity, the sparse index of the registry its declaration carries,
//! crates.io's where it carries none or names crates.io's git index, read
//! line by line. Each version is dated by its `pubtime` where the index
//! gives one and withdrawn where yanked. A registry with no sparse index is
//! unreached; the lookup sends no credential.

use headwater_core::seams::{Listed, Listing, Query, ReleaseLookup};
use headwater_core::{Identity, Rules};
use serde_json::Value;

use crate::seams::{at_once, Http};

/// The profile's name in a binding and a report.
pub const LOOKUP: &str = "cargo-index";

/// crates.io's sparse index, and the git index a lock names it by.
pub const CRATES_IO: &str = "https://index.crates.io/";
const CRATES_IO_GIT: &str = "registry+https://github.com/rust-lang/crates.io-index";

/// The lookup, over any HTTP client.
pub struct CargoIndex<'a, H: Http> {
    pub http: &'a H,
}

/// The sparse index a lock's source names, or why it names none.
fn sparse_index(registry: Option<&str>) -> Result<String, String> {
    match registry {
        None | Some(CRATES_IO_GIT) => Ok(CRATES_IO.to_string()),
        Some(source) => match source.strip_prefix("sparse+") {
            Some(url) => Ok(format!("{}/", url.trim_end_matches('/'))),
            None => Err(format!(
                "the registry {source} has no sparse index, and headwater reads no git index"
            )),
        },
    }
}

/// A crate's path in a sparse index, by the length of its name.
fn path_of(name: &str) -> String {
    let name = name.to_ascii_lowercase();
    match name.len() {
        1 => format!("1/{name}"),
        2 => format!("2/{name}"),
        3 => format!("3/{}/{name}", &name[..1]),
        _ => format!("{}/{}/{name}", &name[..2], &name[2..4]),
    }
}

impl<H: Http> CargoIndex<'_, H> {
    fn list(&self, query: &Query) -> Listing {
        if query.identity.kind() != "cargo" {
            return Listing::Unreached(format!(
                "a Cargo index answers for no {} identity",
                query.identity.kind()
            ));
        }
        let index = match sparse_index(query.registry.as_deref()) {
            Ok(index) => index,
            Err(why) => return Listing::Unreached(why),
        };
        let name = query.identity.name();
        let url = format!("{index}{}", path_of(name));
        let answer = match self.http.get(&url, &[]) {
            Ok(answer) => answer,
            Err(why) => return Listing::Unreached(why),
        };
        if answer.status != 200 {
            return Listing::Unreached(format!("{url} answered HTTP {}", answer.status));
        }
        let on_crates_io = index == CRATES_IO;
        Listing::Listed(
            String::from_utf8_lossy(&answer.body)
                .lines()
                .filter_map(|line| serde_json::from_str::<Value>(line).ok())
                .filter_map(|entry| {
                    let version = entry.get("vers")?.as_str()?.to_string();
                    Some(Listed {
                        tag: version.clone(),
                        version: Rules::Semver.normal(&version),
                        date: entry
                            .get("pubtime")
                            .and_then(Value::as_str)
                            .map(str::to_string),
                        link: if on_crates_io {
                            format!("https://crates.io/crates/{name}/{version}")
                        } else {
                            url.clone()
                        },
                        prerelease: None,
                        withdrawn: entry.get("yanked").and_then(Value::as_bool) == Some(true),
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

impl<H: Http> ReleaseLookup for CargoIndex<'_, H> {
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
    fn a_crates_path_follows_its_names_length() {
        assert_eq!(path_of("a"), "1/a");
        assert_eq!(path_of("cc"), "2/cc");
        assert_eq!(path_of("syn"), "3/s/syn");
        assert_eq!(path_of("Serde"), "se/rd/serde");
        assert_eq!(sparse_index(Some(CRATES_IO_GIT)).unwrap(), CRATES_IO);
        assert_eq!(
            sparse_index(Some("sparse+https://cargo.example.com/index")).unwrap(),
            "https://cargo.example.com/index/"
        );
    }
}
