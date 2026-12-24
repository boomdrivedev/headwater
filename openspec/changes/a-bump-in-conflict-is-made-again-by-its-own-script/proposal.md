# Proposal

## Why

Two tools that publish at one moment start two bumps of one repository.
Both change the same lock file, so the second one conflicts once the first
has merged. Today that bump waits for a person. The accepted decision
`a-bump-holds-one-version-and-its-script-makes-it-again-on-a-conflict@1318b128211e`
has the bump's own script make it again, since the script writes a lock
file exactly and an agent costs more.

## What Changes

- **A bump in conflict is made again by its script.** `headwater bump`
  reads `FLUME_CONFLICT_REVISION`, the base's revision that the merge queue
  tested against. It merges that revision into the bump's branch, takes the
  base's copy of each file that the bump moved, and moves each dependency
  again. No agent runs.
- **It moves to the same version again**: the one that the launch names,
  never a newer head of the channel.
- **It ends with nothing left to do** where the base already holds the
  version or a newer one. The merge is committed, the files are the base's
  own, and flume submits nothing.
- **An agent takes over any other conflict.** Where another file
  conflicts, or a file that the bump moved also holds someone's repair, the
  bump leaves the branch and the checkout as they were and exits 5. The
  kind then starts `fix`, with the merge queue's words.
- **Version 2 of the kind sends a conflict to its script.** From
  `landing`, a conflict goes to `move` for the first five submissions, and
  to `fix` after them. Version 1 stays as it is, for a host whose Flume is
  older.
- **Nothing committed is moved onto another base.** The bump merges, and
  never rebases or rewrites a commit.

What works already and stays: a first run, which gets no revision; a
submission that fails its checks, which goes to `fix`; and what `fix` does
with a conflict.

Out of scope:

- **Which version a bump moves to**, by
  `a-bump-takes-only-the-version-that-was-judged`.
- **When nothing is left to do, its exit and where the kind takes it**, by
  `a-bump-with-nothing-left-to-do-ends-by-itself`.
- **The two trailers of a bump's commits, the merge's among them.** They
  wait on the later change of this bolt that writes them. Here every commit
  is made at one place, so that it can.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `release-bumps`: the revision that a bump takes in, the files it takes
  from it, what it leaves to an agent, and the exit 5.
- `bump-kind`: where a conflict goes, how often the script tries, and what
  the agents are told.

## Impact

- `plugins/boomdrive`: `src/bump.rs`, `kinds/bump@2/kind.toml` and both
  its prompts, `tests/bump_run.rs` and `tests/kind.rs`.
- `crates/headwater`: `main.rs` and `tests/bump.rs`.
- One record in `docs/adr/`, the site's how-it-works and how-it-fits pages,
  the README and CLAUDE.md.
- Beside version 2 of the kind, flume v0.66.1 or later, as
  `a-bump-with-nothing-left-to-do-ends-by-itself` names it. The first
  published flume that gives the revision and runs the script again is
  v0.65.0.
- `kinds/bump@1` is not changed, so no repository locks it again. Version 2
  is published first with the whole bolt, so no lock names it before.
- No new event, no change of a store's schema and no new dependency.
