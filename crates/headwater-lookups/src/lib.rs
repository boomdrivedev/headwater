//! headwater's lookups. Its release lookups (C.3), each a profile of the
//! core's `ReleaseLookup` seam: GitHub releases, through GraphQL with the
//! asker's own `gh` sign-in, fifty repositories a query, the release
//! bodies its notes (C.4); timber, the head of the channel the binding
//! names, as the host's timber serving process answers it (C.3, C.7); each
//! ecosystem's package manager, `npm`, `go` and `mise` run read-only from
//! the checkout and the configured Python and Cargo indexes (65); and
//! deps.dev where no package manager answers. The package managers and
//! deps.dev reach the world through the `seams` the tests replay. Its
//! advisory lookup (C.5), a profile of the core's `AdvisoryLookup` seam:
//! OSV, every advisory naming each version asked, through OSV's batched
//! query over HTTPS.
//!
//! What any sends beyond the host is the identities and versions asked
//! about and nothing else of the repository (37); none keeps a credential
//! (38).

pub mod cargo_index;
pub mod deps_dev;
pub mod github;
pub mod golang;
pub mod mise;
pub mod npm;
pub mod osv;
pub mod python_index;
pub mod seams;
pub mod timber;

pub use github::{GhCli, GitHubReleases, GraphQl};
pub use osv::{Osv, OsvApi, OsvHttps};
pub use seams::{Answer, HostHttp, HostRun, Http, Ran, Recorded, Run};
pub use timber::{HostServer, StatusSource, Timber};
