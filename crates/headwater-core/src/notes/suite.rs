//! The notes seam's suite: one function over any host's notes, which the
//! fake `MemoryNotes` and headwater's notes folder run alike
//! (`a-fake-is-proved-by-its-seams-suite-alone`).

use crate::identity::Identity;
use crate::notes::Notes;
use crate::seams::NotesAnswer;

/// Every case of the seam, each against fresh notes `fresh` makes.
pub fn suite<N: Notes>(fresh: impl Fn() -> N) {
    let sluice = Identity::github("boomdrivedev", "sluice");
    let lodash = Identity::parse("pkg:npm/lodash").expect("a Package URL");

    // None kept reads as none.
    let notes = fresh();
    assert_eq!(notes.read(&sluice, "0.98.0", "github-release"), Ok(None));

    // Notes kept whole read back byte for byte, by identity, release and
    // notes lookup alike, and no other.
    let notes = fresh();
    let text = format!(
        "## 0.98.0\r\n\n- a fix ✓\n{}\n\u{0}trailing\n",
        "x".repeat(40 * 1024)
    );
    let whole = NotesAnswer::Text(text);
    notes
        .keep(&sluice, "0.98.0", "github-release", &whole)
        .unwrap();
    assert_eq!(
        notes.read(&sluice, "0.98.0", "github-release"),
        Ok(Some(whole.clone()))
    );
    assert_eq!(notes.read(&sluice, "0.97.0", "github-release"), Ok(None));
    assert_eq!(notes.read(&sluice, "0.98.0", "timber"), Ok(None));
    assert_eq!(notes.read(&lodash, "0.98.0", "github-release"), Ok(None));

    // Notes kept again replace the first.
    let again = NotesAnswer::Text("## 0.98.0\n".to_string());
    notes
        .keep(&sluice, "0.98.0", "github-release", &again)
        .unwrap();
    assert_eq!(
        notes.read(&sluice, "0.98.0", "github-release"),
        Ok(Some(again))
    );

    // Upstream's nothing reads back as nothing, and empty notes as empty
    // notes.
    notes
        .keep(
            &lodash,
            "4.17.21",
            "github-release",
            &NotesAnswer::WroteNothing,
        )
        .unwrap();
    assert_eq!(
        notes.read(&lodash, "4.17.21", "github-release"),
        Ok(Some(NotesAnswer::WroteNothing))
    );
    let empty = NotesAnswer::Text(String::new());
    notes
        .keep(&lodash, "4.17.22", "github-release", &empty)
        .unwrap();
    assert_eq!(
        notes.read(&lodash, "4.17.22", "github-release"),
        Ok(Some(empty))
    );

    // Notes that could not be read are not kept.
    notes
        .keep(
            &lodash,
            "4.17.23",
            "github-release",
            &NotesAnswer::Unread("HTTP 502".to_string()),
        )
        .unwrap();
    assert_eq!(notes.read(&lodash, "4.17.23", "github-release"), Ok(None));
}
