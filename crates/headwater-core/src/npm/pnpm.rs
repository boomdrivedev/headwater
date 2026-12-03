//! `pnpm-lock.yaml`: each importer, `.` for the root and its directory
//! for a workspace member, names the version it resolved for each of its
//! dependencies, a peer suffix after it cut off: `18.3.1(react@18.3.1)`
//! of the sixth version on, `18.3.1_react@18.3.1` of the fifth. An alias's
//! version names its package first, `preact@10.24.3`, and a dependency on
//! GitHub's names its package's entry in `packages`, which gives its
//! version.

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
        let resolved = if version.starts_with(|c: char| c.is_ascii_digit()) {
            version.split(['(', '_']).next()
        } else {
            // An alias: the version after its package's name, a scope's
            // leading `@` kept with the name.
            let version = version.split('(').next()?;
            match version.rfind('@') {
                Some(at) if at > 0 => Some(&version[at + 1..]),
                _ => None,
            }
        };
        match resolved.filter(|v| v.starts_with(|c: char| c.is_ascii_digit())) {
            Some(version) => Some(version.to_string()),
            None => self.package_version(name, version),
        }
    }

    /// The version of the package an importer names by its URL or path,
    /// as pnpm writes a dependency on GitHub: the `version` of its entry in
    /// `packages`, keyed `<name>@<importer's version>` of the ninth
    /// version, and by the importer's version, with or without a leading
    /// `/`, of the fifth and sixth.
    fn package_version(&self, name: &str, version: &str) -> Option<String> {
        let packages = self.value.get("packages")?;
        let bare = version.split('(').next().unwrap_or(version);
        [version, bare]
            .iter()
            .flat_map(|v| [format!("{name}@{v}"), v.to_string(), format!("/{v}")])
            .find_map(|key| packages.get(key.as_str()))
            .and_then(|entry| entry.get("version"))
            .and_then(Value::as_str)
            .map(str::to_string)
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

    /// 3, C.2: a dependency on GitHub's importer names its package's entry,
    /// whose version is the pin, in a lock of the ninth version and of the
    /// sixth.
    #[test]
    fn c2_pnpm_lock_resolves_a_github_dependency() {
        let ninth = "lockfileVersion: '9.0'

importers:

  .:
    dependencies:
      cli:
        specifier: github:acme/cli#4b7bdae
        version: https://codeload.github.com/acme/cli/tar.gz/4b7bdae0c1f5

packages:

  cli@https://codeload.github.com/acme/cli/tar.gz/4b7bdae0c1f5:
    resolution: {tarball: https://codeload.github.com/acme/cli/tar.gz/4b7bdae0c1f5}
    version: 1.2.0
";
        let sixth = "lockfileVersion: '6.0'

dependencies:
  cli:
    specifier: github:acme/cli#4b7bdae
    version: github.com/acme/cli/4b7bdae0c1f5

packages:

  github.com/acme/cli/4b7bdae0c1f5:
    resolution: {tarball: https://codeload.github.com/acme/cli/tar.gz/4b7bdae0c1f5}
    name: cli
    version: 1.2.0
    dev: false
";
        let manifest = r#"{"dependencies": {"cli": "github:acme/cli#4b7bdae"}}"#;
        let files = Files::inline([
            ("a/package.json", manifest),
            ("a/pnpm-lock.yaml", ninth),
            ("b/package.json", manifest),
            ("b/pnpm-lock.yaml", sixth),
        ]);
        let deps = crate::npm::read(&files).unwrap();
        assert!(deps.unread.is_empty(), "{deps:?}");
        let pins: Vec<(String, Pin)> = deps
            .dependencies
            .iter()
            .flat_map(|d| {
                d.declarations
                    .iter()
                    .map(|x| (d.identity.to_string(), x.pin.clone()))
            })
            .collect();
        assert_eq!(
            pins,
            vec![
                (
                    "pkg:github/acme/cli".to_string(),
                    Pin::Known("1.2.0".into())
                ),
                (
                    "pkg:github/acme/cli".to_string(),
                    Pin::Known("1.2.0".into())
                ),
            ]
        );
    }

    /// 3, C.2: an alias's version names its package, and the pin is the
    /// version after the package's name.
    #[test]
    fn c2_pnpm_lock_resolves_an_alias() {
        let lock = "lockfileVersion: '9.0'

importers:

  .:
    dependencies:
      react:
        specifier: npm:preact@^10.24.0
        version: preact@10.24.3
      ui:
        specifier: npm:@acme/ui@^2.0.0
        version: '@acme/ui@2.1.0(react@18.3.1)'
      cli:
        specifier: github:acme/cli
        version: https://codeload.github.com/acme/cli/tar.gz/4b7bdae
";
        let files = Files::inline([
            (
                "package.json",
                r#"{"dependencies": {"react": "npm:preact@^10.24.0", "ui": "npm:@acme/ui@^2.0.0"}}"#,
            ),
            ("pnpm-lock.yaml", lock),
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
                ("pkg:npm/preact".to_string(), Pin::Known("10.24.3".into())),
                ("pkg:npm/%40acme/ui".to_string(), Pin::Known("2.1.0".into())),
            ]
        );
        assert_eq!(Lock::parse(lock).unwrap().resolve("", "cli"), None);
    }
}
