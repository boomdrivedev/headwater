# Design

## Context

See proposal.md for why. What stands on 2026-12-24, at the bolt's `d2ddbf04`:

- `Context::release` (`report.rs`) gives a release its level through
  `Rules::level`, from the pin and the version. `held::found_release`
  gives the event's level the same way. `drive::drive_release` states the
  facts of the use whose pin is oldest, its level among them, and joins
  `advisories` and `lookup` over every stated use.
- The timber lookup asks the question `versions` on `drive-store.sock`
  (record 0025), and lists one release, the channel's head. The versions
  between the pin and the head reach the bump alone, through
  `ChannelHeld::notes`.
- `Listed` is what a lookup says of a release. `FoundRelease` is its form
  in a `Scanned` event, with `upstream_facts`, a map from a name to a JSON
  text. `schema/v1/Scanned.schema.json` takes any name there, and refuses
  any other new property.
- `scan::with_notes` keeps the notes that a run read on the host, and
  gives a kept answer its notes from there.
- `capture::configured` reads `CAPTURE_CONFIG` from the environment by
  its name. The plugin's `rules.toml` sends a patch or a minor from
  timber to the bump at once, and every major one to a person.

### What the build needs first

Checked in each repository's code on 2026-12-24. Needs 1 to 3 stand. Until
need 4 does, a run is handed no number and works on its schedule, so it
holds back no task.

| | Need | From | Where it stands | First published version |
|---|---|---|---|---|
| 1 | headwater asks the `versions` question on `drive-store.sock` for a timber package, with the drive, and reads each version's notes as text, absent or unreadable | this bolt, `a-bump-takes-only-the-version-that-was-judged` | built, in this branch | ships with this change |
| 2 | Each version in that answer says yes, no or nothing of a breaking change, and the question takes `event` | timber, `each-version-says-whether-it-breaks-something` | `0d316c290` gives `breaking`; `dff47bda5` takes `event` | `v0.30.0` |
| 3 | The name by which a run is handed the number of its event | weir, `a-run-names-its-event-and-what-it-did-not-take` | `cd29595e`: the declaration's `trigger`, `Invocation::trigger`, and the variable `CAPTURE_TRIGGER`, in decimal digits | `v0.10.0` |
| 4 | A run that timber's event triggers at once, handed that event's number | millpond, `a-line-of-news-runs-each-source-that-waits-for-it`, by its check of each minute, on a weir that holds need 3 | a plan alone, `0cf29ec9`. millpond's newest version, `v0.4.0`, pins weir `d9d6029e`, which reads no `trigger` | none |

Two least versions stand beside the headwater that ships this: timber
`v0.30.0`, and the first millpond that holds need 4. A timber from `v0.28.0`
on answers headwater too, with no word of a breaking change, so the number
alone decides there. A timber that does not know `event` cannot be asked by
a run that was handed one; each timber that answers `versions` knows it.

weir's `cd29595e` also gives the end of a run the list `not_taken`, for an
item that was found and rightly left. A package that timber could not answer
about does not go there. It is a failure, so that the source runs again.

## Goals / Non-Goals

**Goals:**

- One function decides a level, for the report and for the event.
- A break is never lost: not where timber does not answer, not where the
  notes cannot be read, and not where the oldest pin of a drive is on no
  timber channel.
- No change of the store's schema, so two hosts of a drive can run
  different versions of headwater.

**Non-Goals:**

- A break read from notes. Notes give the words of a break that timber
  said, never the break.
- A change of the default rules, or a level of its own for a break.
- A read of a version's index. timber alone reads its signed records.

## Decisions

### D1. The lookup gives the versions that break something, and the core applies them

`seams.rs` gains, on `Listed`:

```rust
/// Each version of the component that its publisher says holds a breaking
/// change, with its notes, whether or not the lookup lists it.
pub breaking: Vec<BreakingVersion>,

pub struct BreakingVersion { pub version: String, pub notes: Option<NotesAnswer> }
```

Beside it, `breaking_unread: Vec<UnreadVersion>`, each `version` with its
`reason`: the versions of which timber could not read it. Every other lookup
gives two empty lists. `timber.rs` fills them from each version of the bound
component in the `versions` answer. A lookup's question names no pin, so the
lookup hands over every such version, and the core takes those after the pin
and up to the release by the version order, as `host_steps` takes its span.

timber answers `breaking` in its one answer form, as it answers `notes`.
headwater reads `ok` with `true` or `false`; `absent`, or no such member, as
not said; and anything else, `unreadable`, `refused` or a form that it does
not know, as unread with the reason. A failed read taken as "not said" would
send a break out at once.

One function, `ok`, reads each answer of timber and each part of one. It
gives the value, or an error with its kind and its words, and nothing else in
the crate looks at the member `answer`. So timber's next form of an error
changes that function alone.

- Not taken: the lookup lists each version between as a release. A run
  would then offer versions that the channel does not hold (record 0013).
- Not taken: a flag for the release alone. The versions between, and
  whose notes to read, would be lost, and the lookup does not know the
  pin.

### D2. One function gives the level

A new module `breaking_changes.rs` holds `since(rules, pin, version, breaking)`,
the versions in the span, oldest first, and `level(rules, pin, version,
prerelease, breaking)`: `Major` where the span is not empty, else
`Rules::level`. `Context::release` and `found_release` call it.
`Rules::level` stays the function of two versions that version-rules
describes.

A prerelease with a break is `major` too. The decision says "whatever
number changed", and a drive that sends its prereleases on without a
person would else send a break with them. The mark `prerelease` stays.

Statement clause 70 reads a level from the two versions alone. The
accepted decision is newer and governs. The report still reads no level
from notes, which is what the clause guards.

### D2a. A failed read inside the span leaves the package unread

`breaking_changes::not_offered` gives, for a pin and a release, the sentence
that says why the release is not offered, where `breaking_unread` holds a
version in the span. `scan::report` applies it to this run's answers before
they are kept: the lookup's listing becomes unreached with that sentence. So
the last answer that was read stands, the run fails the package, and millpond
runs the source again. A version outside the span changes nothing, since one
lost old version would else hold back every update for good.

The rule holds also where another version of the span is known to break
something. One rule is simpler, and the next run offers the release whole.

**Where a failed read lasts.** timber reads an index from a checkout of its
repository that a timber command ran in on this computer. A drive that
follows another drive's repository has none, and there timber answers each
version `unreadable`. headwater treats that as any failed read: the package
is unread. It says so once for the package and not once for each version: one
sentence names each version, gives each reason of timber's once, reasons that
differ in the version alone being one, and says the two ways out:

> 0.98.0 is not offered: timber could not say whether 0.97.5 and 0.98.0 hold
> a breaking change: `<timber's words>`. timber reads it through a checkout of
> acme/app on this computer: run `timber status` in one. Or read what changed
> and move the pin by hand.

Each run's completion fails the package with that sentence, so it stands in
millpond's status for as long as it holds. The store takes one event for it,
since a failure with the same words as the one held adds nothing. `headwater
check` prints it under the pin and does not fail on it: the pin is held by its
channel.

- Not taken: the release offered as a major one. A person would be told of a
  break that nobody saw.
- Not taken: an end to the asking after some tries. The answer comes by
  itself once timber can read the index.

### D3. The notes' lines come from the family's section or git-cliff's mark

`host_steps.rs` already walks list items under a heading. That walk
becomes one function that gives each item with its heading, which
`steps_named` and `breaking_changes::lines_named` share. A line is an item under
`Breaking changes`, the group that each family `cliff.toml` writes, or an
item that holds `[**breaking**]`. timber renders the notes of a
repository with no `cliff.toml` by git-cliff's default template, which
writes that mark and has no such group.

`ReleaseReport` gains `breaking_changes: Vec<BreakingChange>`, each with `version`,
`lookup`, `lines`, and `unread` where the notes could not be read. Notes
that timber answers as absent are unread, as this bolt's first change
takes them.

- Not taken: the whole notes of each version that breaks something. The
  decision asks for the line, and a version's notes can be long.

### D4. The event keeps the versions as an upstream fact

`found_release` writes the versions of the span into
`FoundRelease::upstream_facts` as `breaking`, a JSON list, and
`FoundRelease::listed` takes it out again into `Listed::breaking`, with no
notes. The publisher states the fact, so the place is the right one.
`HeldAnswer::for_pin` drops each version that the pin is past.

An older headwater that reads such an event reports the fact as one more
upstream fact, and a store with no such event reads as before.

- Not taken: a property of its own in the schema. The object admits no
  other property, so an older headwater on another host of the drive
  could not read the store.
- Not taken: only the level. A pin that moved past the break would keep
  it.

`with_notes` keeps the notes of each version of the span on the host
beside the release's own, and reads them back for a kept answer. No line
is in the store.

### D5. A capture joins the breaks of every stated use

`drive_release` joins `breaking_changes` over the stated uses, each version once,
oldest first, a use that has its lines before one that has not. Where the
join is not empty, the fact `level` is `major`. This matters where the
oldest pin is on no timber channel and another repository's is: `lookup`
then names `timber`, and a level of `minor` would match
`release-channel-bump`.

The plugin states the fact `breaking-changes`, as it states `host-steps`. A
version with no line gives one sentence of headwater's in its place, so
the list always says which break has no words. There is no word such as
`none` for no break, since a drive's rule reads the level. A person reads
the lines in the excerpt, which gives the notes of the head alone, so its
assertion ends with them.

- Not taken: `unread` for the whole fact, as `host-steps` gives. That
  word stops a program from taking a part for the whole. Here the level
  already says it, and a line that was read helps the person.

### D6. The number of the event goes from the capture to the lookup

`capture::configured` reads `CAPTURE_TRIGGER` as it reads `CAPTURE_CONFIG`,
by its name, and refuses a value that is no number: a run that dropped it
would answer from before the event and count the trigger as read. The number goes
into the source of timber's answers that the capture's `Lookups` hold.
The source is made once for a run and shared by every checkout. `scan`,
`check` and `bump` make theirs with none.

weir puts the number in the environment and not on the command
line, so that an adapter that does not know it runs as before. weir drops
it for a declaration that names no `trigger`, so D8 comes with it.

- Not taken: moving headwater's weir for the constant. The pin
  `d9d6029e` is 216 commits behind, with breaking changes of the store's
  opening, and headwater spells `CAPTURE_CONFIG` itself today.

### D7. A run waits for one event once

timber waits up to 30 seconds for the event and then says that it does
not hold it. The answer's words name the event and the store. The
source remembers such an answer, and gives it for every later question of
the run with no ask. A drive with ten checkouts would else wait 30
seconds for each package of each. Any other unreadable answer is that
repository's alone.

**The limit is 120 seconds for one answer.** timber waits up to 30 seconds
for the event. It then starts reads of indexes for 20 seconds, and the last
of them can take some 30 more: 80 together. The other 40 are for the notes,
which timber renders as it answers. A question that ran out of time is unread
and never read as "no". The source remembers it too and asks nothing more in
that run, and the next run asks again. So a run waits out the limit once at
most, inside the 240 seconds after which millpond's plan ends a source.

An unreached package is a failure in the run's completion today.
millpond's plan moves its position only at a run that named no failure, so
the trigger stays unread and the source runs again, after one minute and then
ever more seldom. So the run never says "nothing new" of a repository that
timber did not answer for.

- Not taken: an end of the whole run with a failure at the first such
  answer. millpond would try it again just the same. The packages that
  timber does not publish would lose what the run already read of them.

### D8. The adapter says which store triggers it

`adapter.toml` gains `trigger = "timber"`. No published millpond refuses the
line: `read_declarations` ignores a field it does not know at each weir
that a millpond version pins, `63c99591`, `76604699`, `7f6a3467` and
`d9d6029e`. Such a millpond runs the source on its schedule, as today. So
the line can land before need 4, and the least millpond is the first that
acts on it, not the first that reads past it.

### D9. Where the decisions stand

The two accepted decisions of the proposal bind. D2's prerelease, D3's
two forms, D4 and D5's sentences are this change's own and cheap to
change, and they and D2a go into one record of `docs/adr/`. Nothing is proposed to
Boom.

## Risks / Trade-offs

- [A break that no commit names goes out as a feature] → The decision
  accepts it. The checks of the using repository find it.
- [A package of a followed repository is unread on a computer with no
  checkout of it] → D2a: its words say what to do, at each run.
- [Many packages whose answers each take long pass millpond's 240 seconds
  together] → timber keeps each index that it read, so the next run is
  faster.
- [A repository on no timber channel is not told of a break between its
  pin and the oldest pin that is on one] → No lookup of its own says it.
  The number decides, as for each package that timber did not publish.
- [A template of a repository's own that names its section otherwise gives
  no line] → The break is still said, and the notes are linked.
- [The words of timber's missing event change] → The run then asks each
  package and waits for each. It is slow and never wrong.

## Migration Plan

Nothing moves. An event written before this change holds no `breaking`
and reads as one that says nothing. Going back leaves an upstream fact in
the store that the version before gives as it is.
