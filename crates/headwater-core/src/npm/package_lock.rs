//! `package-lock.json` and `npm-shrinkwrap.json`: the version installed at
//! the path Node resolves a package from, the member's own `node_modules`
//! first and then each directory above it; or, in a lock of the first
//! version, the top-level `dependencies`, which writes an alias's version
//! after its package's name and a git dependency's as its ref.

use serde_json::Value;

use crate::files;

pub struct Lock {
    value: Value,
}

impl Lock {
    pub fn parse(text: &str) -> Result<Lock, String> {
        let value: Value = serde_json::from_str(text).map_err(|e| e.to_string())?;
        if !value.is_object() {
            return Err("it is not a JSON object".to_string());
        }
        Ok(Lock { value })
    }

    /// The version installed for `name` as the package in `member`, its
    /// directory from the lock's, resolves it.
    pub fn resolve(&self, member: &str, name: &str) -> Option<String> {
        if let Some(packages) = self.value.get("packages").and_then(Value::as_object) {
            let mut dir = Some(member);
            while let Some(at) = dir {
                let key = files::join(at, &format!("node_modules/{name}"));
                if let Some(entry) = packages.get(&key) {
                    return entry
                        .get("version")
                        .and_then(Value::as_str)
                        .map(str::to_string);
                }
                dir = (!at.is_empty()).then(|| files::parent(at));
            }
            return None;
        }
        let version = self
            .value
            .get("dependencies")?
            .get(name)?
            .get("version")?
            .as_str()?;
        // The first version writes an alias's version after its package's
        // name, `npm:preact@10.24.3`, a scope's leading `@` kept with it.
        Some(match version.strip_prefix("npm:") {
            Some(alias) => {
                let scoped = usize::from(alias.starts_with('@'));
                alias[scoped..]
                    .split_once('@')
                    .map_or(alias, |(_, version)| version)
                    .to_string()
            }
            None => version.to_string(),
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_first_version_lock_names_its_top_level_dependencies() {
        let lock = Lock::parse(
            r#"{"lockfileVersion": 1, "dependencies": {"react": {"version": "16.14.0"}}}"#,
        )
        .unwrap();
        assert_eq!(lock.resolve("", "react").as_deref(), Some("16.14.0"));
        assert!(Lock::parse("[]").is_err());
    }
}
