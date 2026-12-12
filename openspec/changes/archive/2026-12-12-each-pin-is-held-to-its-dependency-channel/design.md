## Context

See proposal.md for why. What the design rests on:

- **The binding.** `headwater_core::config::Config` reads `[[timber]]`
  entries (`identities`, `prefixes`, `channel`, `component`), and
  `Config::timber_for` gives the entry that names an identity closest,
  outright before a prefix, with no rule between two alike.
  `headwater::scan::lookups_for` asks timber alone where `timber_for`
  answers and timber is bound.
- **The timber lookup.** `headwater_lookups::timber` reads the host's
  serving process through the `StatusSource` seam and `read_head` takes
  the declared channel's `at.value.head.to.version`. timber's status
  gives each channel's head and its whole chain of promotions, each with
  the version and index it moved the channel to (timber's
  channel-status spec; `Channel::At { head, chain, read }`, `chain` a
  list of `[claim, promotion]` pairs). The recorded answer
  `tests/answers/timber-status.json` holds a chain of none.
- **GitHub.** The GitHub releases lookup reaches GitHub through `gh`,
  signed in as the asker. The lookups' `Run` seam runs a program on the
  host, and `Recorded` answers its runs from files for the tests.
- **Pins.** A `Declaration` gives its `pin`, a version or unknown with
  why. A flake input at a branch or a revision, and a Cargo git
  dependency, is unknown today, and no declaration keeps the commit its
  lock records.
- **The bump.** `headwater_boomdrive::bump::plan(&params, &reading)` is
  pure and reaches no lookup; `bump::run` runs the plan's moves and
  commits them. `main.rs` joins them.

## Goals / Non-Goals

**Goals:**

- One rule, a dependency's channel, read by the scan, the check and the
  bump alike, so the three never disagree about which channel a producer
  is held to.
- The check's judgement is pure core logic over the answers the
  lookups give, tested as units; the lookups are tested against recorded
  answers; a few tests run the binary
  (`logic-is-tested-as-units-and-few-tests-run-the-binary`).
- The check is safe to require in a gate: it writes nothing, so two
  gates running it at once in one checkout cannot clash.

**Non-Goals:**

- No new seam with a fake. The core judges data; the lookups reach
  timber through `StatusSource` and GitHub through `Run`, which their
  tests answer from recordings, as today.
- No held state for the check. It asks every channel on every run: a
  gate's answer is never one a scan kept.
- No wiring of any consumer's gate; the site's page shows how one is
  wired.

## Decisions

### D1. A dependency's channel is the entry that names it closest

`Config::dependency_channel(&Identity) -> Option<DependencyChannel>`,
where `DependencyChannel` is `Timber { channel, component }` or
`Git { branch }`: the entry of either kind that names the identity
outright, else the one whose matching prefix is longest. `parse`
refuses a file in which two entries, of either kind, name one identity
outright or give one prefix, so at most one entry is closest.
`timber_for` answers only where the dependency channel is a timber
entry, and every reader goes through `dependency_channel`.

`[[git]]` takes the keys `[[timber]]` takes, `identities` and
`prefixes`, beside `branch`, and no `input`: a dependency's
declarations already locate each pin, in whichever lockfile.

Alternatives: two entries that name one identity alike give it no
channel and are both named, as two tiers alike place nothing; not
taken, since a gate would then refuse a pin for a reason only the file
holds, which `parse` can say at once. The longest prefix is a rule of
bindings alone: a tier's placing keeps outright before a prefix, with
two prefixes alike, as the tiers declaration states. The narrative's
sketch of `identity` and `input` in `every-promotion-passes-one-gate`:
not taken, so both kinds of entry read alike.

### D2. The check holds a timber pin to its channel's chain by version

The channel held a version where its head, or a promotion of its
chain, moved it to that version; the pin is held where its version is
one of them, compared by the dependency's version rules. timber names
one artifact for each version, held first by beta and then by stable
(`channel`), so a version names the artifact.

Alternatives: hold the lock's commit to the commit of the tag of each
version the chain names; not taken, since timber's status names
versions and indexes and no commits, and it would ask GitHub for each
tag. Hold the pin to the head alone; not taken, since the invariant
lets a pin stand that its channel held and has since left.

### D3. A branch's line is its head and every commit the head descends from

The branch lookup, `headwater_lookups::git`, runs `gh api` through the
`Run` seam: `repos/<owner>/<name>/branches/<branch>` for the head, and
`repos/<owner>/<name>/compare/<branch>...<commit>` for each pin, whose
`status` of `identical` or `behind` puts the commit on the line, and
`ahead` or `diverged` puts it off. A compare GitHub answers `Not Found`
after the branch was read is a commit GitHub does not know, off the
line; a branch or repository it does not know is unreached.

Alternatives: the branch's first-parent line, the commits the branch
itself pointed at; not taken, since GitHub answers it only commit by
commit, and the schema sets' branches are written one commit on the
last by their installation, so the two agree there. A fetch of the
branch into a scratch clone, read with `git merge-base --is-ancestor`;
not taken, since it fetches history on each run where one request per
pin answers.

### D4. The check fails a pin it cannot show held, and asks nothing of an unbound one

The check refuses a pin that gives nothing to ask about, a timber
channel's pin unknown or a branch's commit not recorded, and fails on a
channel it cannot reach. It asks nothing about a dependency that no
entry names, and counts it.

Alternatives: pass a pin it cannot judge, as a scan reports it unknown;
not taken, since a gate that passes what it cannot see lets through the
pin the invariant breaks. Refuse every dependency no entry names, since
`dependency-channel` is broken by a producer that names no channel; not
taken, since headwater cannot tell a producer of the family from any
third party's package, and the binding is where a consumer says which
are.

### D5. headwater offers and moves a pin only to its channel's head

The bump stays pure: `bump::plan` gives the moves as today, `main.rs`
asks the channel's head of each dependency the plan would move that has
a dependency channel, and `bump::hold_to_heads(plan, heads)` turns each
move whose release is not its head into one not moved, naming the head
or why the channel was not reached. A met dependency is never asked
about. The scan asks no release lookup about a dependency on a branch,
so no capture offers it a release the bump would refuse.

Alternatives: trust the capture's release, which the scan took from the
head; not taken, since a channel moved back after the capture would
move the pin to a version its channel no longer offers. Ask a branch's
dependency of its package manager and GitHub's releases, as before; not
taken, since each release offered would be refused by the bump.

### D6. Where the parts sit

- `headwater_core::config`: `GitBinding`, `DependencyChannel`,
  `dependency_channel`, the refusals.
- `headwater_core::declaration`: `Declaration.revision`, serialized
  where present; `flake.rs` fills it from the node's `locked.rev`,
  `cargo.rs` from the lock entry of the package whose `source` is
  `git+` of the dependency's repository, after `#`.
- `headwater_core::check`: the pure judgement, from the reading, the
  binding and each channel's answer (`Held(versions)` with its head for
  timber, `OnLine(commit, bool)` with its head for a branch, or
  `Unreached(why)`), to a report of each pin's verdict and the counts.
- `headwater_lookups::timber`: `read_chain` beside `read_head`, from
  the same channel it finds; `headwater_lookups::git`: the branch
  lookup; `headwater_lookups::channels`: asks each distinct channel once
  for a run, and each pin of it.
- `headwater::check`: gathers the answers and renders the text and the
  JSON; `main.rs` gains the subcommand `check` with `--repo` and
  `--json`.

## Risks / Trade-offs

- [The chain's JSON is read from timber's serialization, which only
  timber's `status.json` fixes] → the recorded answer is taken from a
  real `timber status --json` of a channel promoted twice, and the
  reading refuses a chain it cannot read as unreached, never as empty.
- [The check needs the host's timber serving process, so it runs on the
  host and no forge runner] → the decision accepts it; the unreached
  words say how to start it.
- [An unread declaration may hide a pin of a producer] → it is named in
  the check's text and JSON; a lockfile headwater cannot parse fails the
  consumer's own build first.
- [The ancestry test lets through a commit merged into the branch that
  the branch never pointed at] → the branches it holds are written only
  by an installation, one commit on the last; D3 says where the reading
  would change.
- [A consumer's GitHub rate limit] → one request per branch head and
  one per pin, signed in as the asker.

## Migration Plan

Nothing is carried. A file with two entries that name one identity
outright, or one prefix, was read before, the later winning, and is now
refused: no repository of the family holds a `.config/headwater.toml`
yet. Each consumer adds its
entries and `headwater:check` to its main gate's required checks in its
own change once this one lands.
