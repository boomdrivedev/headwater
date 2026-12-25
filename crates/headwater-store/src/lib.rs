//! headwater's store for each drive: where the held state of each
//! repository of the drive is kept as events, opened through weir-resident
//! as every tool of the family opens its store
//! (a-tool-opens-its-store-for-a-drive-through-weir-resident), and the
//! host's folder of the notes a scan read, which the store never holds.
#![deny(missing_docs)]

// The Rust that `weir schema gen schema --rust
// crates/headwater-store/src/events` writes. store:schema-generated checks
// it byte for byte, so neither rustfmt nor a person edits it.
#[rustfmt::skip]
pub mod events;
pub mod drive_store;
pub mod notes_folder;
pub mod open;

use livestore_schema::Event as _;

use events::v1;

pub use drive_store::DriveStore;
pub use notes_folder::NotesFolder;

/// The events of headwater's store that headwater commits and the cloud
/// speaks, each by the name its generated type carries, listed apart from
/// the events the schema holds: an event the tree holds is listed here only
/// once the cloud's pin of the store marks its version, so headwater commits
/// no event the cloud would refuse
/// (each-tool-offers-only-schema-versions-the-cloud-speaks,
/// a-reader-names-each-event-by-its-stores-generated-definition).
pub const SPEAKS: &[&str] = &[v1::Scanned::NAME, v1::Acknowledged::NAME];

/// Each event that names its maker, `v<N>.<Name>`, with the field that
/// names it: none, since an acknowledgement's `by` names a person as the
/// request gave them, not the store's principal, and a scan names no one
/// (an-event-that-names-its-maker-is-pushed-by-its-maker).
pub const MAKERS: &[(&str, &str)] = &[];

/// The check of `store:schema-generated`, the example's own file.
#[cfg(test)]
#[path = "../examples/schema-generated/check.rs"]
mod check;

#[cfg(test)]
mod tests {
    use super::*;

    /// Each event headwater lists as spoken is one the generated Rust
    /// holds, and no event names its maker.
    #[test]
    fn c6_each_spoken_event_is_generated() {
        assert_eq!(SPEAKS, ["v1.Scanned", "v1.Acknowledged"]);
        for spoken in SPEAKS {
            assert!(
                events::NAMES.contains(spoken),
                "{spoken} is spoken but the schema holds {:?}",
                events::NAMES
            );
        }
        assert!(MAKERS.is_empty());
    }

    fn differences(rust: &std::path::Path) -> Vec<String> {
        check::differences(&check::schema(), rust).unwrap_or_else(|why| panic!("{why}"))
    }

    /// The committed events are what weir's generator writes from the
    /// schema, decided by the one check `store:schema-generated` runs, which
    /// this test takes from the example's own file; and a copy with one byte
    /// of a version's file changed is named by that file alone
    /// (each-stores-events-have-one-schema-and-one-generator).
    #[test]
    fn c6_the_committed_events_are_what_weir_writes() {
        let generated = check::generated();
        assert_eq!(differences(&generated), Vec::<String>::new());

        let copy = tempfile::TempDir::new().unwrap();
        for name in ["mod.rs", "v1.rs"] {
            std::fs::copy(generated.join(name), copy.path().join(name)).unwrap();
        }
        let mut bytes = std::fs::read(copy.path().join("v1.rs")).unwrap();
        let last = bytes.len() - 1;
        bytes[last] = if bytes[last] == b'\n' { b' ' } else { b'\n' };
        std::fs::write(copy.path().join("v1.rs"), bytes).unwrap();
        let named = differences(copy.path());
        assert_eq!(named.len(), 1, "{named:?}");
        assert!(
            named[0].contains("v1.rs") && named[0].contains("differs"),
            "{named:?}"
        );
    }
}
