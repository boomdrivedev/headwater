//! **describe-move**: the move to a version as the ecosystem of the
//! declaration's description spells it, or none. A move is text for a
//! person or a fixer to run; headwater runs none, since it never changes a
//! repository.

use crate::declaration::Declaration;
use crate::identity::Identity;
use crate::{actions, cargo, container, flake, golang, mise, npm, python, watch};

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
        flake::PROFILE | actions::PROFILE | container::PROFILE | watch::PROFILE => {
            let _ = tags;
            None
        }
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::declaration::Pin;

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
        }
    }

    #[test]
    fn sixty_six_a_flake_input_has_no_move() {
        let sluice = declared(flake::PROFILE, "sluice");
        let identity = Identity::github("boomdrivedev", "sluice");
        assert_eq!(describe_move(&identity, &sluice, "0.97.5", &[], None), None);
    }
}
