//! The reading and moves of a Nix lock, and the Nix flake dependency
//! description over it. A Nix lock is `flake.lock`, or a lock of its form
//! such as `devenv.lock`: each input of its root, never one that follows
//! another's, is a declaration labelled by the input's name, its claims the
//! lines of the file beside it that give the input's URL. The pin is the
//! version the ref the lock records for the input spells as a tag; unknown
//! where that ref spells no version, as a branch does, or the input names a
//! revision or no ref. It reads the lock alone and evaluates no Nix.
//!
//! The move of an input pinned at a tag to a release is one shell command:
//! a `sed` edit of each line that claims the input, from the ref the lock
//! records to the release's tag, then the profile's lock, which locks the
//! changed input alone: `nix flake lock` for a flake. The move of an input
//! not pinned at a tag, whose lock records a revision, to a commit is the
//! same edit from the revision the input names to the commit, then the
//! profile's lock; or, where the input names a ref or none, the profile's
//! update of the one input, which locks it anew: `nix flake update
//! <input>` for a flake.

use serde_json::Value;

use crate::declaration::{Declaration, Dependency, Deps, Input, Pin, Unread};
use crate::files::Files;
use crate::identity::Identity;
use crate::version::TagScheme;

/// The profile's name in a binding and a report.
pub const PROFILE: &str = "nix-flake";

/// A dependency description over a Nix lock: its profile's name, the lock
/// it reads, the file its claims are lines of, and how it locks an input
/// anew.
#[derive(Clone, Copy, Debug)]
pub struct NixLock {
    /// The profile's name in a binding and a report.
    pub profile: &'static str,
    /// The lock read, as `flake.lock`.
    pub lock: &'static str,
    /// The file whose lines give each input's URL, as `flake.nix`.
    pub claims: &'static str,
    /// The command that locks the input of the name given anew once its
    /// claims' lines are edited.
    pub relock: fn(&str) -> String,
    /// The command that locks the one input of the name given anew at its
    /// ref, or its repository's default branch where it names none.
    pub update: fn(&str) -> String,
}

/// The Nix flake profile: `flake.lock`, its claims in `flake.nix`, locked
/// by `nix flake lock`, which locks each changed input alone.
pub const FLAKE: NixLock = NixLock {
    profile: PROFILE,
    lock: "flake.lock",
    claims: "flake.nix",
    relock: nix_flake_lock,
    update: nix_flake_update,
};

fn nix_flake_lock(_input: &str) -> String {
    "nix flake lock".to_string()
}

fn nix_flake_update(input: &str) -> String {
    format!("nix flake update {input}")
}

/// What the flake profile reads of a repository state.
pub fn read(files: &Files) -> Option<Deps> {
    FLAKE.read(files)
}

/// The move of a flake input to `version`, a release attested at `tags`.
pub fn describe_move(declaration: &Declaration, version: &str, tags: &[String]) -> Option<String> {
    FLAKE.describe_move(declaration, version, tags)
}

impl NixLock {
    /// What the profile reads of a repository state from its tracked lock
    /// and claims file, as they stand; none where it tracks no lock, so
    /// that a repository that binds no description binds this one only
    /// where it tracks a lock.
    pub fn read(&self, files: &Files) -> Option<Deps> {
        let lock = files.text(self.lock)?;
        let claims = files.text(self.claims);
        let claims = claims.as_deref();
        let parsed: Value = match serde_json::from_str(&lock) {
            Ok(value) => value,
            Err(error) => return Some(self.unparsed(format!("the lock does not parse: {error}"))),
        };
        let root_name = parsed.get("root").and_then(Value::as_str).unwrap_or("root");
        let Some(nodes) = parsed.get("nodes").and_then(Value::as_object) else {
            return Some(self.unparsed("the lock holds no nodes".to_string()));
        };
        let Some(inputs) = nodes
            .get(root_name)
            .and_then(|root| root.get("inputs"))
            .and_then(Value::as_object)
        else {
            return Some(
                self.unparsed(format!("the lock's root node {root_name} holds no inputs")),
            );
        };
        let mut deps = Deps::default();
        for (input, target) in inputs {
            // An input that follows another's names a path, a list: it is the
            // other's, and never a declaration of its own.
            let Some(node_name) = target.as_str() else {
                continue;
            };
            let location = format!("{}#/nodes/{node_name}", self.lock);
            let Some(node) = nodes.get(node_name) else {
                deps.unread.push(self.unread(
                    &location,
                    format!("the root's input {input} names no node {node_name}"),
                    None,
                ));
                continue;
            };
            match self.declaration(input, node, &location, claims) {
                Ok((identity, declaration)) => deps.dependencies.push(Dependency {
                    identity,
                    declarations: vec![declaration],
                }),
                Err(reason) => deps
                    .unread
                    .push(self.unread(&location, reason, input_of(node))),
            }
        }
        Some(Deps::merge([deps]))
    }

    fn unparsed(&self, reason: String) -> Deps {
        Deps {
            dependencies: vec![],
            unread: vec![self.unread(self.lock, reason, None)],
        }
    }

    fn unread(&self, location: &str, reason: String, input: Option<Input>) -> Unread {
        Unread {
            description: self.profile.to_string(),
            location: location.to_string(),
            reason,
            input,
        }
    }

    fn declaration(
        &self,
        input: &str,
        node: &Value,
        location: &str,
        claims: Option<&str>,
    ) -> Result<(Identity, Declaration), String> {
        let original = node
            .get("original")
            .ok_or_else(|| format!("the input {input} records no original reference"))?;
        let kind = text(original, "type").unwrap_or("unknown");
        if kind != "github" {
            return Err(format!(
                "the input {input} is of type {kind}, and only an input the lock records on GitHub has an identity (C.2)"
            ));
        }
        let (Some(owner), Some(repo)) = (text(original, "owner"), text(original, "repo")) else {
            return Err(format!("the input {input} names no owner and repository"));
        };
        let identity = Identity::github(owner, repo);
        let reference = text(original, "ref");
        let revision = text(original, "rev");
        let says = match reference.or(revision) {
            Some(at) => format!("github:{owner}/{repo}/{at}"),
            None => format!("github:{owner}/{repo}"),
        };
        let (pin, tag_scheme) = match (reference, revision) {
            (Some(reference), _) => match TagScheme::of_ref(reference) {
                Some((scheme, version)) => (Pin::Known(version), Some(scheme)),
                None => (
                    Pin::Unknown(format!("the ref {reference} spells no version")),
                    None,
                ),
            },
            (None, Some(revision)) => (
                Pin::Unknown(format!(
                    "the input names the revision {revision}, not a tag"
                )),
                None,
            ),
            (None, None) => (Pin::Unknown("the input names no ref".to_string()), None),
        };
        Ok((
            identity.clone(),
            Declaration {
                description: self.profile.to_string(),
                location: location.to_string(),
                says,
                pin,
                label: Some(input.to_string()),
                tag_scheme,
                range: None,
                claims: self.claims(claims, owner, repo),
                upstream: Some(identity),
                registry: None,
                tool: None,
                revision: node
                    .get("locked")
                    .and_then(|locked| text(locked, "rev"))
                    .map(str::to_string),
            },
        ))
    }

    /// The move of `declaration`'s input to `version`, a release attested
    /// at `tags`. Pinned at a tag: an edit of each claim's line from the
    /// ref the lock records to the release's tag, then the profile's lock;
    /// none where the input has no claim, or no attested tag spells a
    /// version as a pin's ref does. Otherwise, see
    /// [`NixLock::move_to_commit`].
    pub fn describe_move(
        &self,
        declaration: &Declaration,
        version: &str,
        tags: &[String],
    ) -> Option<String> {
        if !matches!(declaration.pin, Pin::Known(_)) {
            return self.move_to_commit(declaration, version);
        }
        let scheme = declaration.tag_scheme.as_ref()?;
        let tag = tag(scheme, version, tags)?;
        // A known pin's ref holds no `/`, so it is the text after the last one.
        let reference = declaration.says.rsplit('/').next()?;
        self.edit_and_relock(declaration, reference, &tag)
    }

    /// The move of an input not pinned at a tag, whose lock records a
    /// revision, to `commit`, forty hexadecimal digits: where the input
    /// names its revision, an edit of each claim's line from it to the
    /// commit, then the profile's lock; where it names a ref or none, the
    /// profile's update of the one input. None for any other version, for
    /// a lock that records no revision, and for a revision with no claim.
    fn move_to_commit(&self, declaration: &Declaration, commit: &str) -> Option<String> {
        if commit.len() != 40 || !commit.bytes().all(|b| b.is_ascii_hexdigit()) {
            return None;
        }
        declaration.revision.as_ref()?;
        let input = declaration.label.as_deref()?;
        // `says` is `github:<owner>/<repo>`, then `/<ref>` or `/<rev>` where
        // the input names one; a revision is a commit's forty digits.
        let named = declaration
            .says
            .strip_prefix("github:")?
            .splitn(3, '/')
            .nth(2)
            .filter(|at| at.len() == 40 && at.bytes().all(|b| b.is_ascii_hexdigit()));
        match named {
            Some(revision) => self.edit_and_relock(declaration, revision, commit),
            None => Some((self.update)(input)),
        }
    }

    /// The edit of each of `declaration`'s claims' lines from `from` to
    /// `to`, then the profile's lock of its input; none where it has no
    /// claim.
    fn edit_and_relock(&self, declaration: &Declaration, from: &str, to: &str) -> Option<String> {
        let file = self.claims;
        let pattern = escape(from);
        let edits: Vec<String> = declaration
            .claims
            .iter()
            .filter_map(|claim| claim.strip_prefix(&format!("{file}:")))
            .map(|line| format!("-e '{line}s#([/=]){pattern}([^A-Za-z0-9._@+-]|$)#\\1{to}\\2#'"))
            .collect();
        if edits.is_empty() {
            return None;
        }
        let input = declaration.label.as_deref()?;
        Some(format!(
            "sed -i.orig -E {} {file} && rm {file}.orig && {}",
            edits.join(" "),
            (self.relock)(input)
        ))
    }

    /// The lines of the claims file that give the input's URL: each a place
    /// a move of the input changes, the declaration's claims.
    fn claims(&self, claims: Option<&str>, owner: &str, repo: &str) -> Vec<String> {
        let Some(claims) = claims else {
            return vec![];
        };
        let needle = format!("github:{owner}/{repo}").to_ascii_lowercase();
        claims
            .lines()
            .enumerate()
            .filter(|(_, line)| {
                let line = line.to_ascii_lowercase();
                line.match_indices(&needle).any(|(at, _)| {
                    // The repository's name ends there: `/`, a quote, a
                    // query, a space, or the line's end.
                    matches!(
                        line[at + needle.len()..].chars().next(),
                        None | Some('/' | '"' | '\'' | '?' | ' ' | '\t')
                    )
                })
            })
            .map(|(n, _)| format!("{}:{}", self.claims, n + 1))
            .collect()
    }
}

fn text<'a>(value: &'a Value, field: &str) -> Option<&'a str> {
    value.get(field).and_then(Value::as_str)
}

/// The input of a lock's node: the type its original records, the
/// original as a flake reference, and the locked reference where it is
/// another; none where it records no original, or the original gives no
/// reference.
fn input_of(node: &Value) -> Option<Input> {
    let original = node.get("original")?;
    let address = reference(original)?;
    let locked = node
        .get("locked")
        .and_then(reference)
        .filter(|locked| *locked != address);
    Some(Input {
        kind: text(original, "type")?.to_string(),
        address,
        locked,
    })
}

/// A reference of a lock's node as a flake reference: `<type>:<owner>/
/// <repo>[/<ref>]` on GitHub, GitLab and SourceHut, `flake:<id>[/<ref>]`
/// for an indirect one, `path:<path>` for a path, and its URL for any
/// other; none where it lacks what its type needs.
fn reference(node: &Value) -> Option<String> {
    let kind = text(node, "type")?;
    let at = |base: String| match text(node, "ref").or_else(|| text(node, "rev")) {
        Some(at) => format!("{base}/{at}"),
        None => base,
    };
    match kind {
        "github" | "gitlab" | "sourcehut" => {
            let (owner, repo) = (text(node, "owner")?, text(node, "repo")?);
            Some(at(format!("{kind}:{owner}/{repo}")))
        }
        "indirect" => {
            let id = text(node, "id")?;
            Some(match text(node, "ref") {
                Some(reference) => format!("flake:{id}/{reference}"),
                None => format!("flake:{id}"),
            })
        }
        "path" => text(node, "path").map(|path| format!("path:{path}")),
        _ => text(node, "url").map(str::to_string),
    }
}

/// The tag of the release at `version` that the input moves to: the one
/// `scheme` spells, where a lookup attests it, and otherwise the first
/// attested tag that spells a version as a pin's ref does, since a lookup
/// may read a tag without the scheme's `v`.
fn tag(scheme: &TagScheme, version: &str, tags: &[String]) -> Option<String> {
    let spelled = scheme.tag_of(version);
    if tags.contains(&spelled) {
        return Some(spelled);
    }
    tags.iter()
        .find(|tag| TagScheme::of_ref(tag).is_some())
        .cloned()
}

/// The ref as an extended regular expression that matches it alone: a
/// ref's `.` and `+` escaped, its other characters none that the
/// expression reads.
fn escape(reference: &str) -> String {
    let mut escaped = String::with_capacity(reference.len());
    for c in reference.chars() {
        if matches!(c, '.' | '+') {
            escaped.push('\\');
        }
        escaped.push(c);
    }
    escaped
}

#[cfg(test)]
mod tests {
    use super::*;

    const LOCK: &str = FLAKE.lock;
    const NIX: &str = FLAKE.claims;

    const LOCK_TEXT: &str = r#"{
      "nodes": {
        "sluice": {"locked": {"type": "github", "owner": "boomdrivedev", "repo": "sluice", "rev": "f16039c"},
                   "original": {"type": "github", "owner": "boomdrivedev", "repo": "sluice", "ref": "v0.97.2"}},
        "nixpkgs": {"original": {"type": "github", "owner": "NixOS", "repo": "nixpkgs", "ref": "nixos-unstable"}},
        "pinned": {"original": {"type": "github", "owner": "plannotator", "repo": "herdr-annotate", "rev": "a9973b4"}},
        "rex": {"original": {"type": "tarball", "url": "https://example.invalid/rex.tar.gz"}},
        "nixpkgs_2": {"original": {"type": "github", "owner": "NixOS", "repo": "nixpkgs"}},
        "root": {"inputs": {"sluice": "sluice", "nixpkgs": "nixpkgs", "pinned": "pinned", "rex": "rex",
                            "followed": ["sluice", "nixpkgs"]}}
      },
      "root": "root",
      "version": 7
    }"#;

    const NIX_TEXT: &str = "{\n  inputs = {\n    sluice.url = \"github:boomdrivedev/sluice/v0.97.2\";\n    sluice-extra.url = \"github:boomdrivedev/sluice-extra\";\n  };\n}\n";

    fn read_fixture() -> Deps {
        read(&Files::inline([(LOCK, LOCK_TEXT), (NIX, NIX_TEXT)])).unwrap()
    }

    /// The declaration of the input `name`, which the lock records at
    /// `reference` on `boomdrivedev/<name>`, where `flake.nix` gives its URL
    /// on each of `lines` and holds blank lines between.
    fn input(name: &str, reference: &str, lines: &[usize]) -> Declaration {
        let last = lines.iter().copied().max().unwrap_or(0);
        let nix: String = (1..=last)
            .map(|n| {
                if lines.contains(&n) {
                    format!("    {name}.url = \"github:boomdrivedev/{name}/{reference}\";\n")
                } else {
                    "\n".to_string()
                }
            })
            .collect();
        recorded(name, reference, &nix)
    }

    /// The declaration of the input `name`, which the lock records at
    /// `reference` on `boomdrivedev/<name>`, read beside `nix` as `flake.nix`.
    fn recorded(name: &str, reference: &str, nix: &str) -> Declaration {
        let node = serde_json::json!({"original": {
            "type": "github", "owner": "boomdrivedev", "repo": name, "ref": reference
        }});
        let location = format!("{LOCK}#/nodes/{name}");
        FLAKE
            .declaration(name, &node, &location, Some(nix))
            .unwrap()
            .1
    }

    fn tags(tags: &[&str]) -> Vec<String> {
        tags.iter().map(|t| (*t).to_string()).collect()
    }

    #[test]
    fn sixty_six_a_flake_input_moves_a_tag_ref_on_one_line() {
        let sluice = input("sluice", "v0.97.2", &[3]);
        assert_eq!(
            describe_move(&sluice, "0.97.5", &tags(&["v0.97.5"])).as_deref(),
            Some(
                r"sed -i.orig -E -e '3s#([/=])v0\.97\.2([^A-Za-z0-9._@+-]|$)#\1v0.97.5\2#' flake.nix && rm flake.nix.orig && nix flake lock"
            )
        );
    }

    #[test]
    fn sixty_six_a_flake_input_moves_a_prefixed_tag_on_two_lines() {
        let cli = input("cli", "cli-v1.2.3", &[4, 9]);
        assert_eq!(
            describe_move(&cli, "1.3.0", &tags(&["cli-v1.3.0"])).as_deref(),
            Some(
                r"sed -i.orig -E -e '4s#([/=])cli-v1\.2\.3([^A-Za-z0-9._@+-]|$)#\1cli-v1.3.0\2#' -e '9s#([/=])cli-v1\.2\.3([^A-Za-z0-9._@+-]|$)#\1cli-v1.3.0\2#' flake.nix && rm flake.nix.orig && nix flake lock"
            )
        );
    }

    #[test]
    fn sixty_six_a_flake_input_moves_a_ref_with_build_metadata() {
        let tool = input("tool", "v2.0.0+nix.1", &[7]);
        assert_eq!(
            describe_move(&tool, "2.1.0", &tags(&["v2.1.0"])).as_deref(),
            Some(
                r"sed -i.orig -E -e '7s#([/=])v2\.0\.0\+nix\.1([^A-Za-z0-9._@+-]|$)#\1v2.1.0\2#' flake.nix && rm flake.nix.orig && nix flake lock"
            )
        );
    }

    #[test]
    fn sixty_six_a_flake_input_moves_to_a_tag_of_another_spelling() {
        let sluice = input("sluice", "v0.97.2", &[3]);
        assert_eq!(
            describe_move(&sluice, "0.98.0", &tags(&["0.98.0"])).as_deref(),
            Some(
                r"sed -i.orig -E -e '3s#([/=])v0\.97\.2([^A-Za-z0-9._@+-]|$)#\10.98.0\2#' flake.nix && rm flake.nix.orig && nix flake lock"
            )
        );
    }

    #[test]
    fn sixty_six_a_flake_input_moves_to_the_schemes_tag_among_others() {
        let sluice = input("sluice", "v0.97.2", &[3]);
        let spelled = describe_move(&sluice, "0.97.5", &tags(&["0.97.5", "v0.97.5"])).unwrap();
        assert!(spelled.contains(r"#\1v0.97.5\2#"), "{spelled}");
    }

    #[test]
    fn sixty_six_a_flake_input_has_no_move_at_a_branch() {
        let nixpkgs = input("nixpkgs", "nixos-unstable", &[2]);
        assert_eq!(describe_move(&nixpkgs, "1.0.0", &tags(&["v1.0.0"])), None);
    }

    #[test]
    fn sixty_six_a_flake_input_has_no_move_named_on_no_line() {
        let nix = "{\n  inputs.sluice = {\n    type = \"github\";\n    owner = \"boomdrivedev\";\n    repo = \"sluice\";\n    ref = \"v0.97.2\";\n  };\n}\n";
        let sluice = recorded("sluice", "v0.97.2", nix);
        assert!(sluice.claims.is_empty());
        assert_eq!(describe_move(&sluice, "0.97.5", &tags(&["v0.97.5"])), None);
    }

    #[test]
    fn sixty_six_a_flake_input_has_no_move_with_no_tag_attested() {
        let sluice = input("sluice", "v0.97.2", &[3]);
        assert_eq!(describe_move(&sluice, "0.97.5", &[]), None);
    }

    #[test]
    fn sixty_six_a_flake_input_has_no_move_to_a_tag_a_ref_cannot_spell() {
        let cli = input("cli", "cli-v1.2.3", &[4]);
        assert_eq!(describe_move(&cli, "1.3.0", &tags(&["cli/v1.3.0"])), None);
    }

    const AT: &str = "3713d3138a934704e357f70c646e2c693f96c8ba";
    const HEAD: &str = "1a77e0c4d2b3f6a7e8c9d0b1a2f3e4d5c6b7a8f9";

    /// The declaration of the input `name` on `boomdrivedev/<name>`, whose
    /// original names `at` as its `ref` or `rev` by `field`, locked at
    /// `AT`, read beside `nix` as `flake.nix`.
    fn on_branch(name: &str, field: &str, at: &str, nix: &str) -> Declaration {
        let node = serde_json::json!({
            "locked": {"type": "github", "owner": "boomdrivedev", "repo": name, "rev": AT},
            "original": {"type": "github", "owner": "boomdrivedev", "repo": name, field: at}
        });
        let location = format!("{LOCK}#/nodes/{name}");
        FLAKE
            .declaration(name, &node, &location, Some(nix))
            .unwrap()
            .1
    }

    /// `flake.nix` naming `url` on line 12.
    fn nix_at_line_12(url: &str) -> String {
        format!("{{\n{}    schemas.url = \"{url}\";\n}}\n", "\n".repeat(10))
    }

    #[test]
    fn branch_pin_move_a_flake_revision_moves_by_its_claims() {
        let nix = nix_at_line_12(&format!("github:boomdrivedev/schemas/{AT}"));
        let schemas = on_branch("schemas", "rev", AT, &nix);
        assert_eq!(schemas.claims, ["flake.nix:12"]);
        assert_eq!(
            describe_move(&schemas, HEAD, &[]).as_deref(),
            Some(
                r"sed -i.orig -E -e '12s#([/=])3713d3138a934704e357f70c646e2c693f96c8ba([^A-Za-z0-9._@+-]|$)#\11a77e0c4d2b3f6a7e8c9d0b1a2f3e4d5c6b7a8f9\2#' flake.nix && rm flake.nix.orig && nix flake lock"
            )
        );
    }

    #[test]
    fn branch_pin_move_a_flake_branch_moves_by_nix_flake_update() {
        let nix = nix_at_line_12("github:boomdrivedev/schemas/stable");
        let schemas = on_branch("schemas", "ref", "stable", &nix);
        assert_eq!(
            describe_move(&schemas, HEAD, &[]).as_deref(),
            Some("nix flake update schemas")
        );
    }

    #[test]
    fn branch_pin_move_a_flake_branch_moved_to_a_version_spells_none() {
        let nixpkgs = on_branch(
            "nixpkgs",
            "ref",
            "nixos-unstable",
            "    nixpkgs.url = \"github:boomdrivedev/nixpkgs/nixos-unstable\";\n",
        );
        assert_eq!(describe_move(&nixpkgs, "25.05", &tags(&["25.05"])), None);
        // A lock that records no revision spells no move to a commit.
        let unlocked = input("nixpkgs", "nixos-unstable", &[2]);
        assert_eq!(describe_move(&unlocked, HEAD, &[]), None);
    }

    #[test]
    fn branch_pin_move_a_flake_revision_on_no_line_spells_none() {
        let nix = format!("{{\n  inputs.schemas = {{\n    type = \"github\";\n    owner = \"boomdrivedev\";\n    repo = \"schemas\";\n    rev = \"{AT}\";\n  }};\n}}\n");
        let schemas = on_branch("schemas", "rev", AT, &nix);
        assert!(schemas.claims.is_empty());
        assert_eq!(describe_move(&schemas, HEAD, &[]), None);
    }

    #[test]
    fn c2_a_tag_ref_is_the_pin_and_its_prefix_the_scheme() {
        let deps = read_fixture();
        let sluice = deps
            .dependencies
            .iter()
            .find(|d| d.identity.to_string() == "pkg:github/boomdrivedev/sluice")
            .unwrap();
        let declaration = &sluice.declarations[0];
        assert_eq!(declaration.pin, Pin::Known("0.97.2".into()));
        assert_eq!(declaration.label.as_deref(), Some("sluice"));
        assert_eq!(declaration.tag_scheme.as_ref().unwrap().prefix, "v");
        assert_eq!(declaration.claims, vec!["flake.nix:3".to_string()]);
        assert_eq!(declaration.location, "flake.lock#/nodes/sluice");
    }

    /// The declaration of the input `name` on `boomdrivedev/<name>`, which
    /// the lock records at the ref `reference` and the locked `rev`.
    fn locked(name: &str, reference: &str, rev: &str) -> Declaration {
        let node = serde_json::json!({
            "locked": {"type": "github", "owner": "boomdrivedev", "repo": name, "rev": rev},
            "original": {"type": "github", "owner": "boomdrivedev", "repo": name, "ref": reference}
        });
        let location = format!("{LOCK}#/nodes/{name}");
        FLAKE.declaration(name, &node, &location, None).unwrap().1
    }

    #[test]
    fn dependency_channel_an_input_on_a_branch_carries_its_locked_revision() {
        let schemas = locked(
            "schemas",
            "stable",
            "1a77e0c4d2b3f6a7e8c9d0b1a2f3e4d5c6b7a8f9",
        );
        assert!(matches!(&schemas.pin, Pin::Unknown(why) if why.contains("stable")));
        assert_eq!(
            schemas.revision.as_deref(),
            Some("1a77e0c4d2b3f6a7e8c9d0b1a2f3e4d5c6b7a8f9")
        );
    }

    #[test]
    fn dependency_channel_an_input_at_a_tag_carries_its_locked_revision() {
        let sluice = locked(
            "sluice",
            "v0.97.2",
            "5b1f0a2e3c4d5e6f7a8b9c0d1e2f3a4b5c6d7e8f",
        );
        assert_eq!(sluice.pin, Pin::Known("0.97.2".into()));
        assert_eq!(
            sluice.revision.as_deref(),
            Some("5b1f0a2e3c4d5e6f7a8b9c0d1e2f3a4b5c6d7e8f")
        );
        // A node the lock records no locked `rev` of carries none.
        assert_eq!(input("sluice", "v0.97.2", &[3]).revision, None);
    }

    #[test]
    fn three_a_branch_or_a_revision_is_an_unknown_pin() {
        let deps = read_fixture();
        let pins: Vec<(String, Pin)> = deps
            .dependencies
            .iter()
            .map(|d| (d.identity.to_string(), d.pin()))
            .collect();
        assert!(pins.iter().any(|(id, pin)| id == "pkg:github/nixos/nixpkgs"
            && matches!(pin, Pin::Unknown(w) if w.contains("nixos-unstable"))));
        assert!(pins
            .iter()
            .any(|(id, pin)| id == "pkg:github/plannotator/herdr-annotate"
                && matches!(pin, Pin::Unknown(w) if w.contains("revision"))));
    }

    #[test]
    fn one_another_type_is_unread_naming_its_type_and_a_follow_is_none() {
        let deps = read_fixture();
        assert_eq!(deps.dependencies.len(), 3);
        assert_eq!(deps.unread.len(), 1);
        assert!(deps.unread[0].reason.contains("type tarball"));
    }

    #[test]
    fn one_a_lock_that_does_not_parse_is_unread() {
        let deps = read(&Files::inline([(LOCK, "{ not json")])).unwrap();
        assert!(deps.dependencies.is_empty());
        assert_eq!(deps.unread[0].location, "flake.lock");
        assert!(read(&Files::inline([(NIX, NIX_TEXT)])).is_none());
        assert_eq!(deps.unread[0].input, None);
    }

    /// The unread declarations of a lock whose root holds the input `name`
    /// at `node` alone.
    fn unread_alone(name: &str, node: serde_json::Value) -> Vec<Unread> {
        let lock = serde_json::json!({
            "nodes": {name: node, "root": {"inputs": {name: name}}},
            "root": "root", "version": 7
        });
        read(&Files::inline([(LOCK, lock.to_string().as_str())]))
            .unwrap()
            .unread
    }

    #[test]
    fn repository_scope_a_tarball_input_gives_its_type_and_address() {
        let url = "https://pkgs.superlogical.com/rex/nix/preview/0.1.0-preview.14.tar.gz";
        let unread = unread_alone(
            "rex",
            serde_json::json!({
                "flake": false,
                "locked": {"type": "tarball", "url": url, "narHash": "sha256-x"},
                "original": {"type": "tarball", "url": url}
            }),
        );
        assert_eq!(unread.len(), 1);
        assert_eq!(unread[0].location, "flake.lock#/nodes/rex");
        assert!(unread[0].reason.contains("type tarball"));
        assert_eq!(unread[0].input, Some(Input::new("tarball", url)));
    }

    #[test]
    fn repository_scope_an_indirect_input_gives_its_locked_address() {
        let unread = unread_alone(
            "nixpkgs",
            serde_json::json!({
                "locked": {"type": "github", "owner": "NixOS", "repo": "nixpkgs", "rev": "0a1b2c3d"},
                "original": {"type": "indirect", "id": "nixpkgs"}
            }),
        );
        assert_eq!(
            unread[0].input,
            Some(Input {
                kind: "indirect".into(),
                address: "flake:nixpkgs".into(),
                locked: Some("github:NixOS/nixpkgs/0a1b2c3d".into()),
            })
        );
    }

    #[test]
    fn repository_scope_an_input_with_no_reference_gives_no_input() {
        let unread = unread_alone("odd", serde_json::json!({"original": {"type": "tarball"}}));
        assert_eq!(unread[0].input, None);
        let unread = unread_alone("odd", serde_json::json!({"locked": {"type": "tarball"}}));
        assert!(unread[0].reason.contains("records no original"));
        assert_eq!(unread[0].input, None);
    }
}
