# Spec Delta

## MODIFIED Requirements

### Requirement: The command reads a parameters file and a checkout

`headwater bump <params>` SHALL read the parameters file that its one
argument names, and the checkout that `--repo` names, else the current
directory. It SHALL reach no lookup but the dependency channel of a
dependency the parameters name, and SHALL change no file outside the
checkout (66; section 9;
`dependency-channels-are-named-in-headwater-and-checked-in-the-merge-gate`).

#### Scenario: A bump in the place

- **WHEN** flume runs `headwater bump /places/bump--a/params` in a place's checkout whose `.config/headwater.toml` names no dependency channel
- **THEN** the bump reads that parameters file and the place's checkout, and asks no lookup

#### Scenario: A bump of a producer on a timber channel

- **WHEN** the parameters name sluice 0.98.0 and react 19.0.0, and the binding names sluice for timber's `stable` and names react on no channel
- **THEN** the bump asks timber for `stable`'s head of sluice alone, and asks nothing about react

### Requirement: Each dependency moves once, to the newest release the item names

The bump SHALL move each dependency once, to the newest of the item's
releases of it by the dependency's version rules, of two it cannot order
the later in the parameters, or, on a timber channel, to the channel's
head, taking the dependencies in the order of their first release in the
parameters. Off a timber channel, that release's `host-steps` SHALL
stand for the dependency, since it names each step from the pin.

#### Scenario: Two releases of sluice in one item

- **WHEN** the parameters name sluice 0.97.5, then flume 0.31.0, then sluice 0.98.0, and neither is on a channel
- **THEN** the bump moves sluice to 0.98.0 and then flume to 0.31.0, and moves sluice once

### Requirement: A release the checkout already pins is met

The bump SHALL move nothing for a dependency whose pin in the checkout is
the release it would move to or newer than it, by the dependency's
version rules, and SHALL say that the checkout pins it.

#### Scenario: sluice moved already

- **WHEN** the checkout pins sluice at 0.98.0, sluice is on no channel, and the parameters name sluice 0.97.5
- **THEN** the bump moves nothing for sluice, and says that the checkout pins sluice at 0.98.0

### Requirement: Each moved dependency is one commit

The bump SHALL commit each dependency that reached its release as one
commit of the tracked files the moves changed, and of no untracked file,
its subject `<type>(deps): bump <name> from <pin> to <version>`, the type
the one its dependency channel's entry gives, else `chore`. A dependency
not moved SHALL have the tracked files its moves changed restored to the
last commit, so the next dependency's commit holds its own move alone.

#### Scenario: A move that reaches its release

- **WHEN** the checkout's watch list pins acme-cli at 1.2.0, and the move run for acme-cli 1.3.0 rewrites that pin to 1.3.0 and writes the untracked file `cache/acme`
- **THEN** the bump commits the watch list alone, its subject `chore(deps): bump acme-cli from 1.2.0 to 1.3.0`, and the tracked files hold no change

#### Scenario: A failed move leaves no change behind

- **WHEN** the move run for acme-cli edits the watch list and exits 1, and a later move for zod reaches its release
- **THEN** the watch list is as the last commit holds it, and zod's commit holds zod's change alone

#### Scenario: An entry that gives the type

- **WHEN** the `[[timber]]` entry that names flume holds `commit = "fix"`, and flume moves from 0.56.0 to 0.57.0
- **THEN** the commit's subject is `fix(deps): bump flume from 0.56.0 to 0.57.0`

### Requirement: The steps by hand of each moved dependency are named

For each dependency that it moved, the bump SHALL print each step by hand
since its pin, naming the dependency and the release it moved to, and
where those are `unread`, SHALL say that the notes of a release since the
pin could not be read
(`an-update-lands-with-no-agent-only-where-no-release-asks-a-step-by-hand`).

#### Scenario: A step named since the pin

- **WHEN** sluice moves to 0.98.0, whose `host-steps` is `["Move queue.toml to sluice.toml on each host."]`
- **THEN** the bump prints that step, naming sluice and 0.98.0

#### Scenario: A capture with no host-steps

- **WHEN** react moves to 19.0.0, and its parameters carry no `host-steps`
- **THEN** the bump says that the notes of a release since react's pin could not be read

### Requirement: The exit says how the bump ended

The bump SHALL exit 2 where it refused, else 1 where a dependency was not
moved, else 3 where a moved dependency's steps by hand are not `none`,
else 4 where it moved nothing, every dependency met, else 0. Its last
line SHALL count the dependencies moved, met and not moved, and those
with a step by hand.

#### Scenario: Moved with no step by hand

- **WHEN** react and zod each reach their release, and each `host-steps` is `none`
- **THEN** the bump exits 0, with two commits

#### Scenario: Moved with a step to weigh

- **WHEN** sluice reaches 0.98.0, whose `host-steps` names one step
- **THEN** the bump exits 3, with sluice's commit

#### Scenario: Moved beside a dependency not moved

- **WHEN** react reaches its release, and left-pad is declared nowhere
- **THEN** the bump exits 1, with react's commit, and its last line counts one moved, none met and one not moved

#### Scenario: Nothing left to move

- **WHEN** the checkout already pins every release that the bump would move to
- **THEN** the bump exits 4, and commits nothing

### Requirement: A dependency moves only to its dependency channel's head

The bump SHALL move a dependency that has a dependency channel only to
the head it asks that channel for: on a timber channel, whichever
release the parameters name, and on a branch, only where the parameters
name the head commit. Otherwise it SHALL name the dependency not moved,
with the head or why the channel was not reached
(`dependency-channels-are-named-in-headwater-and-checked-in-the-merge-gate`).

#### Scenario: The head of stable

- **WHEN** the parameters name sluice 0.98.0, the binding names sluice for timber's `stable`, and `stable`'s head is 0.98.0
- **THEN** the bump moves sluice to 0.98.0

#### Scenario: A channel that has moved since the capture

- **WHEN** the checkout pins sluice at 0.97.2, the parameters name sluice 0.98.0, and `stable`'s head is now 0.98.1
- **THEN** the bump moves sluice to 0.98.1, and its commit is `chore(deps): bump sluice from 0.97.2 to 0.98.1`

#### Scenario: A channel that cannot be asked

- **WHEN** the checkout pins sluice at 0.97.2, the parameters name sluice 0.98.0, the binding names sluice for timber's `stable`, and nothing answers at timber's address
- **THEN** the bump moves nothing for sluice, naming it not moved with the address, and goes on with the next dependency

#### Scenario: A release the checkout already pins

- **WHEN** the checkout pins sluice at 0.98.0, the parameters name sluice 0.98.0, and `stable`'s head is 0.98.0
- **THEN** the bump says that the checkout pins sluice at 0.98.0, and moves nothing for sluice

#### Scenario: A branch that has moved since the capture

- **WHEN** the parameters name schemas at `1a77e0c4d2b3f6a7e8c9d0b1a2f3e4d5c6b7a8f9`, and its branch's head is now `c0ffee00c0ffee00c0ffee00c0ffee00c0ffee00`
- **THEN** the bump names schemas not moved, with that head

## ADDED Requirements

### Requirement: No pin goes back with a timber channel

Where a timber channel's head is a dependency's pin or older, by its
version rules, the bump SHALL meet it and move nothing, whichever
release the parameters name
(`no-pin-goes-back-with-a-channel-and-a-fix-goes-out-as-a-new-version`).

#### Scenario: A channel moved back

- **WHEN** the checkout pins sluice at 0.98.0, the parameters name sluice 0.98.1, and `stable` was moved back to 0.97.5 after the capture
- **THEN** the bump says that the checkout pins sluice at 0.98.0, commits nothing and exits 4

#### Scenario: The head already pinned

- **WHEN** the checkout pins sluice at 0.98.1, the parameters name sluice 0.98.0, and `stable`'s head is 0.98.1
- **THEN** the bump says that the checkout pins sluice at 0.98.1, and exits 4

### Requirement: A pin at the release named still follows its timber channel

The bump SHALL ask a timber channel's head for each dependency the
parameters name whose pin it knows, one already at the release named
among them, and move that one where the head is newer. Where the channel
is not reached, it SHALL meet a dependency already at the release named.

#### Scenario: The head is newer still

- **WHEN** the checkout pins sluice at 0.98.0, the parameters name sluice 0.98.0, and `stable`'s head is 0.98.1
- **THEN** the bump moves sluice to 0.98.1

#### Scenario: timber down

- **WHEN** the checkout pins sluice at 0.98.0, the parameters name sluice 0.98.0, and nothing answers at timber's address
- **THEN** the bump says that the checkout pins sluice at 0.98.0, and exits 4

### Requirement: The steps to a timber channel's head come from timber

For a dependency on a timber channel, the bump SHALL take the steps by
hand from the notes of each version, newer than the pin and no newer than
the head, that any timber channel of its component held. It SHALL take
them as `unread` where any of those notes are unread, and SHALL read
nothing of the parameters' `host-steps`
(`an-update-lands-with-no-agent-only-where-no-release-asks-a-step-by-hand`).

#### Scenario: A step in a version between

- **WHEN** the checkout pins sluice at 0.97.2, `stable` held 0.97.5 and then 0.98.0, 0.97.5's notes name the step `Move queue.toml to sluice.toml on each host.`, 0.98.0's name none, and the parameters name sluice 0.98.0 with `host-steps` `none`
- **THEN** the bump moves sluice to 0.98.0, prints that step, and exits 3

#### Scenario: A version that stable passed over

- **WHEN** the checkout pins sluice at 0.97.2, `beta` held 0.97.5 and then 0.98.0, `stable` was promoted from 0.97.2 to 0.98.0, and 0.97.5's notes name a step
- **THEN** the bump moves sluice to 0.98.0, prints that step, and exits 3

#### Scenario: Notes timber could not render

- **WHEN** the checkout pins sluice at 0.97.2, `stable`'s head is 0.98.0, and timber's status refuses the notes of 0.97.5, which `stable` held
- **THEN** the bump moves sluice to 0.98.0, says that the notes of a version since the pin could not be read, and exits 3

#### Scenario: Another channel that did not answer

- **WHEN** the checkout pins sluice at 0.97.2, `stable`'s head is 0.98.0, and timber's status refuses `beta`'s chain
- **THEN** the bump moves sluice to 0.98.0, says that the notes of a version since the pin could not be read, and exits 3

#### Scenario: A step the pin is past

- **WHEN** the checkout pins sluice at 0.97.5 in the same case
- **THEN** the bump moves sluice to 0.98.0, names no step, and exits 0

### Requirement: A head of no version's form is not moved to

The bump SHALL move nothing to a timber head whose version holds a
character that a parameter's `version` may not hold, and SHALL name the
dependency not moved, since a move is text that a shell reads.

#### Scenario: A head that holds a shell's words

- **WHEN** `stable`'s head of sluice reads `0.98.0;touch pwned`
- **THEN** the bump names sluice not moved, naming that head, and runs no move
