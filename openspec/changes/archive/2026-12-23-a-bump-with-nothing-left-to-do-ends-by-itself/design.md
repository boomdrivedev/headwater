# Design

## Context

See proposal.md for why. This change is built on
`a-bump-takes-only-the-version-that-was-judged`, as the bolt holds it at
`24fe9772`. It takes from there:

- `Verdict::Met`, for a pin at the newest version named or newer, with no
  question asked. That is the first case, and it is whole.
- `Verdict::MovedBack { channel, version, to, head }`: the channel moved to
  the version, then back to the older `to`, and its head is `head`. It is
  read from `ChannelHeld::moves`, the channel's moves in time order. It ends
  as `End::NotMoved`, and exits 1.
- `to_commit`, for a dependency on a branch. Where the head is another
  commit than the one named, it gives `Verdict::Cannot`, and exits 1.
- The prompts of the kind, which keep an agent at the version judged.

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
and the least version for the kind. v0.65.0 and v0.66.0 run it too, but can
leave a place waiting where the script finds nothing left after an earlier
failure. A Flume before v0.65.0 refuses the launch, names the evidence that
it does not bind, and makes nothing.

headwater's build and its tests need no Flume. weir's kinds crate, at
`d9d6029e`, which both pin today, reads the guard.

## Goals / Non-Goals

**Goals:**

- One function says that a dependency has nothing left to do, and in what
  words. The exit, the output and a second run after a conflict all ask it.
- A bump with no work reaches no agent and no person.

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
impl Plan {
    /// Whether nothing is left to do for any dependency.
    pub fn nothing_left(&self) -> bool;
}
```

| Verdict | Answer | Words |
|---|---|---|
| `Met` | some | `the checkout pins 1.5.0` |
| `MovedBack`, the channel still there | some | `its dependency channel, timber stable, moved back from 1.5.0 to 1.4.0` |
| `MovedBack`, the channel moved on | some | `its dependency channel, timber stable, moved back from 1.5.0 to 1.4.0, and its head is 1.5.1` |
| `MovedOn` | some | `its dependency channel, branch stable, has its head at c0ffee… now` |
| `Move`, `Cannot` | none | |

The commit is written whole. The second run after a conflict makes its plan
from the files as they are once the base is merged, and asks the same
functions, so both are public.

`Verdict::MovedOn` is new, with the channel and its head. `to_commit` gives
it in place of `Cannot` where the branch answered with a commit that the
parameters do not name. Where they name several commits of one branch, and
the head is one of them but not the last, the verdict stays `Cannot`: that
head has no other bump, so someone looks. A branch that was not reached, or
has no head, stays `Cannot`.

- Not taken: a test of the words of `Cannot`. A changed word would send a
  bump to an agent in silence.
- Not taken: `Met` for all three. The output would say that the checkout
  pins a version that it does not.

### D2. Moved back from each version that is newer than the pin

The accepted decision says "each version that the launch names". So, where
the channel holds none of the versions named, the verdict is `MovedBack`
only where the channel once held each of them that is newer than the pin.
Where it never held one of them, the verdict is `Cannot`, which names the
newest such version, and an agent looks. The words of `MovedBack` name the
newest version. A version named that the channel still holds settles the
dependency as record 0024 says.

A version that the channel never held is not one of the three cases. No
capture offers one, so its launch or its channel's name is wrong, and
someone must look.

### D3. How a run ends for such a dependency

`End` gains `Out(String)`, with the words of D1, for `MovedBack` and
`MovedOn`. Its line keeps the first word of any pin that stays where it is,
and ends with what the reader needs:

```text
not moved pkg:github/acme/forge 1.5.0: its dependency channel, timber stable, moved back from 1.5.0 to 1.4.0, so nothing is left to do for it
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
- Not taken: a new first word, such as `left`. The spec names such a
  dependency not moved.

### D4. The kind reads exit 4, and has one version

The package moves from `kinds/bump@1` to `kinds/bump@2`, with the prompts as
the bolt holds them, and gains:

- `version = 2`, and on `move`, between `passed` and `failed`:
  `{ when = { ev = "stage.exit", is = 4 }, to = "landing" }`.
- a comment that names the least Flume, v0.66.1.
- a `carry.md` with no word of exit 4, which never reaches it, and with the
  rule for a dependency with nothing left to do (D5).

One package is one prompt and one statechart. No repository's lock names the
kind and no outside account uses it, so nothing has to move
(`until-an-outside-account-holds-data-each-tool-reads-only-the-newest-format@4c1fc17f2245`).
The default rules name the kind with no version, and stay.

Exit 4 goes to `landing`, and not to a final state of its own. There, Flume
compares the files of the place with the base's. With no change it submits
nothing, and the launcher reads `nothing was left to do`. With an agent's
repair still in the files, it submits the place, and `landing` still sends a
failed submission to `fix`.

- Not taken: version 1 kept beside it for a host with an older Flume. Two
  prompts and two statecharts would be kept for a host that no one has.
- Not taken: the reading in version 1. A package of one identity would then
  need another Flume than it did.

### D5. The prompt of `carry`

It gains a paragraph: where a line says that nothing is left to do for a
dependency, leave its pin where it is, carry no step for it, and ask no one
about it. The report names it so. The paragraphs for a dependency not moved
hold for the others alone. The case of a version that the channel never held
stays. No test reads a prompt for its words (record 0001).

### D6. Who reads the words

Flume's end `over/nothing` says that nothing was left to do, and names the
base. It does not repeat the script's output, which it keeps whole in the
run's `output.log`. The case is in that output. No event of headwater's
store tells of a bump, and this change adds none.

### D7. Where the decisions stand

The accepted decision binds D1, D2 and exit 4 of D3. The one version of D4
is the accepted rule it names. The rest is this change's own, and cheap to
change. Record 0026 holds D1 to D4, status proposed. Nothing is proposed to
Boom.

### What the other changes of this bolt take from here

`a-bump-in-conflict-is-made-again-by-its-own-script` takes
`Plan::nothing_left`, exit 4 and `kinds/bump@2`. It adds an exit 5, which
the kind reads too, and a merge of the base that a bump with nothing left to
do keeps. So the requirements here say what exit 4 does, and what the bump
does for such a dependency, and not that nothing else happens.

## Risks / Trade-offs

- [A repository takes the kind on a host with an older Flume] → Flume
  refuses the launch and names `stage.exit`. The site names the least Flume
  beside the command that writes the lock.
- [A channel moved back by mistake, and takes the version again an hour
  later] → The bump has ended by then. The version is the channel's head
  again, so the next run captures it.

## Migration Plan

The bolt lands, and Boomdrive's set takes headwater's version. A repository
takes the kind once each host that runs its bumps has Flume v0.66.1 or
later: `flume kinds lock headwater/bump@2`, and a commit of
`.config/flume.lock`. To go back, it takes the entry out again:
`flume kinds lock --remove headwater/bump@2`.
