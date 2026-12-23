# Design

## Context

A version of a family tool reaches a repository's pin in three steps.
`headwater capture` offers it, a drive's policy matches it to a rule of
`plugins/boomdrive/rules.toml`, and the rule's kind, `headwater/bump`,
runs `headwater bump <params>` in a place of the repository.

- `release-bump` takes every patch and minor, with the window
  `0 6 * * *`. No rule tells a timber channel's version from npm's, though
  each capture states its release lookups in the fact `lookup`.
- `held::tiers` makes a tier due by its cadence, and
  `scan::report` asks only the due tiers' lookups, timber among them.
- `bump::plan` spells the move to the newest version the parameters
  name, `bump::asks` names the channels of the dependencies it would
  move, and `bump::hold_to_heads` refuses any move whose version is not
  the channel's head. A channel that moved on after the capture ends the
  bump at exit 1, with an agent.
- `bump::carry` commits each move as `chore(deps)`.
- `kinds/bump@1/kind.toml` sends every end of `move` but a pass to the
  agent stage `carry`, exit 4 among them.

The accepted claims that bind this are in the proposal. weir's policy
crate, at the revision headwater pins, already runs a launch rule with no
`repository` in each repository of the stated fact `offered_to`
(`Outcome::repositories`), and tests a list fact with `is` by whether any
of its values is the one named.

## Goals / Non-Goals

**Goals:**

- A patch or a minor from a timber channel starts its bump at once, in
  each repository that takes it, and lands the channel's head.
- A run that asks timber often costs one status request for each tool,
  and leaves the store's log as it was where nothing changed.
- No rule of when an agent is needed is weakened by a move further than
  the launch named.

**Non-Goals:**

- Any part the proposal lists as waiting on another change.
- A change of how a branch channel, a `[[git]]` entry, is scanned or
  moved. It gains only the commit's type.
- The `host-steps` fact of a timber version's capture. The bump reads
  the steps itself (D4), so nothing of the update path rests on it.
- A setting for how often timber is asked. The caller's asks are the
  only clock.

## Decisions

### D1. The rule matches the fact `lookup`

`release-channel-bump` stands third: source `release`, level `patch` or
`minor`, `{ fact = "lookup", is = "timber" }`, kind `headwater/bump`,
priority `normal`, no `repository` and no `window`. The advisory rules
stay before it, so an advisory still puts a bump at `high`. They pass by
each word a capture gives where no advisory names it: `none`, `unread`,
`known to no lookup` and `pin unknown`. The third is every timber
version's, since OSV answers for no `pkg:github` identity.

In a drive's capture, `lookup` becomes the union of the lookups of each
use the facts are stated for (`DriveRelease::stated_uses`). The other
facts stay the oldest pin's. Without the union, one repository off the
channel with an older pin would send every repository's bump to the next
morning.

Not taken: a new fact, such as `channel`. The captures already state the
lookup, so a second fact would say one thing twice. Not taken: matching
the identity by a prefix, which each drive would have to keep in step
with its bindings.

### D2. A package on a timber channel has no cadence

`Reading` answers whether a dependency is asked at each run: its
dependency channel is a `[[timber]]` entry, and the binding binds the
release lookup `timber`. Three places read it:

- `held::tiers` leaves such dependencies out of whether a tier is due
  and of its scan times, unless the tier has no other.
- `scan::report` adds them to what it asks, whatever their tier.
- `held::findings` leaves them out of a tier's `complete`.

A pin that no kept answer stands for makes no tier due either, since the
package is asked in the same run. Where the binding leaves timber out,
the dependency has its tier's cadence like any other.

Not taken: a cadence of zero for a tier of family tools. A tier can hold
other packages, and each repository would have to declare it.

### D3. An ask that changed nothing writes nothing

A run with no tier due by its cadence compares each timber answer with
the one held for the same pin, leaving out the time asked: the versions,
their facts, or the failure's words. It writes one `Scanned` event where
any differs, and none otherwise. The event names no tier, so it moves no
tier's times; the schema's `tiers` is a list that may be empty. A run that
scans a due tier writes its one event as it does today, timber's answers
among the rest.

A timber-only tier counts as due but not as scanned by its cadence, so
it writes under the same comparison. The report always gives this run's
answers, from the reading in memory. Where nothing was written its `held`
part says so, as `NO_TIER_DUE` does today, in words that name timber.

Not taken: an event at each ask. A drive that asks each minute would
write 1,440 events a day for each repository.

### D4. The bump takes the head, then spells the move

`bump::asks` runs before the plan. It names the channel of each timber
dependency the parameters name whose pin is known, and of each branch
dependency whose pin is not the version named, as today. `bump::plan`
then takes the heads:

| Timber's answer | The dependency |
|---|---|
| a head newer than the pin | moves to the head |
| a head that is the pin, or older | met |
| a head with no order against the pin | not moved |
| a head holding a character no version may hold | not moved |
| an empty channel, or not reached | met where the pin is the version named or newer, else not moved |

The version the parameters name chooses only the dependency. The move,
the attested tag, the check of the pin after the move and the commit's
subject all take the head, so one value runs through the plan. The
character check is the one `params` makes, applied to the head, since a
move is run by a shell.

The steps by hand come from the same status. The parameters' `host-steps`
end at the version named, and the capture's timber listing holds the head
alone, so neither covers a pin many versions behind. A `ChannelHeld`
gains the notes of each version that any channel of the component held.
The bump reads those newer than the pin and up to the head with
`host_steps::steps_named`, oldest first. It reads every channel of the
component since `stable` can pass over a version that `beta` held, whose
notes may name a step. Any of those notes unread, or a channel of the
component refused, makes the steps `unread`, so the bump exits 3 and an
agent looks.

Not taken: moving only to the version named, and leaving the head to the
next bump. A repository many versions behind would run one bump for each.
Not taken: asking GitHub for the notes between. It adds a lookup to a
command that asks only the channel, and timber's status holds them.

### D5. `commit` stands on the channel's entry

`TimberBinding` and `GitEntry` gain `commit`, an enum of `fix`, `feat`
and `chore`. `Config` answers the type for an identity from the entry
that gives its dependency channel, by the same closest-entry rule, else
`chore`. A flake that carries flume names flume outright with
`commit = "fix"`, and its own tools stay `chore`.

`carry` takes the type from the plan, which gains it as a field, so the
commit reads no configuration.

Not taken: a table of its own. It would need its own matching rule beside
the channel's. Not taken: any Conventional Commits type, since the three
are what the decision names, and a word outside them is likely a slip.

### D6. Exit 4 is version 2 of the kind

A lock records a kind's content by its hash, so a repository that locked
`bump@1` would be refused a changed `bump@1`. The new end goes into
`kinds/bump@2/`, beside an unchanged `bump@1`. `bump@2` is `bump@1` with
one more transition of `move`, to a final state that submits nothing, and
its `carry.md` no longer speaks of exit 4. A rule names `headwater/bump`
with no version, which is the newest the source holds.

The transition's guard, the final state's form and the way a kind that
lands allows an end with nothing submitted are flume's to name. The last
task group reads them from the specs of the flume version that holds
them. weir's kinds crate parses the kind, so the group moves headwater's
pin of weir to a revision that parses the new form where the pinned one
does not. All else in this change works without the group: exit 4
reaches `carry`, whose prompt settles it today.

### D7. Where the decisions stand

These decisions are this change's own, and stay in this design. Each
rule that binds other work is already an accepted claim, so nothing is
proposed to Boom, and no new record is written. Record 0023 says that a
move stands only where the version named is the head, so the group that
changes the bump rewrites that part of it.

## Risks / Trade-offs

- [millpond launches no work for a rule with no repository until its own
  change lands] → A drive's policy takes `release-channel-bump` once its
  millpond holds `millpond-starts-a-rules-work-in-each-repository-that-uses-the-version`.
  The pages say so, and `rules.toml` changes no drive's policy by itself.
- [A version no channel of the component held names a step, and no
  reader sees it] → `beta` takes each version by the family's policies.
  A repository with no such channel keeps this gap, which the site names.
- [timber down leaves each of its packages unread at each run] → The
  last answer is held and reported with its time, one event records the
  failure, and no other package's cadence is touched.
- [Two bumps for one tool, one for each of two versions close together] →
  The second finds the head pinned once the first lands, and exits 4. A
  bump that raced the first conflicts, which `fix` takes as today.
- [A launch by `headwater/bump` is refused where only `bump@1` is
  locked] → The last group's page says to lock `headwater/bump@2` with
  the plugin's update.

## Migration Plan

Each group lands on the bolt and works alone. A drive then takes the new
rule into its policy before `release-bump`. A repository that carries
tools to others adds `commit = "fix"` to the entries it chooses. The last
group waits for flume's version, then each lock takes
`headwater/bump@2`. Taking the rule out of the policy returns a drive to
the daily bump.
