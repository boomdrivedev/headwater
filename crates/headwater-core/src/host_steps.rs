//! The steps that a host takes by hand to move to a release, as the
//! release's notes name them. The family writes each such step as one
//! list item under a heading `Moving a host`, so an update lands with no
//! agent only where no release since the pin names one
//! (`an-update-lands-with-no-agent-only-where-no-release-asks-a-step-by-hand`).
//! headwater reads the items as upstream wrote them and rewords none.

use serde::Serialize;
use serde_json::{json, Value};

/// Each step that `notes` name: each list item with no indent, opened by
/// `- `, `* ` or `+ `, under a heading `Moving a host` of any level and
/// ASCII case, up to the next heading. A step is the rest of its line,
/// with its carriage return and trailing whitespace dropped; an item of no
/// words names none. Every such section of the notes is read, and any
/// other line, prose or an indented line, names no step.
pub fn steps_named(notes: &str) -> Vec<String> {
    items(notes)
        .filter(|item| item.under("Moving a host"))
        .map(|item| item.text.to_string())
        .collect()
}

/// One list item of a release's notes: its text, and the text of the
/// heading that it stands under, none before the first.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct Item<'a> {
    pub heading: Option<&'a str>,
    pub text: &'a str,
}

impl Item<'_> {
    /// Whether it stands under a heading `title`, of any ASCII case.
    pub fn under(&self, title: &str) -> bool {
        self.heading
            .is_some_and(|heading| heading.trim().eq_ignore_ascii_case(title))
    }
}

/// Each list item of `notes` with no indent, opened by `- `, `* ` or `+ `,
/// under the last heading of any level before it. Its text is the rest of
/// its line, with its carriage return and trailing whitespace dropped; an
/// item of no words is none.
pub(crate) fn items(notes: &str) -> impl Iterator<Item = Item<'_>> {
    let mut under = None;
    notes.split('\n').filter_map(move |line| {
        let line = line.strip_suffix('\r').unwrap_or(line);
        if let Some(text) = heading(line) {
            under = Some(text);
            return None;
        }
        let text = ["- ", "* ", "+ "]
            .iter()
            .find_map(|marker| line.strip_prefix(marker))?
            .trim_end();
        (!text.is_empty()).then_some(Item {
            heading: under,
            text,
        })
    })
}

/// A heading's text, where `line` is one to six `#` and a space.
fn heading(line: &str) -> Option<&str> {
    let hashes = line.len() - line.trim_start_matches('#').len();
    if !(1..=6).contains(&hashes) {
        return None;
    }
    line[hashes..].strip_prefix(' ')
}

/// The steps that a host takes by hand to move from a pin to one release:
/// those that the notes of each release from the pin up to it name, and
/// each release in that span whose notes could not be read, so unread
/// notes never read as no step.
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct HostSteps {
    /// The version of each release in the span, oldest first.
    pub releases: Vec<String>,
    /// Each step, oldest release first, then in its notes' order.
    pub named: Vec<NamedStep>,
    /// Each release in the span whose notes a lookup could not read.
    pub unread: Vec<UnreadNotes>,
}

impl HostSteps {
    /// The fact `host-steps`, for a program to match: `unread` where the
    /// notes of any release in the span could not be read, since a list
    /// would then read as every step; else each step once, in its order;
    /// else `none`, never a list of no values, which weir refuses.
    pub fn fact(&self) -> Value {
        if !self.unread.is_empty() {
            return json!("unread");
        }
        let mut steps: Vec<&str> = Vec::new();
        for named in &self.named {
            if !steps.contains(&named.step.as_str()) {
                steps.push(&named.step);
            }
        }
        if steps.is_empty() {
            json!("none")
        } else {
            json!(steps)
        }
    }
}

/// One step, with the release whose notes name it and the notes lookup
/// that gave them.
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct NamedStep {
    pub version: String,
    pub lookup: String,
    pub step: String,
}

/// One release's notes that a notes lookup could not read, and why.
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct UnreadNotes {
    pub version: String,
    pub lookup: String,
    pub reason: String,
}
