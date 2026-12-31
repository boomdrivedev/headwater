//! headwater's core: what a repository depends on, which releases of each
//! dependency are newer than its pin, and the report of both.
//!
//! The core is one derivation over one reading of a repository state and
//! what the lookups answered:
//! `report = derive(reading, listings, options, now)`. Reading a
//! repository changes nothing in it, and the derivation reaches no
//! lookup and writes nothing. The seams are traits: a dependency
//! description reads declarations, a release lookup lists an identity's
//! releases with the notes it carries, and the tiers declaration,
//! `.config/headwater.toml`, binds tiers and lookups.

pub mod actions;
pub mod breaking_changes;
pub mod cargo;
pub mod check;
pub mod config;
pub mod container;
pub mod declaration;
pub mod devenv;
pub mod drive;
pub mod files;
pub mod flake;
pub mod golang;
pub mod held;
pub mod host_steps;
pub mod identity;
pub mod mise;
pub mod moves;
pub mod notes;
pub mod npm;
pub mod python;
pub mod reading;
pub mod release_files;
pub mod report;
pub mod seams;
pub mod store;
pub mod version;
pub mod watch;

pub use config::{
    Binding, CommitType, Config, ConfigError, DependencyChannel, GitBinding, TierDeclaration,
    TimberBinding, Updates,
};
pub use declaration::{Declaration, Dependency, Pin, Unread};
pub use drive::{releases, DriveRelease, RepositoryReport, Use};
pub use files::Files;
pub use identity::Identity;
pub use moves::{describe_move, describe_moves};
pub use reading::{
    read_repository, read_with_base, Base, BaseSettings, Onto, Reading, RepositoryState,
};
pub use report::{derive, Options, Report, RunAccount};
pub use seams::{
    Advisories, Advisory, AdvisoryLookup, AdvisoryQuery, Listed, Listing, NotesAnswer, Query,
    ReleaseLookup, Severity,
};
pub use version::{Level, Order, Rules, TagScheme};
