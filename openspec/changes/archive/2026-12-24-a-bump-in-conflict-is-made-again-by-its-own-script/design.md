# Design

## Context

See proposal.md for why. What stands on 2026-12-23, at the bolt's `d6745c7f`:

- `bump::run` refuses a checkout with changes, then `carry` runs each
  dependency's moves and makes one commit of the tracked files they changed.
- The kind takes a submission that reads `failed` from `landing` to `fix`.
  It names no `conflict`, so flume leaves such a place waiting on its
  caller.
- `fix.md` already tells its agent to merge the revision that the merge
  queue's words name, and never to rebase.

### What the build needs from another repository

Checked in flume's code on 2026-12-23, at its main `2c37d9c72`.

| Need | Where it is | First published version |
|---|---|---|
| `FLUME_CONFLICT_REVISION` in a command's run, while the place's newest submission stands in conflict | flume `2c7c2df25`; `CONFLICT_REVISION_VARIABLE` in `flume-core/src/start_record.rs` | v0.65.0 |
| `stage.exit`, read by the state that runs the command, before `failed` | flume `12b4b255b`; `STAGE_EXIT` in `flume-core/src/atoms.rs` | v0.65.0 |
| A place whose files are those of the base's revision last taken in ends with nothing submitted | flume `12b4b255b`; `nothing_left` in `flume-core/src/submit.rs` | v0.65.0 |
| An exit that ends the work, read past the stage's bound | flume `f4cf5a6ba`; `flume-core/src/chart.rs` | v0.66.1 |

**v0.65.0 is the first published flume that holds both halves of the second
run**, `2c7c2df25` and `12b4b255b`. It is the release at `12b4b255b` itself,
of 2026-12-23, and v0.64.4 holds neither. The kind asks for v0.66.1, by the
change before this one, and that is the least version here too. The build waits for nothing, since each test sets the variable itself.
Boomdrive's flake names v0.62.1 at its main today, so a repository locks
the kind only once its hosts have moved on. weir's crates read the kind at the revision headwater pins, `d9d6029e`, which
has `all` and `lte`.

### What it takes from the other changes of this bolt

- From `a-bump-takes-only-the-version-that-was-judged` (`9bb9ed93`): a plan
  that gives the same version for the same parameters while the channel
  holds it, `carry`, and the read of a commit's tree after a git hook.
- From `a-bump-with-nothing-left-to-do-ends-by-itself`: `Plan::nothing_left`,
  exit 4, the kind's one package `kinds/bump@2`, and its transition from exit
  4 to `landing`. This change adds no rule of its own for them.

The branch holds both changes, from the bolt (task 1.1).

## Goals / Non-Goals

**Goals:** a conflict between bumps costs a script's run; no repair of an
agent is lost in it; a script that cannot settle a conflict leaves the
agent just what it has today.

**Non-Goals:** a trailer in a commit; a flag for the revision, since only
flume gives it; a fetch of the revision, which the host's clone holds.

## Decisions

### D1. The merge comes before the plan

`main.rs` alone reads the variable. In the `bump` command it goes in this
order: the parameters are read and refused as today; `bump::take_in` takes
the revision in; the checkout is read; then the plan and `run`. A plan made
before the merge would hold the branch's pins and not the base's.

```rust
pub enum Stopped { Refused(String), Contested(String) }
pub fn take_in(checkout: &Path, revision: &str, out: &mut dyn Write) -> Result<(), Stopped>;
```

`Refused` becomes `Ended::Refused`, exit 2: a value that is not 40 or 64
hexadecimal digits, or a checkout with changes, by the same `changed`,
or one in which a merge is under way.
`Contested` becomes the new `Ended::Contested`, exit 5. `take_in` writes
one line of what it did to `out`, so `Ended::Ran` stays as it is:

```text
took in 4f2a91c0b7de: the base's copy of flake.lock, flake.nix
```

- Not taken: a flag beside the variable. The kind's command is one list of
  words, and a word cannot be absent on a first run.

### D2. The files that the bump moved are read from its commits

A move is any ecosystem's command, so no list of ours says which files it
writes. git does. `take_in` lists the commits that descend from the merge
base of the branch's head and the revision, up to the head, merges left out,
whose subject has the bump's form, `<type>(deps): bump <name> from <pin> to
<version>`. That merge base is the base's revision last taken in, so a move
made before it came in is not read: it began from an older base's copy, and
the merge has replaced what it left. The files of these commits are the files that the bump moved.
One function writes that subject and one beside it reads it, with a test
that holds the two to each other.

All of them are taken from the base, not only those in conflict. In a flake
with two tools, git merges `flake.nix` cleanly and finds only `flake.lock`
in conflict. With the lock alone taken back, the pin is the old one while
its claim is already new, and the move's edit of the claim matches nothing.

- Not taken: the files of the dependency's declarations. They leave out
  each file that only the package manager writes.
- Not taken: only the files in conflict, for the reason above.
- Not taken: `git checkout --theirs` for all that conflicts. It drops a
  repair in a file that no move wrote.

### D3. A repair is found by content

The base's copy replaces a file whole, so a repair in the same file would
be lost in silence. For each file that the bump moved, two things must hold:

- The copy that each move's commit began from is the one that an earlier
  move left, or the one of the merge base. A move made on top of a repair
  holds the repair in its own copy, so its own copy alone proves nothing.
- The head's copy is the one that the last move left, or the one of the
  merge base.

Any other copy holds a change that no move made, and the bump exits 5. A
repair that was taken back before the next move counts for nothing. A merge
that an agent resolved to other than the base's copy counts as a change too,
since the move after it began from there.

An agent's hand move with the bump's own subject counts as a move. The bump
cannot spell that move, so it then names the dependency not moved, and
`carry` moves it again.

- Not taken: the base's copy whatever the file holds. The checks would
  often find the loss, but a step by hand that an agent carried there can
  be lost with every check passing.

### D4. Whether the branch has a change of its own is flume's to read

The bump exits for nothing left to do from its plan alone. flume then
compares the files at the head with those of the base's revision last taken
in. So an agent's repair is submitted, and a branch with none ends, however
many commits it holds. The bump makes no such comparison. The tests do,
with `git diff` between the revision and the head.

### D5. The merge

1. Where the revision is an ancestor of the head, nothing is merged.
2. The merge base, the files of D2 and the check of D3. Nothing is written
   yet. A revision that the clone does not hold, no merge base, or a file
   that the revision does not hold stops here.
3. `git merge --no-ff --no-commit <revision>`. `--no-ff` holds against a
   `merge.ff` of the user's own.
4. Where a file in conflict is not one of D2, or git began no merge, the
   bump stops.
5. `git checkout <revision> -- <the files of D2>`, which settles each one
   in the index, then the commit of D6.

After step 3, each stop runs `git merge --abort` where a merge is under way.
So the agent finds a clean checkout, and its prompt's `git merge` begins as
it does today. Paths are read with `-z`.

### D6. Each commit is made at one place

`commit(checkout, made_by, subject, body)` holds the one `git commit` of the
crate, and the read-back of the tree that the first change adds; `made_by` is
the words that the read-back's line gives for what made the tree. `carry` and
`take_in` both call it. A later change gives it the versions taken and the
tree, and both commits then carry the trailers.

The merge's subject is `chore(deps): take in 4f2a91c0b7de after a conflict`,
in the form that a check of commit messages takes, with the files taken
from the base in its body. It is always a `chore`: it moves no pin itself.
No `--no-verify`: a hook that refuses the merge makes it a stop of D5.

### D7. The kind

All of it goes into `kinds/bump@2`, the kind's one version.

```toml
[kinds.bump.regions.main.states.move]
params = { command = ["headwater", "bump", "{{params}}"], max_send_backs = 6 }
# and, before the transition on `failed`:
  { when = { ev = "stage.exit", is = 5 }, to = "fix" },

[kinds.bump.regions.main.states.landing]
final = true
transitions = [
  { when = { ev = "place.submission", is = "failed" }, to = "fix" },
  { when = { all = [
    { ev = "place.submission", is = "conflict" },
    { ev = "place.submissions", lte = 5 },
  ] }, to = "move" },
  { when = { ev = "place.submission", is = "conflict" }, to = "fix" },
]
```

The transition from exit 4 stays as the second change writes it.
The first transition whose guard holds is taken, so the order of the last
two matters.

flume counts a command's failures over the whole place, and at the bound
the place waits on a person. The first run can fail once and each of five
runs after a conflict once, so the bound is 6, and no conflict runs into it.

Five is a guard against a loop, not a cost: each conflict means that
something else merged. A repository that uses many tools can meet several in
a row. `place.submissions` counts the failed ones too, so the agent can come
sooner.

The kind is not published before the whole bolt is, so it changes under no
lock.

- Not taken: a version 3. No repository can have locked version 2 yet, and the
  kind has one version.
- Not taken: exit 5 to `carry`. Its prompt settles steps and moves, and
  `fix` holds the words for a conflict.

### D8. A step by hand after a conflict

A bump made again reads the steps from the base's pin, and exits 3 where
one is named. `carry` then runs again. An update lands with no agent only
where no version names a step
(`an-update-lands-with-no-agent-only-where-no-release-asks-a-step-by-hand`),
and the script cannot know that the first agent's work still holds. The
prompt tells the agent to count what the branch already carries.

### D9. The specs that the second change wrote

Its three requirements on the exits leave room for exit 5 and for the merge,
so none of them is modified here. The kind sends to `carry` each failure
"whose exit the statechart does not name". The bump's exits 1, 3, 4 and 0 are
said of a bump that "has taken each dependency in turn", which one that
exits 5 has not. And what a bump with nothing left to do makes no commit for
is each such dependency, so the merge stands beside it.

### D10. Where the decisions stand

The accepted claims that the proposal and the specs name bind D1, D4 and
the order of D5. D2, D3, D6, D7 and the exit 5 are this change's own, and
cheap to change. One record in `docs/adr/` holds D1 to D7. Nothing is
proposed to Boom.

### What the other changes of this bolt take from here

The change that writes the trailers takes `commit`, the one place of every
commit, and the function that reads a bump's subject, which it can replace
by its trailers.

## Risks / Trade-offs

- [A person's commit has the bump's subject, and more in the same file] →
  The base's copy replaces it. The form names a pin and a version, so it is
  rare, and the bump's output names each file that it took.
- [A run is ended in the middle of the merge] → The next run finds changes
  in the tracked files, refuses with exit 2, and an agent looks. It never
  aborts a merge that it did not begin.
- [timber does not answer at the second run] → The merge stands, the
  dependency is named not moved, and `carry` takes over, as on a first run.
- [The kind's limit is spent by failed submissions] → The conflict goes to
  `fix`, as the kind does past the limit.

## Migration Plan

Nothing in a store or a repository moves. A repository gets this with
`headwater/bump@2`, which it locks by one commit of its own once its hosts
run flume v0.66.1 or later.
