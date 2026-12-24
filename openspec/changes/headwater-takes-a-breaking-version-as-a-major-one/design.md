# Design

## Context

See proposal.md for why. What stands on 2026-12-23, at `53b67217`:

- `Context::release` (`report.rs`) gives a release its level through
  `Rules::level`, from the pin and the version. `held::found_release`
  gives the event's level the same way. `drive::drive_release` states the
  facts of the use whose pin is oldest, its level among them, and joins
  `advisories` and `lookup` over every stated use.
- `timber::read_head` lists one release, the channel's head. The
  versions between the pin and the head reach the bump alone, through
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

Checked in each repository's code on 2026-12-23. The build starts once 1
and 2 stand. Until 3 and 4 do, a run is handed no number and works as
today, so they hold back no task.

| | Need | From | Today | First published version |
|---|---|---|---|---|
| 1 | headwater asks the `versions` question on `drive-store.sock` for a timber package, with the drive, and reads each version's notes as text, absent or unreadable | this bolt, `a-bump-takes-only-the-version-that-was-judged` | No commit. `timber.rs` reads `status.json`. | ships with this change |
| 2 | Each version in that answer says yes, no or nothing of a breaking change | timber, `bolt/timber-says-which-versions-break-something`, `each-version-says-whether-it-breaks-something` | No commit: its branch is at timber's main, `da98e2c33`. `VersionHeld` at `43a02c014` has no such field. | none; the newest timber is `v0.27.1-pre.4` |
| 3 | The name by which a run is handed the number of its event | weir, `a-run-names-its-event-and-what-it-did-not-take` | A plan alone, `053b770e`: `invocation` takes `trigger: Option<u64>`, and the run finds it in the variable `CAPTURE_TRIGGER`, in decimal digits. | none |
| 4 | A run that timber's event triggers at once, handed that event's number | millpond, `millpond-host-runs-each-source-when-news-of-it-comes`, on a weir that holds `f8a80e11` (weir `v0.7.0` or newer) and need 3 | A plan alone, `71c2dc0`. millpond's main and its newest version, `v0.4.0`, pin weir `d9d6029e`, which reads no `trigger`. | none |

Two least versions stand beside the headwater that ships this: the first
timber that holds need 2, and the first millpond that holds need 4.
Neither is published. Tasks 2.1 and 4.3 write each into this table once it
is, and Boomdrive's set takes the three together.

timber's half of the event is written: `Question` at `43a02c014` takes
`event`, from protocol 8 on, and refuses a field that it does not know.
It is on `bolt/timber-says-what-caused-each-version`, and no published
version holds it yet. The timber that holds need 2 must hold it too.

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

Every other lookup gives an empty list. `timber.rs` fills it from each
version of the bound component in the `versions` answer. A lookup's
question names no pin, so the lookup hands over every such version, and
the core takes those after the pin and up to the release by the version
order, as `host_steps` takes its span.

timber's word is read as three values: yes, no, and not said. The plan
takes `breaking`, `true` or `false`, left out where not said. Task 2.1
reads the form that timber landed, and changes that one function where it
is another. Any form that the function does not know leaves the identity
unreached: a word misread as "no" would send a break out at once.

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

weir's plan puts the number in the environment and not on the command
line, so that an adapter that does not know it runs as before. weir drops
it for a declaration that names no `trigger`, so D8 comes with it. Task 4.2
reads the name from weir's landed code.

- Not taken: moving headwater's weir for the constant. The pin
  `d9d6029e` is 216 commits behind, with breaking changes of the store's
  opening, and headwater spells `CAPTURE_CONFIG` itself today.

### D7. A run waits for one event once

timber waits up to 30 seconds for the event and then says that it does
not hold it. The answer's `what` names the event and the store. The
source remembers such an answer, and gives it for every later question of
the run with no ask. A drive with ten checkouts would else wait 30
seconds for each package of each. Any other unreadable answer is that
repository's alone. The read of the socket waits 60 seconds.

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
change, and go into one record of `docs/adr/`. Nothing is proposed to
Boom.

## Risks / Trade-offs

- [A break that no commit names goes out as a feature] → The decision
  accepts it. The checks of the using repository find it.
- [timber's answer could also say that it could not read a version's
  index] → That is a fourth word. As planned here it leaves the package
  unread, for ever where the index stays unreadable. Where timber lands
  such a word, the planner is asked before task 2.1 is built.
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
