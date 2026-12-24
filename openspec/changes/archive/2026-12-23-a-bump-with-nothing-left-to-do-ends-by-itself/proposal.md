# Proposal

## Why

A bump can find that its work is over before it starts. Another bump
landed the version, the channel moved back from it, or the branch it
follows has moved on. Today each of these reaches an agent. In the last
case its prompt asks it to move the pin by hand, and a late bump can so
take a repository back to an older commit. The accepted decision
`a-bump-holds-one-version-and-its-script-makes-it-again-on-a-conflict@1318b128211e`
ends such a bump with nothing submitted and no agent.

## What Changes

- **Three cases leave a dependency with nothing to do**, and one function
  answers for all three:
  1. The checkout pins the version named, or a newer one.
  2. The channel moved back from the version named, also where it has
     since moved on to a newer one.
  3. The dependency follows a branch, and the branch's head is another
     commit than the one named.
- **The exit says so.** A bump exits 4 where it moved nothing and every
  dependency has nothing left to do. Case 2 and case 3 exit 1 before this
  change.
- **One such dependency holds back no other.** A daily bump that moved
  React, and finds that the channel moved back from forge, exits as it
  would for React alone.
- **The bump says which case it was**, in one line for each dependency,
  and ends a bump with nothing to do by a line that says so.
- **The kind reads that exit, as `headwater/bump@2`.** Its first stage
  takes exit 4 to the place's end with no agent. Flume then finds no change
  against the base, submits nothing and tells the launcher. Where an
  agent's repair is still in the files, they differ from the base's, and
  Flume submits the place as today.
- **The plugin holds one version of the kind.** `kinds/bump@2` takes the
  place of `kinds/bump@1`, by the rule
  `until-an-outside-account-holds-data-each-tool-reads-only-the-newest-format@4c1fc17f2245`:
  no repository's lock names the kind yet, and no outside account uses it.
- **The kind needs Flume v0.66.1 or later.** An older Flume refuses the
  launch and names the evidence that it does not know. The package's comment
  and the site say so, beside how a repository takes the kind.

What works already and stays: a pin at the version named, or newer, moves
nothing and exits 4. Flume ends a place with no change by itself, whatever
kind it runs.

Out of scope:

- **Which version a bump moves to, and how the channel's moves are read**,
  by `a-bump-takes-only-the-version-that-was-judged`. This change is built
  on it.
- **The second run after a conflict**, by
  `a-bump-in-conflict-is-made-again-by-its-own-script`. It asks the
  function that this change adds. Until then, an agent takes the base in
  after a conflict, and Flume ends the place where no change is left.
- **The lock of each repository.** A repository takes the kind by a
  commit of its own.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `release-bumps`: when a dependency has nothing left to do, what the bump
  says of it, and the exit.
- `bump-kind`: the one package is version 2, which reaches no agent where
  nothing is left to do.

## Impact

- `plugins/boomdrive`: `src/bump.rs`, its tests, and the kind's package,
  moved from `kinds/bump@1` to `kinds/bump@2`. `rules.toml` is not changed.
- `crates/headwater`: the help of `bump`, and tests of the binary.
- One record in `docs/adr/`, the site's how-it-works and how-it-fits
  pages, the README and CLAUDE.md.
- The kind asks for Flume v0.66.1 or later. headwater's own build needs
  nothing from Flume.
- No new event, no change of the store's schema and no new dependency.
