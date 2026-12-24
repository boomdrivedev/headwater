//! The words of a release held back, which a person reads in place of the
//! release's notes: why it is held back, since when, and two ways out, each
//! with a command to paste. Text that a lookup or a file gave stands in a
//! command only as one quoted word, or where a shell reads it as it is.

use headwater_core::breaking_changes::{by_reason, listed, that_hold};
use headwater_core::drive::{HeldBackRelease, Use};
use headwater_core::Declaration;

use crate::move_of;

/// The words of `held`, a release that `label` names to a person.
pub(crate) fn words(label: &str, held: &HeldBackRelease<'_>) -> String {
    let (release, lookup) = (&held.release, held.lookup);
    let version = release.version;
    let mut text = format!(
        "{label} {version} is out, and headwater holds it back: since {} {lookup} could not say \
         whether {} a breaking change. No bump starts for it until {lookup} can.\n\n",
        held.first_unread_at,
        that_hold(&held.unread),
    );
    match by_reason(&held.unread).as_slice() {
        [(_, why)] => text.push_str(&format!("Why: {why}.\n")),
        several => {
            text.push_str("Why:\n\n");
            for (versions, why) in several {
                text.push_str(&format!("- {}: {why}.\n", listed(versions)));
            }
        }
    }
    text.push_str("\nThere are two ways out.\n\n");
    let (owner, name) = release.identity.github_repository().unwrap_or_default();
    text.push_str(&format!(
        "1. Let {lookup} read the version. On the computer where headwater runs, make a checkout \
         of {owner}/{name} and keep it. In one that is there already, run the last command \
         alone.\n\n{}\n   The next run then offers {version} as what its versions say.\n\n",
        block(&clone_and_name(owner, name)),
    ));
    text.push_str(&format!(
        "2. Read what changed, and move the pin by hand: {}\n",
        release.stated.release.link
    ));
    for used in release.stated_uses() {
        text.push_str(&by_hand(used));
    }
    text
}

/// The move of one repository's pin: each command that an ecosystem spells,
/// and where one spells none, the command that finds the pin.
fn by_hand(used: &Use<'_>) -> String {
    let (dependency, release) = (used.dependency, used.release);
    let (mut moves, mut finds): (Vec<String>, Vec<String>) = (vec![], vec![]);
    for declaration in &dependency.declarations {
        let spelled = move_of(dependency, declaration, release)
            .filter(|_| spliced(used, declaration).all(is_plain));
        let (commands, command) = match (spelled, declaration.pin.version()) {
            (Some(spelled), _) => (&mut moves, spelled),
            (None, Some(pin)) => (
                &mut finds,
                find_pin(&written(declaration, pin), &files(declaration)),
            ),
            (None, None) => continue,
        };
        if !commands.contains(&command) {
            commands.push(command);
        }
    }
    let pin = dependency.pin.version.as_deref().unwrap_or_default();
    let mut text = format!("\n   In {}, which pins {pin}:\n", used.repository);
    for command in &moves {
        text.push_str(&format!("\n{}", block(command)));
    }
    if !finds.is_empty() {
        text.push_str(&format!(
            "\n   No command moves the pin at each place that this finds, so write {} in place \
             of the pin there:\n",
            release.version
        ));
    }
    for command in &finds {
        text.push_str(&format!("\n{}", block(command)));
    }
    text
}

/// `command` as a block of a list's item.
fn block(command: &str) -> String {
    format!("   ```sh\n   {command}\n   ```\n")
}

/// The texts that a move of `declaration` can hold as they are, unquoted.
fn spliced<'a>(used: &'a Use<'_>, declaration: &'a Declaration) -> impl Iterator<Item = &'a str> {
    let identity = &used.dependency.identity;
    let tags = used.release.attested.iter().map(|a| a.tag.as_str());
    [used.release.version.as_str(), identity.name()]
        .into_iter()
        .chain(identity.namespace())
        .chain(declaration.label.as_deref())
        .chain(declaration.tool.as_deref())
        .chain(declaration.pin.version())
        .chain(declaration.tag_scheme.as_ref().map(|s| s.prefix.as_str()))
        .chain(declaration.claims.iter().map(String::as_str))
        .chain(tags)
}

/// Whether a shell reads `text` as it is, as one word or a part of one.
fn is_plain(text: &str) -> bool {
    text.chars()
        .all(|c| c.is_ascii_alphanumeric() || "-._/:@+".contains(c))
}

/// The pin as `declaration` writes it: its tag, where it says one.
fn written(declaration: &Declaration, pin: &str) -> String {
    declaration
        .tag_scheme
        .as_ref()
        .map(|scheme| scheme.tag_of(pin))
        .filter(|tag| declaration.says.contains(tag.as_str()))
        .unwrap_or_else(|| pin.to_string())
}

/// The files of `declaration`'s places, each once: a place is a path, then
/// `#` and a pointer into the file, or `:` and a line.
fn files(declaration: &Declaration) -> Vec<&str> {
    let mut files: Vec<&str> = Vec::new();
    for place in std::iter::once(&declaration.location).chain(&declaration.claims) {
        let file = match (place.split_once("#/"), place.rsplit_once(':')) {
            (Some((file, _)), _) => file,
            (None, Some((file, line))) if line.bytes().all(|b| b.is_ascii_digit()) => file,
            _ => place,
        };
        if !files.contains(&file) {
            files.push(file);
        }
    }
    files
}

/// The command that finds `pin` in `files`.
pub(crate) fn find_pin(pin: &str, files: &[&str]) -> String {
    let files: Vec<String> = files.iter().map(|file| quoted(file)).collect();
    format!("git grep -n -F -e {} -- {}", quoted(pin), files.join(" "))
}

/// The command that makes a checkout of a GitHub repository, and names it
/// to timber's serving process, as `timber status` alone does not.
pub(crate) fn clone_and_name(owner: &str, name: &str) -> String {
    let word = |text: String| match is_plain(&text) && !text.is_empty() {
        true => text,
        false => quoted(&text),
    };
    format!(
        "git clone {} && cd {} && timber status --page",
        word(format!("https://github.com/{owner}/{name}")),
        word(name.to_string())
    )
}

/// `text` as one word of a shell's command, whatever it holds.
pub(crate) fn quoted(text: &str) -> String {
    format!("'{}'", text.replace('\'', r"'\''"))
}
