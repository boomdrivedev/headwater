//! The `headwater` command line, one surface over the one core, which
//! computes nothing of its own: it reads the repository, asks the bound
//! lookups, derives the report and prints it, as JSON on request or for a
//! person; and `headwater capture`, the Boomdrive plugin's adapter, prints
//! one capture per newer release in the capture contract millpond reads.

pub mod render;
pub mod scan;
