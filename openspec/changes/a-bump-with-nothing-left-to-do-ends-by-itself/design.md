# Design

## Context

See proposal.md for why. This change is planned on
`a-bump-takes-only-the-version-that-was-judged`, as its commit `9bb9ed93`
writes it, and is built after that change is in the bolt. It takes from
there:

- `Verdict::Met`, for a pin at the newest version named or newer, with no
  question asked. That is the first case, and it is whole.
- `Verdict::MovedBack`, with the version and the channel's head. It is read
  from `ChannelHeld::moves`, the channel's moves in time order, and not from
  the head. It prints as not moved, and exits 1.
- `to_commit`, for a dependency on a branch. Where the head is another
  commit than the one named, it gives `Verdict::Cannot`, and exits 1.

`Ended::exit` gives 4 only where every dependency is met. The kind's `move`
sends each exit but 0 to `carry`. For exit 4, that agent stops short and
asks the drive's ops, so a person hears of a bump that had no work.

### What this needs from another repository

Checked in Flume's code on 2026-12-23.

| Need | Where it is | First published version |
|---|---|---|
| A kind reads its script's exit, `{ ev = "stage.exit", is = 4 }` | flume `07e9f0327`, `flume-core/src/atoms.rs` (`STAGE_EXIT`, `KIND_EVIDENCE`) | v0.65.0 |
| A landing place with no change against its base ends as done, and its end `over/nothing` says so | flume `07e9f0327`, `flume-core/src/submit.rs` (`nothing_left`, `ends_with_nothing`) | v0.65.0 |
| Both of them on Flume's main | flume `12b4b255b` | v0.65.0 |
| An exit that ends the work is read past the stage's bound | flume `f4cf5a6ba`, `flume-core/src/chart.rs` | **v0.66.1** |

**Flume v0.66.1 is the first published version that holds all of them**,
and the least version for `headwater/bump@2`. v0.65.0 and v0.66.0 run it
too, but can leave a place waiting where the script finds nothing left
after an earlier failure. Any Flume before v0.65.0 refuses its launch:
`launch.rs` there refuses a kind that names an evidence it does not bind,
and makes nothing.

headwater's build and its tests need no Flume. weir's kinds crate, at
`d9d6029e`, which both pin today, reads the guard.

## Goals / Non-Goals

**Goals:**

- One function says that a dependency has nothing left to do, and in what
  words. The exit, the output and a second run after a conflict all ask it.
- A host with an older Flume runs each bump as it does today.

**Non-Goals:**

- A read of git to learn whether the place holds a change. Flume does that.
- A new exit. Exit 4 has the meaning already, and gains two cases.
- A second run, or anything of a conflict.

## Decisions

### D1. One function answers

```rust
impl Planned {
    /// Why nothing is left to do for this dependency, in words for a
    /// person; none where something is.
    pub fn nothing_left(&self) -> Option<String>;
}
```

| Verdict | Answer | Words |
|---|---|---|
| `Met` | some | `the checkout pins 1.5.0` |
| `MovedBack`, the head older than the version | some | `timber stable moved back from 1.5.0 to 1.4.0` |
| `MovedBack`, any other head | some | `timber stable moved back from 1.5.0, and is at 1.5.1 now` |
| `MovedOn` | some | `branch stable is at c0ffee… now, and that commit has a bump of its own` |
| `Move`, `Cannot` | none | |

The commit is written whole. `Plan::nothing_left` is true where each
dependency's answer is some. The second run after a conflict makes its plan
from the files as they are once the base is merged, and asks the same
function.

`Verdict::MovedOn` is new, with the channel and its head. `to_commit` gives
it in place of `Cannot` where the branch answered with another commit. A
branch that was not reached, or has no head, stays `Cannot`.

- Not taken: a test of the words of `Cannot`. A changed word would send a
  bump to an agent in silence.
- Not taken: `Met` for all three. The output would say that the checkout
  pins a version that it does not.

### D2. Moved back from each version that is newer than the pin

The first change decides `MovedBack` by the newest version named. The
accepted decision says "each version that the launch names". So the verdict
is `MovedBack` only where the channel once held each version named that is
newer than the pin, and holds none of them. Where it never held one of them,
the verdict is `Cannot`, and an agent looks. The words name the newest.

A version that the channel never held is not one of the three cases. No
capture offers one, so its launch or its channel's name is wrong, and
someone must look.

### D3. How a run ends for such a dependency

`End` gains `Out(String)`, with the words of D1, for `MovedBack` and
`MovedOn`. Its line keeps the first word of any pin that stays where it is,
and ends with what the reader needs:

```text
not moved pkg:github/acme/forge 1.5.0: timber stable moved back from 1.5.0 to 1.4.0, so nothing is left to do for it
nothing left to do: each version named is in the checkout already, or its channel has left it
headwater bump: 0 moved, 0 met, 1 not moved, 0 with a step by hand
```

The second line is printed only at exit 4. The count keeps its four
numbers, and an `Out` is one not moved. The line of a met dependency stays
as it is.

`exit` gives 1 for `NotMoved` alone. The order stays: 2, 1, 3, 4, 0. So a
daily bump that moved React, and has nothing left to do for forge, exits 0
or 3 by React's steps. Exit 4 is then exactly `Plan::nothing_left` for a run
that was not refused.

- Not taken: exit 1 for a bump with a moved dependency and one out of its
  channel. An agent would open to do nothing, and the merge of the moved
  one would wait on it.
- Not taken: a new first word, such as `left`. The first change's
  requirement names such a dependency not moved.

### D4. A second version of the kind

Flume before v0.65.0 refuses a kind that reads an exit, and a kind cannot
read one only where Flume can. A script cannot say it another way either:
Flume reads an exit 0 with no commit as failed. So the reading goes into a
package of its own, `kinds/bump@2`, beside `kinds/bump@1`.

A launch of `headwater/bump` takes the newest version that the repository's
lock names, else the newest of the host's lock. So each repository keeps
version 1 until its lock names version 2, on an old Flume and on a new one.
The default rules name the kind with no version, and stay.

Version 2 is version 1 with:

- `version = 2`, and on `move`, between `passed` and `failed`:
  `{ when = { ev = "stage.exit", is = 4 }, to = "landing" }`.
- a `carry.md` with no word of exit 4, which never reaches it, and with the
  rule for a dependency with nothing left to do (D5).
- the same `fix.md`, as a file of its own, since a package names no file
  outside itself.

Exit 4 goes to `landing`, and not to a final state of its own. There, Flume
compares the files of the place with the base's. With no change it submits
nothing, and the launcher reads `nothing was left to do`. With an agent's
repair still in the files, it submits the place, and `landing` still sends a
failed submission to `fix`.

This change leaves version 1 as it finds it. On such a host, exit 4 goes to
`carry`, whose agent stops short to the drive's ops. A late bump of one
branch exits 4 there too, so that agent no longer moves the pin back.

- Not taken: the reading in version 1. Each host with an older Flume would
  refuse every bump.
- Not taken: no version 1 once version 2 is there. A lock that names it
  would then name a package that the plugin does not hold.

### D5. The prompt of `carry`

It gains a paragraph: where a line says that nothing is left to do for a
dependency, leave its pin where it is, carry no step for it, and ask no one
about it. The report names it so. The paragraph for a dependency not moved
says that it holds for the others alone. The first change's rule, that no
pin goes past the version that was judged, stays. Its case of a channel that
moved back goes, and its case of a version that the channel never held
stays. No test reads a prompt for its words (record 0001).

### D6. Who reads the words

Flume's end `over/nothing` says that nothing was left to do, and names the
base. It does not repeat the script's output, which it keeps whole in the
run's `output.log`. The case is in that output. No event of headwater's
store tells of a bump, and this change adds none.

### D7. Where the decisions stand

The accepted decision binds D1, D2 and exit 4 of D3. The rest is this
change's own, and cheap to change. Record 0026 holds D1 to D4, status
proposed. Nothing is proposed to Boom.

### What the other changes of this bolt take from here

- `a-bump-in-conflict-is-made-again-by-its-own-script` takes
  `Plan::nothing_left`, exit 4, and `kinds/bump@2`. It adds its own
  transitions to version 2, which is not published before the whole bolt
  is. Version 1 gets none.

## Risks / Trade-offs

- [A repository moves its lock to version 2 on a host with an older Flume] →
  Flume refuses the launch and names `stage.exit`. The site names the least
  Flume beside the command that writes the lock.
- [A repository never moves its lock] → Its bumps run as today: an agent
  opens for a bump with nothing to do, and asks the drive's ops.
- [On version 1, a bump of several that exits 1 and names a branch that
  moved on] → The agent reads a line that says nothing is left to do for it.
  Version 2's prompt says it as a rule.
- [A channel moved back by mistake, and takes the version again an hour
  later] → The bump has ended by then. The version is the channel's head
  again, so the next run captures it.
- [Two packages hold two prompts that are nearly the same] → Until version 1
  ends. A test holds that the two statecharts differ in the one transition.

## Migration Plan

1. The bolt lands, and Boomdrive's set takes headwater's version. Nothing
   changes for a repository whose lock names version 1.
2. Once each host that runs a repository's bumps has Flume v0.66.1 or later,
   that repository records version 2: `flume kinds lock headwater/bump@2`,
   and commits `.config/flume.lock`.

To go back, a repository takes the entry of version 2 out of its lock:
`flume kinds lock --remove headwater/bump@2`.
