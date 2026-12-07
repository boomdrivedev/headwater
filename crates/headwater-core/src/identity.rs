//! An identity is a Package URL without its version, the name a
//! dependency has where its declaration says it is published. A
//! release's identity is the same Package URL with its version, so every
//! scan names one release the same way.

use std::fmt;

use serde::{Serialize, Serializer};

/// A dependency's identity: `pkg:<type>/<namespace>/<name>`, lowercased
/// where its type's names are case-insensitive, as GitHub's are.
#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct Identity {
    kind: String,
    namespace: Option<String>,
    name: String,
}

impl Identity {
    /// `pkg:github/<owner>/<repo>`, both lowercased as Package URL's
    /// github type asks.
    pub fn github(owner: &str, repo: &str) -> Identity {
        Identity {
            kind: "github".to_string(),
            namespace: Some(owner.to_ascii_lowercase()),
            name: repo.to_ascii_lowercase(),
        }
    }

    /// The identity `text` spells, `pkg:<type>/[<namespace>/]<name>`, with
    /// no version, qualifier or subpath; none where it spells none.
    pub fn parse(text: &str) -> Option<Identity> {
        let rest = text.strip_prefix("pkg:")?;
        if rest.contains(['@', '?', '#']) {
            return None;
        }
        let (kind, path) = rest.split_once('/')?;
        if kind.is_empty() || path.is_empty() {
            return None;
        }
        let kind = kind.to_ascii_lowercase();
        let (namespace, name) = match path.rsplit_once('/') {
            Some((namespace, name)) => (Some(namespace.to_string()), name.to_string()),
            None => (None, path.to_string()),
        };
        if name.is_empty() || namespace.as_deref() == Some("") {
            return None;
        }
        if kind == "github" {
            let namespace = namespace?;
            return Some(Identity::github(&namespace, &name));
        }
        Some(Identity {
            kind,
            namespace,
            name,
        })
    }

    /// The Package URL type: `github`, `npm`, `cargo`.
    pub fn kind(&self) -> &str {
        &self.kind
    }

    pub fn namespace(&self) -> Option<&str> {
        self.namespace.as_deref()
    }

    pub fn name(&self) -> &str {
        &self.name
    }

    /// The owner and repository of a `pkg:github` identity.
    pub fn github_repository(&self) -> Option<(&str, &str)> {
        (self.kind == "github").then(|| {
            (
                self.namespace.as_deref().unwrap_or_default(),
                self.name.as_str(),
            )
        })
    }

    /// The release's identity: this Package URL with `version`, in the
    /// normal spelling of the dependency's version rules.
    pub fn release(&self, version: &str) -> String {
        format!("{self}@{version}")
    }
}

/// What follows the host of a URL whose host is GitHub's, `github.com` or
/// `www.github.com` and no other, after any scheme, user and port; none
/// for a URL on any other host. A URL with a scheme,
/// `git+ssh://git@github.com/o/r.git`, and git's short form,
/// `git@github.com:o/r.git`, are each read, the latter after a scheme too,
/// as npm writes it.
pub fn on_github(url: &str) -> Option<&str> {
    let (rest, short) = match url.split_once("://") {
        Some((scheme, rest)) => {
            let named = !scheme.is_empty()
                && scheme
                    .chars()
                    .all(|c| c.is_ascii_alphanumeric() || matches!(c, '+' | '-' | '.'));
            if !named {
                return None;
            }
            (rest, false)
        }
        None => (url, true),
    };
    let end = rest.find(['/', '?', '#']).unwrap_or(rest.len());
    let authority = &rest[..end];
    let start = authority.rfind('@').map_or(0, |at| at + 1);
    let host_port = &authority[start..];
    let (host, path) = match host_port.split_once(':') {
        // A port, all digits, is no part of the path.
        Some((host, port))
            if !short && !port.is_empty() && port.bytes().all(|b| b.is_ascii_digit()) =>
        {
            (host, &rest[end..])
        }
        // git's short form: what follows the `:` is the path.
        Some((host, _)) => (host, &rest[start + host.len() + 1..]),
        None if short => return None,
        None => (host_port, &rest[end..]),
    };
    (host.eq_ignore_ascii_case("github.com") || host.eq_ignore_ascii_case("www.github.com"))
        .then(|| path.trim_start_matches('/'))
}

impl fmt::Display for Identity {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match &self.namespace {
            Some(namespace) => write!(f, "pkg:{}/{}/{}", self.kind, namespace, self.name),
            None => write!(f, "pkg:{}/{}", self.kind, self.name),
        }
    }
}

impl Serialize for Identity {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        serializer.collect_str(self)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_github_identity_is_lowercased_and_reads_back() {
        let identity = Identity::github("NixOS", "nixpkgs");
        assert_eq!(identity.to_string(), "pkg:github/nixos/nixpkgs");
        assert_eq!(
            Identity::parse("pkg:github/NixOS/nixpkgs"),
            Some(identity.clone())
        );
        assert_eq!(identity.release("1.2.3"), "pkg:github/nixos/nixpkgs@1.2.3");
    }

    /// GitHub is a URL's host, never a part of another host's name or of
    /// its path.
    #[test]
    fn c2_github_is_a_urls_host() {
        let cases = [
            ("git+https://github.com/a/b.git", Some("a/b.git")),
            ("https://www.github.com/a/b", Some("a/b")),
            ("git+ssh://git@github.com/a/b.git#v1", Some("a/b.git#v1")),
            ("git+ssh://git@github.com:a/b.git", Some("a/b.git")),
            ("git@github.com:a/b.git", Some("a/b.git")),
            ("https://GitHub.com:443/a/b", Some("a/b")),
            (
                "git+https://github.com/a/b.git@v1.2.0",
                Some("a/b.git@v1.2.0"),
            ),
            ("git+https://notgithub.com/a/b.git", None),
            ("https://github.example.com/a/b", None),
            ("https://github.com.example.com/a/b", None),
            ("https://example.com/github.com/a/b", None),
            ("https://user@example.com/@github.com/a/b", None),
            ("github:a/b", None),
            ("a/b", None),
        ];
        for (url, path) in cases {
            assert_eq!(on_github(url), path, "{url}");
        }
    }

    #[test]
    fn a_version_or_a_missing_name_is_no_identity() {
        assert_eq!(Identity::parse("pkg:github/jdx/mise@1.0.0"), None);
        assert_eq!(Identity::parse("pkg:github/"), None);
        assert_eq!(Identity::parse("github/jdx/mise"), None);
        assert_eq!(
            Identity::parse("pkg:npm/react").map(|i| i.to_string()),
            Some("pkg:npm/react".to_string())
        );
    }
}
