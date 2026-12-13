## Why

A consumer pins a git branch at a revision: weir pins the `stable`
branch of boomdrivedev/schemas in `devenv.yaml` and `devenv.lock` at one
commit, and the cloud pins the same branch. `headwater check` holds such
a pin to its branch where `flake.lock` or `Cargo.lock` records it, but
headwater reads no `devenv.lock`, offers a dependency on a branch no
release, and spells no move of a pin at a revision. So no capture
offers the branch's head, `headwater bump` cannot move the pin to it,
and the check never sees the schema sets' pins. The accepted decision
`dependency-channels-are-named-in-headwater-and-checked-in-the-merge-gate@2d744bb7200c`
says headwater moves a pin only to its channel's head and the check
refuses a pin the channel never held; the invariant
`each-pin-on-main-is-on-its-dependency-channel@cb304620d069` is what
it holds. This change builds both for a pin on a branch.

## What Changes

- **A dependency on a branch is pinned at its commit.** Where a
  `[[git]]` entry names a dependency's branch, its pin is the commit
  its locks record, where each declaration records one and they agree.
  It is unknown, with why, where a declaration records none or two
  record different commits.
- **The branch lookup lists the branch's head.** A scan asks the branch
  lookup, the release lookup `branch`, about each dependency on a
  branch. The lookup lists the branch's head as the one release, with
  its commit's date, its link and its commit's message as notes. A
  binding names `branch` in `release_lookups` as it names the others.
- **The head is a dependency on a branch's one newer release.** The
  report holds the head where it is not the pin, at level undecided,
  since a commit has no parts. Where the pin is the head, nothing is
  newer. A capture offers the head with the move to it.
- **A pin on a branch moves to a commit.** A flake input that names a
  revision moves by an edit of its claims from that revision to the
  commit, then `nix flake lock`. One that names a ref, or none, moves by
  `nix flake update <input>`. A devenv input moves the same way, by
  `devenv.yaml` and `devenv update <input>`.
- **`headwater bump` moves a dependency on a branch to its head.** It
  meets one already pinned at the release. Otherwise it runs its moves,
  and the dependency is moved only where every lock then records the
  release, which the bump holds to the branch's head before it runs.
- **The devenv description.** headwater reads each root input of
  `devenv.lock` as it reads `flake.lock`'s, its claims the lines of
  `devenv.yaml` that give its URL. A binding names it `devenv`, and it
  binds where the checkout tracks `devenv.lock`. So the check holds the
  schema sets' pins to their branch.

Out of scope, each waiting on a later change:

- A Cargo git dependency named at a revision, as headwater names weir's
  crates, has no claim. Its move is `cargo update -p <package>`, which
  leaves the revision in place, so the bump names it not moved. A later
  headwater change gives a Cargo declaration its claims and moves a
  `rev` by an edit. headwater naming weir's dependency channel waits on
  that change.
- The commits between the pin and the head are not read. The head's
  message alone stands for the steps by hand since the pin, as timber's
  head alone does for a channel. Reading each commit's message waits on
  a later change, if a branch ever names a step by hand.
- Each consumer's `[[git]]` entry for boomdrivedev/schemas lands in that
  consumer's own change once this one lands.

## Capabilities

### New Capabilities

- `devenv-description`: the devenv dependency description. It reads
  each root input of `devenv.lock` as a declaration with its identity,
  pin, revision, label and claims in `devenv.yaml`. It spells the move
  of an input at a tag or on a branch.

### Modified Capabilities

- `branch-lookup`: the lookup lists a branch's head as a release, with
  its date, its link and its commit's message as notes.
- `lookup-binding`: `branch` is a release lookup's name. A dependency
  on a branch is asked of the branch lookup alone, where bound.
- `scan-report`: a dependency on a branch is pinned at the commit its
  locks record. Its branch's head is its one newer release, at level
  undecided.
- `release-captures`: the capture of a branch's head carries the move
  to it.
- `release-bumps`: the bump meets or moves a dependency on a branch by
  its commit. Each lock must record the release after the moves.
- `nix-flake-description`: an input not pinned at a tag moves to a
  commit, by its claims or by `nix flake update <input>`.
- `pin-check`: the check holds each pin that `devenv.lock` records to
  its branch.
- `repository-reading`: the bound descriptions include `devenv`.
- `tiers-declaration`: `dependency_descriptions` names `devenv`.

## Impact

- `crates/headwater-core`: `declaration.rs` gives a dependency its
  commit. `reading.rs` gives a dependency's pin and version rules under
  the binding, which `report.rs` and `held.rs` read. `report.rs` holds
  a branch's head as the newer release. `flake.rs` spells the move to a
  commit, and shares its reading with a new `devenv.rs`. `moves.rs`
  and `reading.rs` bind `devenv`.
- `crates/headwater-lookups`: `git.rs` reads the head's date and
  message and lists the head as the release lookup `branch`, through
  the `Run` seam, with recorded answers.
- `crates/headwater`: `scan.rs` asks the branch lookup about each
  dependency on a branch.
- `plugins/boomdrive`: the bump's plan and its check after the moves
  read a dependency's pin and rules from the reading.
- The report's JSON: a dependency on a branch gives its commit as its
  pin, and the head as its newer release.
- Docs: records 0014 to 0017 in `docs/adr/`, record 0013 amended, the
  README, CLAUDE.md and the site's how-it-works page.
