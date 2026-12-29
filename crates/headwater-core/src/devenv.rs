//! The devenv dependency description: each input of the root of
//! `devenv.lock`, a lock of `flake.lock`'s form, read as the flake
//! description reads its lock, its claims the lines of `devenv.yaml` that
//! give the input's URL; a tool's archive input is a declaration of the
//! tool, as in a flake. It reads the lock alone and evaluates no Nix.
//!
//! The move of an input pinned at a tag, or at a revision moved to a
//! commit, edits its claims' lines as a flake input's move does, then
//! locks the one input with `devenv update <input>`; an input on a ref
//! moves to a commit by `devenv update <input>` alone.

use crate::config::Config;
use crate::declaration::{Declaration, Deps};
use crate::files::Files;
use crate::flake::NixLock;

/// The profile's name in a binding and a report.
pub const PROFILE: &str = "devenv";

/// The devenv profile: `devenv.lock`, its claims in `devenv.yaml`, locked
/// input by input with `devenv update <input>`.
pub const DEVENV: NixLock = NixLock {
    profile: PROFILE,
    lock: "devenv.lock",
    claims: "devenv.yaml",
    relock: devenv_update,
    update: devenv_update,
};

fn devenv_update(input: &str) -> String {
    format!("devenv update {input}")
}

/// What the profile reads of a repository state from its tracked
/// `devenv.lock` and `devenv.yaml` under its `binding`, which names the
/// component of a tool's archive; none where it tracks no lock.
pub fn read(files: &Files, binding: &Config) -> Option<Deps> {
    DEVENV.read(files, binding)
}

/// The move of a devenv input to `version`, a release attested at `tags`.
pub fn describe_move(declaration: &Declaration, version: &str, tags: &[String]) -> Option<String> {
    DEVENV.describe_move(declaration, version, tags)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::declaration::{Dependency, Pin};

    /// What the description reads of `files` under no binding.
    fn read(files: &Files) -> Option<Deps> {
        super::read(files, &Config::default())
    }

    const SCHEMAS_AT: &str = "3713d3138a934704e357f70c646e2c693f96c8ba";

    /// weir's `devenv.yaml`, its schema sets at a revision on line 15.
    const YAML: &str = "inputs:
  nixpkgs:
    url: github:cachix/devenv-nixpkgs/rolling
  treefmt-nix:
    url: github:numtide/treefmt-nix
    inputs:
      nixpkgs:
        follows: nixpkgs
  git-hooks:
    url: github:cachix/git-hooks.nix
    inputs:
      nixpkgs:
        follows: nixpkgs
  schemas:
    url: github:boomdrivedev/schemas/3713d3138a934704e357f70c646e2c693f96c8ba
    flake: false
";

    /// weir's `devenv.lock`, each node's hash and date left out, with an
    /// input of its root that follows another's.
    const LOCK: &str = r#"{
  "nodes": {
    "devenv": {
      "locked": {"dir": "src/modules", "owner": "cachix", "repo": "devenv", "rev": "a73c5b84c9527760f009232988466763068f9f61", "type": "github"},
      "original": {"dir": "src/modules", "owner": "cachix", "repo": "devenv", "type": "github"}
    },
    "flake-compat": {
      "locked": {"owner": "NixOS", "repo": "flake-compat", "rev": "5edf11c44bc78a0d334f6334cdaf7d60d732daab", "type": "github"},
      "original": {"owner": "NixOS", "repo": "flake-compat", "type": "github"}
    },
    "git-hooks": {
      "inputs": {"flake-compat": "flake-compat", "nixpkgs": ["nixpkgs"]},
      "locked": {"owner": "cachix", "repo": "git-hooks.nix", "rev": "a0e4241b51206fbcbf52fd322eb5f0cd80f153c4", "type": "github"},
      "original": {"owner": "cachix", "repo": "git-hooks.nix", "type": "github"}
    },
    "nixpkgs": {
      "inputs": {"nixpkgs-src": "nixpkgs-src"},
      "locked": {"owner": "cachix", "repo": "devenv-nixpkgs", "rev": "c2f38fe7f9e04d9aadd354d380f2bd40531d9737", "type": "github"},
      "original": {"owner": "cachix", "ref": "rolling", "repo": "devenv-nixpkgs", "type": "github"}
    },
    "nixpkgs-src": {
      "locked": {"owner": "NixOS", "repo": "nixpkgs", "rev": "c7def046b9a883d46974757852106483d741586f", "type": "github"},
      "original": {"owner": "NixOS", "ref": "nixpkgs-unstable", "repo": "nixpkgs", "type": "github"}
    },
    "root": {
      "inputs": {
        "devenv": "devenv",
        "followed": ["git-hooks", "nixpkgs"],
        "git-hooks": "git-hooks",
        "nixpkgs": "nixpkgs",
        "schemas": "schemas",
        "treefmt-nix": "treefmt-nix"
      }
    },
    "schemas": {
      "locked": {"owner": "boomdrivedev", "repo": "schemas", "rev": "3713d3138a934704e357f70c646e2c693f96c8ba", "type": "github"},
      "original": {"owner": "boomdrivedev", "repo": "schemas", "rev": "3713d3138a934704e357f70c646e2c693f96c8ba", "type": "github"}
    },
    "treefmt-nix": {
      "inputs": {"nixpkgs": ["nixpkgs"]},
      "locked": {"owner": "numtide", "repo": "treefmt-nix", "rev": "4cfe8d7065cc8ca91c0a50361b6dd74920eeb1f5", "type": "github"},
      "original": {"owner": "numtide", "repo": "treefmt-nix", "type": "github"}
    }
  },
  "root": "root",
  "version": 7
}"#;

    fn weir() -> Deps {
        read(&Files::inline([
            ("devenv.lock", LOCK),
            ("devenv.yaml", YAML),
        ]))
        .unwrap()
    }

    fn dependency<'a>(deps: &'a Deps, identity: &str) -> &'a Dependency {
        deps.dependencies
            .iter()
            .find(|d| d.identity.to_string() == identity)
            .unwrap_or_else(|| panic!("no dependency {identity}"))
    }

    #[test]
    fn branch_pin_devenv_reads_each_root_input() {
        let deps = weir();
        let identities: Vec<String> = deps
            .dependencies
            .iter()
            .map(|d| d.identity.to_string())
            .collect();
        assert_eq!(
            identities,
            [
                "pkg:github/boomdrivedev/schemas",
                "pkg:github/cachix/devenv",
                "pkg:github/cachix/devenv-nixpkgs",
                "pkg:github/cachix/git-hooks.nix",
                "pkg:github/numtide/treefmt-nix",
            ]
        );
        assert!(deps.unread.is_empty(), "{:?}", deps.unread);
        let schemas = &dependency(&deps, "pkg:github/boomdrivedev/schemas").declarations[0];
        assert_eq!(schemas.description, "devenv");
        assert_eq!(schemas.location, "devenv.lock#/nodes/schemas");
        assert_eq!(schemas.label.as_deref(), Some("schemas"));
        assert!(
            matches!(&schemas.pin, Pin::Unknown(why) if why.contains(SCHEMAS_AT)),
            "{:?}",
            schemas.pin
        );
        // The input that follows another's is no declaration of its own.
        assert!(deps
            .dependencies
            .iter()
            .flat_map(|d| &d.declarations)
            .all(|d| d.label.as_deref() != Some("followed")));
    }

    #[test]
    fn branch_pin_devenv_an_input_of_another_type_is_unread() {
        let lock = LOCK.replace(
            r#""original": {"owner": "numtide", "repo": "treefmt-nix", "type": "github"}"#,
            r#""original": {"type": "tarball", "url": "https://example.invalid/treefmt.tar.gz"}"#,
        );
        let deps = read(&Files::inline([("devenv.lock", lock.as_str())])).unwrap();
        assert_eq!(deps.unread.len(), 1);
        assert_eq!(deps.unread[0].description, "devenv");
        assert_eq!(deps.unread[0].location, "devenv.lock#/nodes/treefmt-nix");
        assert!(deps.unread[0].reason.contains("type tarball"));
        assert!(deps
            .dependencies
            .iter()
            .all(|d| d.identity.to_string() != "pkg:github/numtide/treefmt-nix"));
    }

    #[test]
    fn repository_scope_a_devenv_tarball_gives_its_type_and_address() {
        let url = "https://pkgs.superlogical.com/rex/nix/stable/1.0.1.tar.gz";
        let lock = LOCK.replace(
            r#""original": {"owner": "numtide", "repo": "treefmt-nix", "type": "github"}"#,
            &format!(r#""original": {{"type": "tarball", "url": "{url}"}}"#),
        );
        let deps = read(&Files::inline([("devenv.lock", lock.as_str())])).unwrap();
        let input = deps.unread[0].input.as_ref().unwrap();
        assert_eq!(input.kind, "tarball");
        assert_eq!(input.address, url);
    }

    #[test]
    fn branch_pin_devenv_carries_the_locked_revision() {
        let deps = weir();
        let schemas = &dependency(&deps, "pkg:github/boomdrivedev/schemas").declarations[0];
        assert_eq!(schemas.revision.as_deref(), Some(SCHEMAS_AT));
        assert_eq!(
            schemas.says,
            "github:boomdrivedev/schemas/3713d3138a934704e357f70c646e2c693f96c8ba"
        );
        let nixpkgs = &dependency(&deps, "pkg:github/cachix/devenv-nixpkgs").declarations[0];
        assert!(matches!(&nixpkgs.pin, Pin::Unknown(why) if why.contains("rolling")));
        assert_eq!(
            nixpkgs.revision.as_deref(),
            Some("c2f38fe7f9e04d9aadd354d380f2bd40531d9737")
        );
    }

    #[test]
    fn branch_pin_devenv_claims_are_lines_of_devenv_yaml() {
        let deps = weir();
        let claims = |identity: &str| dependency(&deps, identity).declarations[0].claims.clone();
        assert_eq!(
            claims("pkg:github/boomdrivedev/schemas"),
            ["devenv.yaml:15"]
        );
        assert_eq!(
            claims("pkg:github/cachix/devenv-nixpkgs"),
            ["devenv.yaml:3"]
        );
        // A URL that ends at the line's end claims its line.
        assert_eq!(claims("pkg:github/numtide/treefmt-nix"), ["devenv.yaml:5"]);
    }

    #[test]
    fn branch_pin_devenv_an_input_devenv_adds_has_no_claim() {
        let deps = weir();
        let devenv = &dependency(&deps, "pkg:github/cachix/devenv").declarations[0];
        assert_eq!(devenv.label.as_deref(), Some("devenv"));
        // `github:cachix/devenv-nixpkgs` names another repository.
        assert!(devenv.claims.is_empty(), "{:?}", devenv.claims);
    }

    #[test]
    fn branch_pin_devenv_a_broken_lock_is_unread() {
        let deps = read(&Files::inline([("devenv.lock", "{ not json")])).unwrap();
        assert!(deps.dependencies.is_empty());
        assert_eq!(deps.unread.len(), 1);
        assert_eq!(deps.unread[0].location, "devenv.lock");
        assert_eq!(deps.unread[0].description, "devenv");
        let rootless = read(&Files::inline([("devenv.lock", r#"{"nodes": {}}"#)])).unwrap();
        assert_eq!(rootless.unread[0].location, "devenv.lock");
        // A checkout that tracks no lock does not bind the description.
        assert!(read(&Files::inline([("devenv.yaml", YAML)])).is_none());
    }

    /// What the description reads of `devenv.lock` whose one input `cli`
    /// is a `flake: false` one at `url`, given on line 9 of `devenv.yaml`,
    /// under `binding`.
    fn file_at(url: &str, binding: &str) -> Deps {
        let lock = serde_json::json!({
            "nodes": {
                "cli": {
                    "flake": false,
                    "locked": {"narHash": "sha256-AAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAA=", "type": "tarball", "url": url},
                    "original": {"type": "tarball", "url": url}
                },
                "root": {"inputs": {"cli": "cli"}}
            },
            "root": "root",
            "version": 7
        })
        .to_string();
        let yaml = format!("inputs:\n{}  cli:\n    url: {url}\n", "\n".repeat(6));
        super::read(
            &Files::inline([("devenv.lock", lock.as_str()), ("devenv.yaml", &yaml)]),
            &Config::parse(binding).unwrap(),
        )
        .unwrap()
    }

    const CLI: &str =
        "https://github.com/acme/cli/releases/download/v1.2.3/cli-x86_64-linux.tar.gz";

    #[test]
    fn devenv_file_is_a_pin_of_its_repository() {
        let deps = file_at(CLI, "");
        assert!(deps.unread.is_empty(), "{:?}", deps.unread);
        let cli = &dependency(&deps, "pkg:github/acme/cli").declarations[0];
        assert_eq!(cli.description, "devenv");
        assert_eq!(cli.location, "devenv.lock#/nodes/cli");
        assert_eq!(cli.pin, Pin::Known("1.2.3".into()));
        assert_eq!(cli.revision, None);
        assert_eq!(cli.claims, ["devenv.yaml:9"]);
    }

    #[test]
    fn devenv_file_reads_under_its_binding() {
        let url = "https://github.com/acme/tools/releases/download/cli-v1.2.3/linux.tar.gz";
        let unread = file_at(url, "");
        assert!(unread.dependencies.is_empty(), "{unread:?}");
        assert!(unread.unread[0].reason.contains("type tarball"));
        let deps = file_at(
            url,
            "[[timber]]\nidentities = [\"pkg:github/acme/tools\"]\nchannel = \"stable\"\ncomponent = \"cli\"\n",
        );
        let cli = &dependency(&deps, "pkg:github/acme/tools").declarations[0];
        assert_eq!(cli.pin, Pin::Known("1.2.3".into()));
    }

    #[test]
    fn devenv_file_moves_by_devenv_update() {
        let deps = file_at(CLI, "");
        let cli = &dependency(&deps, "pkg:github/acme/cli").declarations[0];
        assert_eq!(
            describe_move(cli, "1.3.0", &["v1.3.0".into()]).as_deref(),
            Some(
                r"sed -i.orig -E -e '9s#([/=])v1\.2\.3([^A-Za-z0-9._@+-]|$)#\1v1.3.0\2#' devenv.yaml && rm devenv.yaml.orig && devenv update cli"
            )
        );
    }

    const HEAD: &str = "1a77e0c4d2b3f6a7e8c9d0b1a2f3e4d5c6b7a8f9";

    #[test]
    fn branch_pin_move_a_devenv_revision_moves_by_its_claims() {
        let deps = weir();
        let schemas = &dependency(&deps, "pkg:github/boomdrivedev/schemas").declarations[0];
        assert_eq!(
            describe_move(schemas, HEAD, &[]).as_deref(),
            Some(
                r"sed -i.orig -E -e '15s#([/=])3713d3138a934704e357f70c646e2c693f96c8ba([^A-Za-z0-9._@+-]|$)#\11a77e0c4d2b3f6a7e8c9d0b1a2f3e4d5c6b7a8f9\2#' devenv.yaml && rm devenv.yaml.orig && devenv update schemas"
            )
        );
    }

    #[test]
    fn branch_pin_move_a_devenv_branch_moves_by_devenv_update() {
        let lock = LOCK.replace(
            r#""original": {"owner": "boomdrivedev", "repo": "schemas", "rev": "3713d3138a934704e357f70c646e2c693f96c8ba", "type": "github"}"#,
            r#""original": {"owner": "boomdrivedev", "ref": "stable", "repo": "schemas", "type": "github"}"#,
        );
        let yaml = YAML.replace(SCHEMAS_AT, "stable");
        let deps = read(&Files::inline([
            ("devenv.lock", lock.as_str()),
            ("devenv.yaml", &yaml),
        ]))
        .unwrap();
        let schemas = &dependency(&deps, "pkg:github/boomdrivedev/schemas").declarations[0];
        assert_eq!(schemas.revision.as_deref(), Some(SCHEMAS_AT));
        assert_eq!(
            describe_move(schemas, HEAD, &[]).as_deref(),
            Some("devenv update schemas")
        );
        // A branch moved to a version spells no move.
        assert_eq!(describe_move(schemas, "25.05", &["25.05".into()]), None);
    }

    #[test]
    fn branch_pin_devenv_a_tag_moves_by_its_claims_and_devenv_update() {
        // `sluice`'s URL on line 9.
        let yaml = format!(
            "inputs:\n{}  sluice:\n    url: github:boomdrivedev/sluice/v0.97.2\n",
            "\n".repeat(6)
        );
        let lock = r#"{
  "nodes": {
    "root": {"inputs": {"sluice": "sluice"}},
    "sluice": {
      "locked": {"owner": "boomdrivedev", "repo": "sluice", "rev": "f16039c0a1b2c3d4e5f6a7b8c9d0e1f2a3b4c5d6", "type": "github"},
      "original": {"owner": "boomdrivedev", "ref": "v0.97.2", "repo": "sluice", "type": "github"}
    }
  },
  "root": "root",
  "version": 7
}"#;
        let deps = read(&Files::inline([
            ("devenv.lock", lock),
            ("devenv.yaml", &yaml),
        ]))
        .unwrap();
        let sluice = &deps.dependencies[0].declarations[0];
        assert_eq!(sluice.pin, Pin::Known("0.97.2".into()));
        assert_eq!(sluice.claims, ["devenv.yaml:9"]);
        assert_eq!(
            describe_move(sluice, "0.97.5", &["v0.97.5".into()]).as_deref(),
            Some(
                r"sed -i.orig -E -e '9s#([/=])v0\.97\.2([^A-Za-z0-9._@+-]|$)#\1v0.97.5\2#' devenv.yaml && rm devenv.yaml.orig && devenv update sluice"
            )
        );
    }
}
