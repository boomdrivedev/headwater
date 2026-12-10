//! The store's seam suite, `headwater_core::store::suite`, run against
//! the fake, as headwater's store for each drive runs it against its
//! profile.

use headwater_core::store::{suite, Memory};

#[test]
fn b6_the_store_suite_holds_memory() {
    suite::suite(Memory::default);
}
