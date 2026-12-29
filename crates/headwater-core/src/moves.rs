//! **describe-move**: the move to a version as the ecosystem of the
//! declaration's description spells it, or none. A move is text for a
//! person or a fixer to run; headwater runs none, since it never changes a
//! repository. The moves of a whole dependency are those of its
//! declarations, where the inputs of a flake that are pinned at a tag have
//! one move together.

use crate::declaration::{Declaration, Pin};
use crate::identity::Identity;
use crate::{actions, cargo, container, devenv, flake, golang, mise, npm, python, watch};

/// The move of `declaration`'s dependency, of `identity`, to `version`,
/// keyed by the description that read it; `tags` are the tags the
/// release's lookups attest, in the report's order, and `inside` says
/// whether the version is inside the declaration's range, where it gives
/// one. None where the ecosystem spells no move: a fixer moves the
/// declaration's own lines then.
pub fn describe_move(
    identity: &Identity,
    declaration: &Declaration,
    version: &str,
    tags: &[String],
    inside: Option<bool>,
) -> Option<String> {
    match declaration.description.as_str() {
        npm::PROFILE => npm::describe_move(declaration, version, inside),
        python::PROFILE => python::describe_move(declaration),
        cargo::PROFILE => cargo::describe_move(identity, declaration),
        golang::PROFILE => golang::describe_move(identity, version),
        mise::PROFILE => mise::describe_move(declaration, version),
        flake::PROFILE => flake::describe_move(declaration, version, tags),
        devenv::PROFILE => devenv::describe_move(declaration, version, tags),
        actions::PROFILE | container::PROFILE | watch::PROFILE => None,
        _ => None,
    }
}

/// The moves of one dependency to a release.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Moves {
    /// Each move, once, in the order of the declarations that spell them.
    pub spelled: Vec<String>,
    /// The location of the first declaration that spells none.
    pub unspelled: Option<String>,
}

/// The moves of the dependency of `identity` with `declarations` to
/// `version`, each as [`describe_move`] spells it, `inside` saying of a
/// declaration what it takes. A flake's inputs pinned at a tag have one
/// move together, one `sed` of all their edits and one lock, at the place
/// of the first; where one of them spells none, the dependency has no move
/// at all, since its files would stand at two versions.
pub fn describe_moves(
    identity: &Identity,
    declarations: &[Declaration],
    version: &str,
    tags: &[String],
    inside: impl Fn(&Declaration) -> Option<bool>,
) -> Moves {
    let joined =
        |d: &Declaration| d.description == flake::PROFILE && matches!(d.pin, Pin::Known(_));
    let at_a_tag: Vec<&Declaration> = declarations.iter().filter(|d| joined(d)).collect();
    let mut together = match flake::FLAKE.describe_tag_moves(&at_a_tag, version, tags) {
        Ok(spelled) => spelled,
        Err(declaration) => {
            return Moves {
                spelled: vec![],
                unspelled: Some(declaration.location.clone()),
            }
        }
    };
    let mut moves = Moves::default();
    for declaration in declarations {
        let spelled = if joined(declaration) {
            match together.take() {
                Some(spelled) => Some(spelled),
                // The first of them gave the move of them all.
                None => continue,
            }
        } else {
            describe_move(identity, declaration, version, tags, inside(declaration))
        };
        match spelled {
            Some(spelled) if !moves.spelled.contains(&spelled) => moves.spelled.push(spelled),
            Some(_) => {}
            None => {
                moves
                    .unspelled
                    .get_or_insert_with(|| declaration.location.clone());
            }
        }
    }
    moves
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::version::TagScheme;

    fn declared(description: &str, label: &str) -> Declaration {
        Declaration {
            description: description.into(),
            location: "here".into(),
            says: String::new(),
            pin: Pin::Known("1.0.0".into()),
            label: Some(label.into()),
            tag_scheme: None,
            range: None,
            claims: vec![],
            upstream: None,
            registry: None,
            tool: None,
            revision: None,
        }
    }

    #[test]
    fn sixty_six_a_flake_input_moves_by_its_claims_and_its_lock() {
        let sluice = Declaration {
            says: "github:boomdrivedev/sluice/v0.97.2".into(),
            pin: Pin::Known("0.97.2".into()),
            tag_scheme: Some(TagScheme::default()),
            claims: vec!["flake.nix:42".into()],
            ..declared(flake::PROFILE, "sluice")
        };
        let identity = Identity::github("boomdrivedev", "sluice");
        assert_eq!(
            describe_move(&identity, &sluice, "0.97.5", &["v0.97.5".into()], None).as_deref(),
            Some(
                r"sed -i.orig -E -e '42s#([/=])v0\.97\.2([^A-Za-z0-9._@+-]|$)#\1v0.97.5\2#' flake.nix && rm flake.nix.orig && nix flake lock"
            )
        );
    }

    /// The input `label` of `description`, a file of cli's release for
    /// `system` at `v1.2.3`, claimed at `claims`.
    fn file(description: &str, system: &str, claims: &[&str]) -> Declaration {
        Declaration {
            says: format!(
                "https://github.com/acme/cli/releases/download/v1.2.3/cli-{system}.tar.gz"
            ),
            pin: Pin::Known("1.2.3".into()),
            tag_scheme: Some(TagScheme::default()),
            claims: claims.iter().map(|c| c.to_string()).collect(),
            location: format!("lock#/nodes/cli-{system}"),
            ..declared(description, &format!("cli-{system}"))
        }
    }

    fn source(claim: &str) -> Declaration {
        Declaration {
            says: "github:acme/cli/v1.2.3".into(),
            label: Some("cli".into()),
            ..file(flake::PROFILE, "source", &[claim])
        }
    }

    fn to_1_3_0(declarations: &[Declaration]) -> Moves {
        let cli = Identity::github("acme", "cli");
        describe_moves(&cli, declarations, "1.3.0", &["v1.3.0".into()], |_| None)
    }

    #[test]
    fn one_lock_for_a_source_and_three_files() {
        let moves = to_1_3_0(&[
            source("flake.nix:4"),
            file(flake::PROFILE, "aarch64-darwin", &["flake.nix:7"]),
            file(flake::PROFILE, "aarch64-linux", &["flake.nix:11"]),
            file(flake::PROFILE, "x86_64-linux", &["flake.nix:15"]),
        ]);
        assert_eq!(moves.unspelled, None);
        assert_eq!(
            moves.spelled,
            [
                r"sed -i.orig -E -e '4s#([/=])v1\.2\.3([^A-Za-z0-9._@+-]|$)#\1v1.3.0\2#' -e '7s#([/=])v1\.2\.3([^A-Za-z0-9._@+-]|$)#\1v1.3.0\2#' -e '11s#([/=])v1\.2\.3([^A-Za-z0-9._@+-]|$)#\1v1.3.0\2#' -e '15s#([/=])v1\.2\.3([^A-Za-z0-9._@+-]|$)#\1v1.3.0\2#' flake.nix && rm flake.nix.orig && nix flake lock"
            ]
        );
    }

    /// The command's `sed`, run alone on a `flake.nix` of the test's own.
    #[test]
    fn one_lock_edits_two_inputs_on_one_line() {
        let (darwin, linux) = (
            file(flake::PROFILE, "aarch64-darwin", &["flake.nix:4"]),
            file(flake::PROFILE, "x86_64-linux", &["flake.nix:4"]),
        );
        let line = format!("  urls = [ \"{}\" \"{}\" ];\n", darwin.says, linux.says);
        let moves = to_1_3_0(&[darwin, linux]);
        assert_eq!(moves.spelled.len(), 1);
        assert_eq!(moves.spelled[0].matches("-e '4s#").count(), 2);
        let sed = moves.spelled[0]
            .strip_suffix(" && nix flake lock")
            .expect("the lock comes last");
        let dir = tempfile::tempdir().unwrap();
        let nix = dir.path().join("flake.nix");
        std::fs::write(&nix, format!("\n\n\n{line}")).unwrap();
        let ran = std::process::Command::new("/bin/sh")
            .args(["-c", sed])
            .current_dir(dir.path())
            .status()
            .unwrap();
        assert!(ran.success());
        assert_eq!(
            std::fs::read_to_string(&nix).unwrap(),
            format!("\n\n\n{}", line.replace("v1.2.3", "v1.3.0"))
        );
    }

    #[test]
    fn one_lock_names_an_input_that_no_line_gives() {
        let moves = to_1_3_0(&[
            source("flake.nix:4"),
            file(flake::PROFILE, "aarch64-darwin", &["flake.nix:7"]),
            file(flake::PROFILE, "x86_64-linux", &[]),
        ]);
        assert_eq!(
            moves,
            Moves {
                spelled: vec![],
                unspelled: Some("lock#/nodes/cli-x86_64-linux".into()),
            }
        );
    }

    #[test]
    fn one_lock_leaves_devenvs_inputs_apart() {
        let moves = to_1_3_0(&[
            file(devenv::PROFILE, "aarch64-darwin", &["devenv.yaml:9"]),
            file(devenv::PROFILE, "x86_64-linux", &["devenv.yaml:12"]),
        ]);
        assert_eq!(moves.unspelled, None);
        assert_eq!(moves.spelled.len(), 2);
        assert!(moves.spelled[0].ends_with("&& devenv update cli-aarch64-darwin"));
        assert!(moves.spelled[1].ends_with("&& devenv update cli-x86_64-linux"));
    }
}
