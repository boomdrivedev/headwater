//! `bun.lock`, bun's text lockfile: JSON with trailing commas. Its
//! `packages` names each installed package by the path bun resolves it
//! from, `<name>` where hoisted and `<workspace>/<name>` where a
//! workspace member holds its own, each with `<name>@<version>` first.

use serde_json::Value;

pub struct Lock {
    value: Value,
}

impl Lock {
    pub fn parse(text: &str) -> Result<Lock, String> {
        let value: Value =
            serde_json::from_str(&without_trailing_commas(text)).map_err(|e| e.to_string())?;
        if value.get("packages").and_then(Value::as_object).is_none() {
            return Err("it holds no packages".to_string());
        }
        Ok(Lock { value })
    }

    /// The version installed for `name` as the workspace in `member`, its
    /// directory from the lock's, resolves it.
    pub fn resolve(&self, member: &str, name: &str) -> Option<String> {
        let packages = self.value.get("packages")?.as_object()?;
        let own = self
            .value
            .get("workspaces")
            .and_then(|w| w.get(member))
            .and_then(|w| w.get("name"))
            .and_then(Value::as_str)
            .filter(|_| !member.is_empty())
            .map(|workspace| format!("{workspace}/{name}"));
        let entry = own
            .and_then(|key| packages.get(&key))
            .or_else(|| packages.get(name))?;
        let spec = entry.get(0)?.as_str()?;
        let scoped = usize::from(spec.starts_with('@'));
        let (_, version) = spec[scoped..].split_once('@')?;
        Some(version.to_string())
    }
}

/// The text with each comma that closes an object or an array removed,
/// outside strings, so JSON reads it.
fn without_trailing_commas(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    let mut in_string = false;
    let mut escaped = false;
    let mut pending: Option<usize> = None;
    for c in text.chars() {
        if in_string {
            out.push(c);
            match (escaped, c) {
                (true, _) => escaped = false,
                (false, '\\') => escaped = true,
                (false, '"') => in_string = false,
                _ => {}
            }
            continue;
        }
        match c {
            ',' => {
                pending = Some(out.len());
                out.push(c);
            }
            '}' | ']' => {
                if let Some(at) = pending.take() {
                    out.remove(at);
                }
                out.push(c);
            }
            c if c.is_whitespace() => out.push(c),
            c => {
                pending = None;
                in_string = c == '"';
                out.push(c);
            }
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use crate::declaration::Pin;
    use crate::files::Files;

    const BUN_LOCK: &str = r#"{
  "lockfileVersion": 1,
  "workspaces": {
    "": {
      "name": "app",
      "dependencies": {
        "react": "^18.2.0",
      },
    },
  },
  "packages": {
    "loose-envify": ["loose-envify@1.4.0", "", { "bin": { "loose-envify": "cli.js" } }, "sha512-x,y"],
    "react": ["react@18.3.1", "", { "dependencies": { "loose-envify": "^1.1.0" } }, "sha512-wS+hAgJ"],
  }
}
"#;

    #[test]
    fn c2_bun_lock_resolves_react() {
        let files = Files::inline([
            (
                "web/package.json",
                r#"{"dependencies": {"react": "^18.2.0"}}"#,
            ),
            ("web/bun.lock", BUN_LOCK),
        ]);
        let deps = crate::npm::read(&files).unwrap();
        assert_eq!(deps.dependencies[0].identity.to_string(), "pkg:npm/react");
        assert_eq!(deps.dependencies[0].pin(), Pin::Known("18.3.1".into()));
    }
}
