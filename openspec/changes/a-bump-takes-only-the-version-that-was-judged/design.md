# Design

## Context

See proposal.md for why. What stands on 2026-12-23, at `53b67217`:

- `bump::asks` names the channel of each dependency whose pin is known.
  `bump::to_head` moves one on a timber channel to `Head::head`, whatever
  its launch named. The daily bump and the instant one run this same code.
  They differ only in how many releases the parameters list.
- `bump::named` already takes the newest release that the parameters
  name, and a dependency on no channel moves there.
- `bump::carry` takes a pin newer than its release as one that reached it.
- `timber.rs` reads `/<owner>/<name>/status.json` at `127.0.0.1:7420`.
  timber picks the drive itself there: the one that the repository's
  checkout last named. headwater names none, and `check` and `bump` have no
  `--drive`.
- `notes_in` takes timber's `ok` with an empty text as `WroteNothing`, and
  every other answer, or none, as `Unread`.
- weir's `HostDrives::take_drive` and `read_host_drives` are in
  `weir-attach` at `d9d6029e`, the revision headwater pins. No bump of
  weir is needed.

### What the build needs from another repository

Checked in timber's code on 2026-12-23.

| Need | Where it is | Today | First published version |
|---|---|---|---|
| The question `versions` on `drive-store.sock`, protocol 8 | timber `43a02c014`, on `bolt/timber-says-what-caused-each-version`; `drive/protocol.rs` (`Question`, `PROTOCOL`), `timber-core/src/versions.rs`, spec `versions-question` | Not on timber's main: `da98e2c33` has protocol 7. | None. The newest is `v0.27.1-pre.4`, protocol 7. It is the first version that timber publishes from a main that holds `43a02c014`. |

The build does not wait for it: each test answers from a recorded form of
`43a02c014`. The release does. A headwater with this change beside an
older timber reads no package on a timber channel, so Boomdrive's set
takes the two together. Task 1.6 writes the version here once there is
one.

## Goals / Non-Goals

**Goals:**

- The version a bump moves to comes from its parameters alone. timber can
  only take a version away, never offer one.
- One read of timber serves the scan, the capture, the check and the bump.
- A reader that cannot tell "no step" from "not known" gets no agent-free
  landing.

**Non-Goals:**

- A change of the bump's exits, or of the kind's states.
- A rule of the drive's in the script, such as a soak or a level.
- An account of how fresh timber's copy of the store is. headwater does
  not read `read` today, and does not here.
- npm, PyPI and the other lookups that give no notes. The invariant of
  steps by hand excepts an ecosystem whose versions name none.

## Decisions

### D1. The channel can only take a version away

`bump::plan` settles a dependency on a timber channel in this order:

1. The pin is the newest version named, or newer: `Met`. `asks` asks
   nothing about it.
2. The channel is not reached: `Cannot`, with why.
3. Of the versions named, the newest that the channel holds is the target.
   The pin is the target or newer: `Met`. Otherwise the moves to it.
4. The channel holds none of them: the newest named says why. Where the
   channel moved back from it, `Verdict::MovedBack`, with the version and
   the head. Where it never held it, `Cannot`.

`MovedBack` is a verdict of its own, so the change that ends a bump with
nothing to do reads a value and no words. Here it prints as not moved, and
counts and exits as one. That holds too where the pin is older than the
version named and newer than the head, which is met today.

The version is spelled as the parameters spell it. Their form was checked
before anything ran, so no text from timber reaches a shell.

- Not taken: the newest version of no higher level than the one named. It
  lets in a version that a rule holds back for a soak or a person.
- Not taken: no question to timber at all. A version that the channel
  moved back from would land.

### D2. A channel holds a version by its moves

timber gives no chain. Each version carries the moves that brought a
channel to it, with their moments. `ChannelHeld` gains `moves`, the
versions that the channel moved to, in time order, a version once for each
move. It is the bump's alone, and not in the check's JSON, as `notes` is
not.

A channel holds `v` where a move goes to `v`, and no move after the last
of these goes to a version that the version rules put before `v`, or
cannot order against it. So 0.98.0, 0.97.5, 0.98.1 leaves 0.98.0 out: the
channel took a fix and never took 0.98.0 again.

Moments are whole seconds. Of moves at one moment, the head's is last and
the others stand in version order.

- Not taken: every version older than the head. After a move back and a
  later fix, that lets in the version that was moved back from.

### D3. No move passes the version

`bump::carry` asks for `Order::Same` where it took `Newer` too. It holds on
no channel as well: `go get` can take a newer version than the one named,
since another module asks for it, and no rule judged that one. The files
are restored, and the words say `its pin 2.0.0 past 1.3.0`.

### D4. Steps from every version between

timber now gives each version that was published, and not only those that a
channel held. `steps_between` reads each one after the pin, up to the
target. The invariant asks for each version from the pin to the new one,
and a version that every channel passed over still changed what a host
needs.

A channel of the component that is refused still makes the steps unread. A
version that only its chain names would else be missing in silence.

### D5. Three answers of notes in the two that headwater has

| timber | `NotesAnswer` | A step by hand |
|---|---|---|
| `ok`, a text | `Text` | those it names |
| `ok`, an empty text | `WroteNothing` | none |
| `absent` | `Unread`, "timber holds no notes of it" with timber's words | unread |
| `refused`, `unreadable`, any other form | `Unread`, with timber's words | unread |

`NotesAnswer` stays as it is. `WroteNothing` means that a lookup read the
notes and found them empty, as GitHub's lookup uses it.

- Not taken: a fourth value for absent notes. No reader treats it
  otherwise, and each match would name it.

### D6. The question over the socket

The trait `StatusSource` becomes `VersionsSource`:

```rust
fn versions(&self, drive: &str, owner: &str, name: &str) -> Result<Value, String>;
```

Its real form, `HostTimber`, holds the socket's path. For each question it
connects, reads the first line, checks `hello` and `protocol`, writes one
line and reads one. The wait is 60 seconds, as today: timber renders the
notes as it answers. It never writes where the protocol is older than 8,
since an older timber reads the line as an ask that does not read.

The path comes from `XDG_STATE_HOME`, else `HOME`, as timber finds its own
folder. `HEADWATER_TIMBER_ADDRESS` goes. A test sets `XDG_STATE_HOME`.

`Question` refuses a field that it does not know, so headwater sends the
three that it has. The number of an event is the last change's of this
bolt, which adds it to this one function.

A component with no name is `repository` in timber's answer. A binding
that names none takes `repository`, or the component of the repository's
own name.

- Not taken: the status page where the question is not answered. Two forms
  of one answer would stay, and the page cannot tell absent notes.
- Not taken: `timber status --json` as a command. It needs a checkout of
  the producer.

### D7. The drive that timber is asked about

`headwater_store::open` gains `timber_drive(named, variable, repository)`.
It calls weir's `read_host_drives` on flume's configuration folder, and
then `take_drive`. `DriveError::NoDefault` where the host's own file is not
there gives `local`, which timber's own commands take on such a host. Every
other error is the reason that each package on a timber channel is
unreached.

Each checkout of a capture takes its own drive where the run names none.
`Timber` and `Channels` hold the drive as `Result<String, String>`, so a
checkout with no package on a timber channel never fails for it. weir is
read only where a package on a timber channel is to be asked about.

The drive of the store does not change here. A scan that names no drive
keeps its state in `headwater_local`, as today, and asks timber about the
repository's drive, as timber's page chose it until now.

- Not taken: the store's drive for both. A scan with no `--drive` would ask
  about `local`, where a drive's versions are not.
- Not taken: moving the store's drive too. It moves every host's held
  state, and is a change of its own.

### D8. A channel with no place in the answer

timber leaves out a channel that nothing has moved, and one that the
policy does not declare, alike. Today the first lists no release, and the
second is unreached. headwater takes both as unreached and says both
reasons, since a misspelt channel read as "nothing newer" hides every
version for good.

- Not taken: both as a channel with no version, which timber's design
  suggests. It is right for a new channel, and silent for a wrong name.

### D9. The commit read back

`carry` runs `git write-tree` after `git add --update`, and keeps the
tree. After the commit it compares it with `HEAD^{tree}` by `git diff
--name-only`, and adds the tracked files that `changed` gives.
`End::Moved` gains the line, none where nothing differs. A read that fails
gives a line that says so. The bump mends nothing: a hook's change is the
repository's own.

- Not taken: `--no-verify`. The hook is the repository's, and it can hold
  a rule that the merge gate also holds.

### D10. The prompts, and the kind's version

Both prompts gain a paragraph with the rule. `carry.md` moves by hand only
to the version in the bump's line, and where the line says that the
channel moved back from it or never held it, it stops short. `fix.md`
keeps the version of each commit, and keeps a newer pin that a merge of
the base brings. The kind stays at version 1: its states, stages and
deliverables are the same.

No test reads a prompt for its words (record 0001). `kind.rs` still reads
the package whole.

### D11. The words of the advisories fact

`advisories_fact` becomes `AdvisoriesReport::fact`, public. `rules.rs`
builds a report for each status and takes its fact. A `match` over
`AdvisoriesStatus` with no wildcard gives the list, so a new status does
not compile until the test holds it, and then fails where the rules do not
leave its word out.

### D12. Where the decisions stand

The accepted claims that the proposal names bind D1, D2 and D4. D3 and
D5 to D11 are this change's own, and cheap to change. Record 0024 holds D1
to D4 and D9. Record 0025 holds D5 to D8. Records 0010, 0013 and 0023 say
which part each replaces. Nothing is proposed to Boom.

### What the other changes of this bolt take from here

- `a-bump-with-nothing-left-to-do-ends-by-itself` takes `Verdict::Met` and
  `Verdict::MovedBack`.
- `a-bump-in-conflict-is-made-again-by-its-own-script` takes a plan that
  gives the same version for the same parameters while the channel holds
  it, and `carry`, which makes one commit of it.
- `headwater-takes-a-breaking-version-as-a-major-one` takes
  `VersionsSource`, the drive, the whole list of a component's versions,
  and D5.

## Risks / Trade-offs

- [This headwater meets a timber of protocol 7] → Each package on a timber
  channel is unread, `check` fails on it, and the words say to update
  timber. The set takes both at once.
- [A package whose producer publishes in another drive of the host is
  answered today by the status page, and is unread after this] → A drive
  sees its own, by the accepted decision. It is answered again once timber
  answers for a followed repository, with no change here.
- [timber renders every version's notes for each question] → It is one
  question for each package and run, as the status page is.
- [A version published long ago with no notes makes a bump wait for an
  agent] → It is only so where it lies after the pin. The agent reads what
  that version changed.
- [Two bumps where the channel moved twice] → Each version has a capture
  of its own, and the second bump finds the first one's pin.

## Migration Plan

Nothing in a store or a repository moves. Going back to the version before
needs no act: it asks the status page, which timber still serves.
