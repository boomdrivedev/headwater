//! The `headwater` command line, one surface over the one core, which
//! computes nothing of its own: it reads the repository, asks the bound
//! lookups, derives the report and prints it, as JSON on request or for a
//! person; and the Boomdrive plugin's two parts: `headwater capture`, its
//! adapter, reads each checkout of the drive its configuration names and
//! prints one capture per newer release, offered to each repository that
//! takes it, in the capture contract millpond reads, and `headwater bump`, the one script of its kind
//! `headwater/bump`, moves each release a launch names and commits it.
//! `headwater check`, a required check of a consumer's main gate, holds
//! each pin to its dependency channel.

pub mod ack;
pub mod capture;
pub mod check;
pub mod render;
pub mod scan;
