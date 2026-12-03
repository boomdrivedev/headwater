//! `pnpm-lock.yaml`: each importer, `.` for the root and its directory
//! for a workspace member, names the version it resolved for each of its
//! dependencies, a peer suffix after it cut off: `18.3.1(react@18.3.1)`
//! of the sixth version on, `18.3.1_react@18.3.1` of the fifth.

use serde_yaml_ng::Value;

pub struct Lock {
    value: Value,
}

const FIELDS: [&str; 3] = ["dependencies", "devDependencies", "optionalDependencies"];

impl Lock {
    pub fn parse(text: &str) -> Result<Lock, String> {
        let value: Value = serde_yaml_ng::from_str(text).map_err(|e| e.to_string())?;
        if !value.is_mapping() {
            return Err("it is not a YAML mapping".to_string());
        }
        Ok(Lock { value })
    }

    /// The version the importer in `member`, its directory from the
    /// lock's, resolved for `name`.
    pub fn resolve(&self, member: &str, name: &str) -> Option<String> {
        let importer = if member.is_empty() { "." } else { member };
        // A lock of one package and no workspace names its dependencies
        // at its top level.
        let at = self
            .value
            .get("importers")
            .and_then(|importers| importers.get(importer))
            .unwrap_or(&self.value);
        let entry = FIELDS
            .iter()
            .find_map(|field| at.get(*field).and_then(|deps| deps.get(name)))?;
        let version = match entry {
            Value::String(version) => version.as_str(),
            entry => entry.get("version")?.as_str()?,
        };
        let version = version.split(['(', '_']).next()?;
        version
            .starts_with(|c: char| c.is_ascii_digit())
            .then(|| version.to_string())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::declaration::Pin;
    use crate::files::Files;

    const PNPM_LOCK: &str = "lockfileVersion: '9.0'

importers:

  .:
    dependencies:
      react:
        specifier: ^18.2.0
        version: 18.3.1
      react-dom:
        specifier: ^18.2.0
        version: 18.3.1(react@18.3.1)

  apps/web:
    dependencies:
      ui:
        specifier: workspace:*
        version: link:../../packages/ui

packages:

  react@18.3.1:
    resolution: {integrity: sha512-wS+hAgJ}
";

    #[test]
    fn c2_pnpm_lock_resolves_react() {
        let files = Files::inline([
            (
                "site/package.json",
                r#"{"dependencies": {"react": "^18.2.0", "react-dom": "^18.2.0"}}"#,
            ),
            ("site/pnpm-lock.yaml", PNPM_LOCK),
        ]);
        let deps = crate::npm::read(&files).unwrap();
        let pins: Vec<(String, Pin)> = deps
            .dependencies
            .iter()
            .map(|d| (d.identity.to_string(), d.pin()))
            .collect();
        assert_eq!(
            pins,
            vec![
                ("pkg:npm/react".to_string(), Pin::Known("18.3.1".into())),
                ("pkg:npm/react-dom".to_string(), Pin::Known("18.3.1".into())),
            ]
        );
        let lock = Lock::parse(PNPM_LOCK).unwrap();
        assert_eq!(lock.resolve("apps/web", "ui"), None);
        assert_eq!(
            Lock::parse("dependencies:\n  react: 16.14.0_react@16.14.0\n")
                .unwrap()
                .resolve("", "react")
                .as_deref(),
            Some("16.14.0")
        );
    }
}
