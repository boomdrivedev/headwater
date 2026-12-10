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

/// The versions of headwater's store that the cloud speaks, each one of
/// [`events::VERSIONS`], listed apart from the versions the schema holds:
/// a version the tree holds is listed here only once the cloud's pin of the
/// store marks it, so headwater commits no event the cloud would refuse
/// (each-tool-offers-only-schema-versions-the-cloud-speaks).
pub const SPOKEN: &[u32] = &[1];

/// Each event that names its maker, `v<N>.<Name>`, with the field that
/// names it: none, since an acknowledgement's `by` names a person as the
/// request gave them, not the store's principal, and a scan names no one
/// (an-event-that-names-its-maker-is-pushed-by-its-maker).
pub const MAKERS: &[(&str, &str)] = &[];

#[cfg(test)]
mod tests {
    use super::*;

    /// Each version headwater lists as spoken is one the generated Rust
    /// holds, and no event names its maker.
    #[test]
    fn c6_each_spoken_version_is_generated() {
        assert_eq!(SPOKEN, [1]);
        for spoken in SPOKEN {
            assert!(
                events::VERSIONS.contains(spoken),
                "version {spoken} is spoken but the schema holds {:?}",
                events::VERSIONS
            );
        }
        assert!(MAKERS.is_empty());
    }
}
