//! The one decision of whether headwater's generated events are fresh:
//! they are what weir's generator writes from `schema/` now
//! (each-stores-events-have-one-schema-and-one-generator). The task
//! `store:schema-generated` makes it through `examples/schema-generated.rs`,
//! and the crate's unit test through this file.

use std::path::{Path, PathBuf};

use weir_schema::{check, Form, Outputs};

fn crate_dir() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
}

/// The folder weir writes headwater's events into: `src/events/`.
pub fn generated() -> PathBuf {
    crate_dir().join("src/events")
}

/// The store's schema, `schema/` at the repository's root.
pub fn schema() -> PathBuf {
    crate_dir().join("../../schema")
}

/// Each file of the folder `rust` that differs from what weir writes from
/// `schema`, is missing, or names no version, by its path, with how. weir
/// writes the Rust in memory and compares, so the check writes nothing and
/// needs no network, no `weir` binary and no Node. It is an error where
/// weir cannot read or refuses the schema.
pub fn differences(schema: &Path, rust: &Path) -> Result<Vec<String>, String> {
    let outputs = Outputs {
        form: Form::Store,
        rust: Some(rust),
        typescript: None,
    };
    check(schema, &outputs)
        .map(|found| found.iter().map(ToString::to_string).collect())
        .map_err(|failure| format!("weir could not check the schema: {failure}"))
}
