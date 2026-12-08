//! The steps that a host takes by hand to move to a release, as the
//! release's notes name them. The family writes each such step as one
//! list item under a heading `Moving a host`, so an update lands with no
//! agent only where no release since the pin names one
//! (`an-update-lands-with-no-agent-only-where-no-release-asks-a-step-by-hand`).
//! headwater reads the items as upstream wrote them and rewords none.

/// Each step that `notes` name: each list item with no indent, opened by
/// `- `, `* ` or `+ `, under a heading `Moving a host` of any level and
/// ASCII case, up to the next heading. A step is the rest of its line,
/// with its carriage return and trailing whitespace dropped; an item of no
/// words names none. Every such section of the notes is read, and any
/// other line, prose or an indented line, names no step.
pub fn steps_named(notes: &str) -> Vec<String> {
    let mut steps = Vec::new();
    let mut in_section = false;
    for line in notes.split('\n') {
        let line = line.strip_suffix('\r').unwrap_or(line);
        if let Some(text) = heading(line) {
            in_section = text.trim().eq_ignore_ascii_case("Moving a host");
            continue;
        }
        if !in_section {
            continue;
        }
        let item = ["- ", "* ", "+ "]
            .iter()
            .find_map(|marker| line.strip_prefix(marker));
        if let Some(step) = item.map(str::trim_end).filter(|s| !s.is_empty()) {
            steps.push(step.to_string());
        }
    }
    steps
}

/// A heading's text, where `line` is one to six `#` and a space.
fn heading(line: &str) -> Option<&str> {
    let hashes = line.len() - line.trim_start_matches('#').len();
    if !(1..=6).contains(&hashes) {
        return None;
    }
    line[hashes..].strip_prefix(' ')
}
