//! headwater's lookups. Its release lookups (C.3), each a profile of the
//! core's `ReleaseLookup` seam: GitHub releases, through GraphQL with the
//! asker's own `gh` sign-in, fifty repositories a query, the release
//! bodies its notes (C.4); and timber, the head of the channel the binding
//! names, as the host's timber serving process answers it (C.3, C.7). Its
//! advisory lookup (C.5), a profile of the core's `AdvisoryLookup` seam:
//! OSV, every advisory naming each version asked, through OSV's batched
//! query over HTTPS.
//!
//! What any sends beyond the host is the identities asked about, and for
//! OSV their versions, and nothing else of the repository (37); none keeps
//! a credential (38).

pub mod github;
pub mod osv;
pub mod timber;

pub use github::{GhCli, GitHubReleases, GraphQl};
pub use osv::{Osv, OsvApi, OsvHttps};
pub use timber::{HostServer, StatusSource, Timber};
