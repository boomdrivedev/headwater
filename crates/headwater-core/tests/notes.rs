//! The notes seam's suite, `headwater_core::notes::suite`, run against the
//! fake, as headwater's notes folder runs it against its profile.

use headwater_core::notes::{suite, MemoryNotes};

#[test]
fn c6_the_notes_suite_holds_memory() {
    suite::suite(MemoryNotes::default);
}
