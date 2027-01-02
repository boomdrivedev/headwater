//! headwater's lookups. Its release lookups, each a profile of the core's
//! `ReleaseLookup` seam: GitHub releases, through GraphQL with the asker's
//! own `gh` sign-in, fifty repositories a query, the release bodies its
//! notes; timber, the head of the channel `.config/headwater.toml` names
//! for an identity, as the host's timber serving process answers its
//! question `versions` about the checkout's drive, with every version the
//! channel held for `headwater check`; each
//! ecosystem's package manager, `npm`, `go` and `mise` run read-only from
//! the checkout and the configured Python and Cargo indexes; and deps.dev
//! where no package manager answers. The package managers and deps.dev
//! reach the world through the `seams` the tests replay. Its advisory
//! lookup, a profile of the core's `AdvisoryLookup` seam: OSV, every
//! advisory naming each version asked, through OSV's batched query over
//! HTTPS. Its branch lookup: a branch of a repository on GitHub as a
//! dependency channel, its head and whether a commit is on its line,
//! through `gh api` with the asker's own sign-in. `channels` asks each
//! dependency channel of a run once, through either, and `policy` whether a
//! producer declares a timber channel that nothing has moved, through
//! `gh api`. `release_files` asks whether a release's files are there.
//!
//! What any sends beyond the host is the identities and versions asked
//! about and nothing else of the repository; a lookup is reached with the
//! asker's own credentials or none, and none keeps a credential.

pub mod cargo_index;
pub mod channels;
pub mod deps_dev;
pub mod git;
pub mod github;
pub mod golang;
pub mod mise;
pub mod npm;
pub mod osv;
pub mod policy;
pub mod python_index;
pub mod release_files;
pub mod seams;
pub mod timber;

pub use github::{GhCli, GitHubReleases, GraphQl};
pub use osv::{Osv, OsvApi, OsvHttps};
pub use seams::{Answer, HostHttp, HostRun, Http, Ran, Recorded, Run};
pub use timber::{HostTimber, Timber, VersionsSource};
