//! The breaking changes between a pin and a release, as the publisher says
//! which version holds one
//! (a-version-that-timber-calls-breaking-is-offered-as-a-major-one). A
//! version that is said to hold one, after the pin and up to the release,
//! makes the release a major one, whatever number changed; a version of
//! which nothing is said is judged by its number. The notes give the words
//! of a breaking change that the publisher said, and never the change
//! itself.

use crate::host_steps::items;

/// git-cliff's mark of a breaking change, which its default template
/// writes into the item.
const MARK: &str = "[**breaking**]";

/// Each line of `notes` that says what broke, once: each list item under a
/// heading `Breaking changes`, of any level and ASCII case, and each other
/// that holds [`MARK`].
pub fn lines_named(notes: &str) -> Vec<String> {
    let mut lines: Vec<String> = Vec::new();
    for item in items(notes) {
        let named = item.under("Breaking changes") || item.text.contains(MARK);
        if named && !lines.iter().any(|line| line == item.text) {
            lines.push(item.text.to_string());
        }
    }
    lines
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn breaking_lines_of_the_section() {
        let notes = "- An item under no heading\n### BREAKING changes\r\n\n\
            - **queue**: Rename queue.toml to sluice.toml\r\n\
            - **queue**: Rename queue.toml to sluice.toml\n  - an indented line\nprose\n\
            * Drop the v1 call\n### Features\n- **queue**: Add a pool\n";
        assert_eq!(
            lines_named(notes),
            [
                "**queue**: Rename queue.toml to sluice.toml",
                "Drop the v1 call"
            ]
        );
    }

    #[test]
    fn breaking_lines_of_git_cliffs_mark() {
        let notes = "### Features\n\n- *(api)* [**breaking**] Drop the v1 call\n- Add a v3 call\n";
        assert_eq!(
            lines_named(notes),
            ["*(api)* [**breaking**] Drop the v1 call"]
        );
    }

    #[test]
    fn breaking_lines_none_in_other_notes() {
        for notes in [
            "",
            "### Fixes\n- BREAKING is a word\n",
            "Breaking changes\n- none\n",
        ] {
            assert_eq!(lines_named(notes), Vec::<String>::new(), "{notes}");
        }
    }
}
