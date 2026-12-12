## Why

A pin moves by `headwater bump`, by a person's edit or by an agent's
commit, and nothing holds the pin it lands at to the producer's channel:
the Boomdrive flake can pin a tool's version that only the tool's beta
held, and a tool can pin a schema set that only the `beta` branch held.
The accepted decision
`dependency-channels-are-named-in-headwater-and-checked-in-the-merge-gate@2d744bb7200c`
gives the rule to headwater, which reads every lockfile already, and the
invariant `each-pin-on-main-is-on-its-dependency-channel@cb304620d069`
is what it holds: each pin on a consumer's main is an artifact that the
pin's dependency channel has held. This change names a dependency
channel for each producer a consumer pins, moves a pin only to that
channel's head, and adds the check that refuses a pin the channel never
held.

## What Changes

- **A dependency channel for each producer (`dependency-channel`).**
  `.config/headwater.toml` names it: a `[[timber]]` entry with its
  `channel`, as today, or a new `[[git]]` entry with its `branch`, each
  naming identities outright or by a prefix. A dependency's channel is
  the entry that names it outright, else the one whose prefix of it is
  longest; a file that names one identity outright twice, or gives one
  prefix twice, across both kinds of entry, is refused.
- **`headwater check`.** It reads the checkout and its binding, and
  asks of each pin of each dependency that has a dependency channel
  whether the channel held it: for a timber channel, whether the
  channel's head or a promotion of its chain moved it to the pin's
  version; for a branch, whether the commit the lock records is the
  branch's head or one the head descends from. It refuses a pin the
  channel never held, and one it cannot show held. It asks nothing
  about a dependency no entry names, and it writes nothing: no store,
  no notes, no file. It prints text, or one JSON document for `--json`,
  and exits 0 where every pin is held, 1 where one is not, and 2 where
  it refused its input. It is a required check of a consumer's main
  gate alone, so a bolt may pin a beta artifact to test against
  staging.
- **The branch lookup.** A branch's head, and whether a commit is on
  its line, asked of GitHub with the asker's own `gh` sign-in.
- **The timber lookup answers a channel's chain.** Beside the head it
  lists for a scan, it answers every version the channel held, for the
  check.
- **A declaration carries the commit its lock records.** Each flake
  input's declaration carries `flake.lock`'s locked revision, and each
  Cargo git dependency's the commit `Cargo.lock` resolves, so the check
  can hold a commit to a branch.
- **`headwater bump` moves a pin only to its channel's head.** Before
  it moves a dependency that has a dependency channel, the bump asks the
  channel's head, and moves the dependency only where the release the
  parameters name is that head; otherwise it names the dependency not
  moved, with the head. It reaches no other lookup.
- **A scan asks only the dependency channel.** The timber lookup alone
  answers an identity whose dependency channel is a `[[timber]]` entry,
  and an identity whose dependency channel is a branch is asked of no
  release lookup, since none lists a branch's head.

Out of scope, each waiting on a later change:

- Listing a branch's head as a release, moving a pin at a revision to
  it, and reading `devenv.lock`, where a tool pins the schema sets, wait
  on a later headwater change, which waits on this one; until it lands,
  the check holds the pins of `flake.lock` and `Cargo.lock` to a branch.
- Each consumer's binding, and `headwater:check` in its main gate's
  required checks, land in each consumer's own change once this one
  lands; headwater's own waits on headwater naming weir's dependency
  channel, since it pins weir by revision.
- Reading a channel of another drive's timber store through the cloud
  (`a-drive-reads-another-drives-publishes-through-headwater`) waits on
  the change that builds that decision; the check reads the host's
  timber serving process, as the scan does.

## Capabilities

### New Capabilities

- `pin-check`: `headwater check`: which pins it holds to their
  dependency channels, when a timber channel or a branch held a pin,
  the pins it refuses, what it asks and writes, its text and JSON, and
  its exit.
- `branch-lookup`: a branch of a repository on GitHub as a dependency
  channel: its head, and whether a commit is on its line.

### Modified Capabilities

- `tiers-declaration`: `[[git]]` entries name a branch; each identity's
  dependency channel is the closest entry; a file that names one
  identity outright twice, or one prefix twice, or leaves out an entry's
  `channel` or `branch`, is refused.
- `timber-lookup`: the lookup answers every version a channel held; the
  timber lookup alone answers an identity whose dependency channel is a
  `[[timber]]` entry.
- `lookup-binding`: an identity whose dependency channel is a branch is
  asked of no release lookup.
- `release-bumps`: the bump asks the dependency channel's head of each
  dependency that has one, moves it only to that head, and reaches no
  other lookup.
- `nix-flake-description`: each input's declaration carries the
  revision the lock records.
- `cargo-description`: a git dependency's declaration carries the commit
  `Cargo.lock` resolves.

## Impact

- `crates/headwater-core`: `config.rs` reads `[[git]]` entries and
  gives each identity its dependency channel; `declaration.rs` carries a
  revision, which `flake.rs` and `cargo.rs` fill; a new module judges
  each pin against its channel's answer; `seams.rs` gains the seam of a
  dependency channel; the tiers declaration's table of refusals gains
  its cases.
- `crates/headwater-lookups`: `timber.rs` reads a channel's chain; a
  new `git.rs`, the branch lookup, over `gh api` through the `Run` seam,
  with recorded answers.
- `crates/headwater`: the subcommand `check`; `scan.rs` asks timber by
  dependency channel and asks nothing of a branch's dependency;
  `main.rs` asks each channel's head before a bump.
- `plugins/boomdrive`: the bump's plan takes each channel's head as an
  answer and moves only to it.
- The report's JSON form gains each declaration's `revision`, where its
  lock records one.
- Docs: records 0009 to 0013 in `docs/adr/`, the README, CLAUDE.md and
  the site's how-it-works page.
