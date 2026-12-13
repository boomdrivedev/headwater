//! **describe-move**: the move to a version as the ecosystem of the
//! declaration's description spells it, or none. A move is text for a
//! person or a fixer to run; headwater runs none, since it never changes a
//! repository.

use crate::declaration::Declaration;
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

#[cfg(test)]
mod tests {
    use super::*;
    use crate::declaration::Pin;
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
}
