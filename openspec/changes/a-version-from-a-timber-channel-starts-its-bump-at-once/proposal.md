# Proposal

## Why

A small new version of a family tool waits until 06:00 the next morning
before any repository starts its bump, and headwater reads timber only
as often as the package's tier says. A flake that carries the tool to
others then reaches its own users a day late, and as a `chore`, which
moves no channel that takes releases alone. The accepted decisions
`a-bump-holds-one-version-and-its-script-makes-it-again-on-a-conflict@a9e871c980af`,
`headwaters-plugin-carries-the-whole-update-path-as-one-package@c9f657fc1487`
and
`no-pin-goes-back-with-a-channel-and-a-fix-goes-out-as-a-new-version@e92bf5b2b63d`,
and the invariant
`headwater-scans-a-tier-only-once-its-cadence-has-passed@ef8dc0257548`,
say that such a bump starts at once.

## What Changes

- **A rule for timber's versions, with no window.** The default rules
  gain `release-channel-bump`, after the two advisory rules and before
  the daily one. A patch or a minor that comes from a timber channel
  launches `headwater/bump` at once. The rule names no repository, so
  the bump goes to each repository the capture is offered to. Every
  other patch or minor is still gathered once a day.
- **timber is read at each ask.** A package on a timber channel has no
  cadence. Each scan and each capture asks timber for it, whatever its
  tier's cadence, and it makes no tier due. An ask that finds what is
  already held writes no event.
- **The bump goes to the channel's head as it runs.** For a package on
  a timber channel, `headwater bump` moves the pin to the version the
  channel holds at that moment, which may be newer than the one its
  launch named, and names that version in its commit. It reads the steps
  by hand from the notes of each version that any channel of the
  component held since the pin.
- **No pin goes back.** Where the channel's head is the pin or older,
  the bump moves nothing.
- **A repository gives the type of the commit.** A `[[timber]]` or
  `[[git]]` entry of `.config/headwater.toml` may hold `commit`, one of
  `fix`, `feat` and `chore`; it is `chore` where the entry holds none.
- **A bump with nothing left to do ends by itself.** Version 2 of the
  kind `headwater/bump` ends the place on the bump's exit 4, with
  nothing submitted, no agent and no wait on a caller.

The last part waits on flume. flume's change
`flume-gives-a-script-the-revision-that-its-change-conflicts-with`, in
its bolt `a-script-can-make-its-change-again-after-a-conflict`, gives a
command stage an end for nothing to do and a kind that lands an end with
nothing submitted, and settles their names. The kind's part is the last
task group. It starts once a version of flume holds that end, and takes
the names from flume's specs. Until that group is done, exit 4 goes to
the agent stage `carry`, as it does today.

Out of scope, each waiting on another change:

- **Work in each repository, and an item for each version.** millpond's
  `millpond-starts-a-rules-work-in-each-repository-that-uses-the-version`,
  in its bolt `millpond-acts-as-soon-as-news-comes`, launches a rule
  that names no repository in each repository of `offered_to`, and sends
  each version that a rule with no window matches as an item of its own.
- **News that runs the source.** The adapter's `news = "timber"` waits
  on millpond's reading of it
  (`a-channels-move-runs-each-source-that-reads-it-within-a-minute`).
- **A bump made again on a conflict.** The bump's own part waits on the
  flume change above, which gives the script the revision. A conflict
  goes to the stage `fix` as today.
- **No circle of bumps.** It waits on timber's index carrying what caused
  each version (`each-version-carries-the-path-of-what-caused-it`).
- **Telling a drive of a move back.** The line in the inbox waits on a
  later headwater change and on millpond.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `default-rules`: a fifth rule, for a patch or a minor from a timber
  channel, with no window and no repository.
- `release-captures`: a capture's `lookup` names each lookup that lists
  the version for a repository it is stated for, and a run asks timber
  whatever is due.
- `due-tiers`: a package on a timber channel has no cadence, is asked at
  each run and makes no tier due.
- `held-state`: a run that only asked timber writes its event only where
  timber answered otherwise than is held.
- `command-line`: a scan asks timber beside the tiers that are due.
- `tiers-declaration`: an entry's `commit`.
- `timber-lookup`: the notes of each version a component's channels
  held, for the bump.
- `release-bumps`: the move to a timber channel's head at the run, the
  steps by hand since the pin from timber, and the commit's type.
- `bump-kind`: version 2, which ends a place with nothing left to move.

## Impact

- `plugins/boomdrive`: `rules.toml`, `src/bump.rs`, and
  `kinds/bump@2/` beside `kinds/bump@1/`.
- `crates/headwater-core`: `config.rs`, `held.rs`, `report.rs`,
  `drive.rs` and `seams.rs`.
- `crates/headwater-lookups`: `timber.rs` and `channels.rs`.
- `crates/headwater`: `scan.rs` and the bump in `main.rs`.
- A drive that took the default rules into its own policy takes the new
  rule there, before `release-bump`; a repository or host that locks
  `headwater/bump@1` locks `headwater/bump@2`.
- Docs: the site's how-it-works and how-it-fits pages, the README,
  CLAUDE.md and record 0023.
