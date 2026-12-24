# Proposal

## New names

- **trigger**: an event of another tool's store that makes a source run at
  once, as `trigger = "timber"` in the adapter's declaration names.
- **`CAPTURE_TRIGGER`**: weir's variable that holds the number of the event
  that triggered the run.
- **`breaking`**: the versions of a component that hold a breaking change, as
  timber's answer has it for each version.
- **`breaking_changes`**: for one release, each version since the pin that
  holds a breaking change, with the lines of its notes that say what changed;
  the capture's fact is `breaking-changes`.

## Why

While a component's major version is 0, a breaking change bumps its
minor version, as a feature does. headwater reads a release's level from
the two versions alone, so a break of a tool below 1.0 starts its bump
at once and nobody is asked. The accepted decision
`a-version-that-timber-calls-breaking-is-offered-as-a-major-one@e65fc1c1e75a`
has timber say which version breaks something, and headwater offer it as
a major one.

A run that a trigger started can also ask timber before the host's copy
of the drive's store holds the move that triggered it, and then finds
nothing. `timber-answers-for-a-followed-repository-as-for-the-drives-own@9e6353495091`
and `a-channels-move-runs-each-source-that-reads-it-within-a-minute@0d5dd99c7773`
have headwater name the event, so that timber answers once it holds it.

## What Changes

- **A break is a major one.** Where timber says that any version after
  the pin, up to the one offered, holds a breaking change, the release's
  level is `major`, whatever number changed, and whether or not a channel
  held that version. The default rules then send it to a person, as any
  major one, with no change to them.
- **No word is no answer.** A version of which timber says nothing is
  never read as one that breaks nothing. The number alone decides then,
  as it does today and as it does for each package that timber did not
  publish.
- **The line that says what broke.** The report, its text and the
  capture give the notes' line of each breaking change since the pin. A
  break whose notes hold no such line, or could not be read, is still
  said.
- **It is kept.** A run that timber does not answer, and that gives its
  last answer, still calls the release a major one.
- **The event is named.** The adapter declares that timber triggers
  it. A capture that was handed the number of an event names it in each
  question to timber. Where timber does not hold the event in time, each
  package that the run would ask timber about is unread, so millpond runs
  the source again.

Out of scope:

- **The question itself.** headwater asks timber's `versions` question,
  and reads the three answers of notes, by this bolt's
  `a-bump-takes-only-the-version-that-was-judged`, on which this change
  builds.
- **How far a bump moves.** That same change holds a bump to the version
  its launch names, so a break that the channel reached meanwhile gets a
  capture of its own.
- **timber's word.** timber writes it and answers it, by
  `each-version-says-whether-it-breaks-something`.
- **The number's way to headwater.** weir gives it a name, by
  `a-run-names-its-event-and-what-it-did-not-take`, and millpond hands it
  on, by `millpond-host-runs-each-source-when-news-of-it-comes`.
- **What caused a version.** No cause is read and no bump is held back
  for one. It waits on timber's answer giving the causes.
- **A break of a package that timber did not publish.** No other lookup
  states one.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `timber-lookup`: the lookup gives each version that timber says breaks
  something, with its notes, and names the event its run was handed.
- `scan-report`: a break since the pin makes a release a major one, and
  each release names each break since the pin with its lines.
- `held-state`: a kept answer keeps which versions break something.
- `release-captures`: a capture's level and lines of a break, the
  adapter's trigger, and the number a run hands timber.
- `command-line`: the text gives each break of a release.

## Impact

- `crates/headwater-core`: `seams.rs`, `report.rs`, `held.rs`,
  `drive.rs`, `host_steps.rs` and a new module `breaking_changes.rs`.
- `crates/headwater-lookups`: `timber.rs`.
- `crates/headwater`: `scan.rs`, `capture.rs`, `render.rs`.
- `plugins/boomdrive`: `src/lib.rs` and `adapter.toml`. `rules.toml`
  stands as it is.
- A record in `docs/adr/`, the site's how-it-works and how-it-fits pages,
  the README and CLAUDE.md.
- Beside it, the first published timber that says which version breaks
  something, and, for a run at once, the first published millpond that acts
  on a trigger. The design names both. Neither is published on 2026-12-23. With
  an older millpond the source runs on its schedule.
- No change of the store's schema, no new event and no new dependency.
- The report's JSON gains one field, `breaking_changes`, in each release.
