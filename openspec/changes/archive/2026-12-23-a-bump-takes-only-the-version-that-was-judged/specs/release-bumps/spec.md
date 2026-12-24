# Spec Delta

## RENAMED Requirements

- FROM: `### Requirement: The steps to a timber channel's head come from timber`
- TO: `### Requirement: The steps to a version on a timber channel come from timber`
- FROM: `### Requirement: The bump attests the tag of a timber channel's head`
- TO: `### Requirement: The bump attests the tag of a version its timber channel holds`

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

- **WHEN** the checkout pins sluice at 0.97.2, the parameters name sluice 0.98.0 and react 19.0.0, and the binding names sluice for timber's `stable` and names react on no channel
- **THEN** the bump asks timber about sluice alone, and asks nothing about react

### Requirement: Each dependency moves once, to the newest release the item names

The bump SHALL move each dependency once, to the newest of the item's
releases of it by the dependency's version rules, of two it cannot order
the later in the parameters, taking the dependencies in the order of
their first release in the parameters. Off a timber channel, that
release's `host-steps` SHALL stand for the dependency, since it names
each step from the pin.

#### Scenario: Two releases of sluice in one item

- **WHEN** the parameters name sluice 0.97.5, then flume 0.31.0, then sluice 0.98.0, and neither is on a channel
- **THEN** the bump moves sluice to 0.98.0 and then flume to 0.31.0, and moves sluice once

### Requirement: Each move runs in the checkout and must reach its release

The bump SHALL run each move through `/bin/sh -c` in the checkout, with
the environment it was started in. After a dependency's moves, it SHALL
read the checkout again, and the dependency's pin SHALL be its release,
neither older nor newer. A move that exits other than 0, changes no
tracked file, or leaves the pin at another version SHALL leave the
dependency not moved, its output kept in the bump's own.

#### Scenario: A move that stops short of its release

- **WHEN** the move run for acme-cli 1.3.0 exits 0 and leaves the checkout's watch list pinning acme-cli at 1.2.5
- **THEN** the bump names acme-cli as not moved, its pin 1.2.5 short of 1.3.0

#### Scenario: A move that goes past its release

- **WHEN** the move run for acme-cli 1.3.0 exits 0 and leaves the checkout's watch list pinning acme-cli at 2.0.0
- **THEN** the bump names acme-cli as not moved, its pin 2.0.0 past 1.3.0, commits nothing for it, and the watch list is as the last commit holds it

#### Scenario: A move that fails

- **WHEN** the move run for react exits 1, printing `npm ERR! network`
- **THEN** the bump names react as not moved, exited 1, and its output holds `npm ERR! network`

### Requirement: No pin goes back with a timber channel

Where a dependency on a timber channel is pinned at the version that the
bump would move to, or newer, by its version rules, the bump SHALL meet
it and move nothing, wherever the channel's head is
(`no-pin-goes-back-with-a-channel-and-a-fix-goes-out-as-a-new-version`).

#### Scenario: A channel moved back

- **WHEN** the checkout pins sluice at 0.98.0, the parameters name sluice 0.98.0, and `stable` was moved back to 0.97.5 after the capture
- **THEN** the bump says that the checkout pins sluice at 0.98.0, commits nothing and exits 4

#### Scenario: The head already pinned

- **WHEN** the checkout pins sluice at 0.98.1, the parameters name sluice 0.98.0, and `stable`'s head is 0.98.1
- **THEN** the bump says that the checkout pins sluice at 0.98.1, and exits 4

### Requirement: The steps to a version on a timber channel come from timber

For a dependency on a timber channel, the bump SHALL take the steps by
hand from timber's notes of each version of its component, newer than the
pin and no newer than the version it moves to. It SHALL take them as
`unread` where any of those notes are unread or missing, or where timber
refused a channel of the component, and SHALL read nothing of the
parameters' `host-steps`
(`an-update-lands-with-no-agent-only-where-no-release-asks-a-step-by-hand`).

#### Scenario: A step in a version between

- **WHEN** the checkout pins sluice at 0.97.2, `stable` held 0.97.5 and then 0.98.0, 0.97.5's notes name the step `Move queue.toml to sluice.toml on each host.`, 0.98.0's name none, and the parameters name sluice 0.98.0 with `host-steps` `none`
- **THEN** the bump moves sluice to 0.98.0, prints that step, and exits 3

#### Scenario: A version that stable passed over

- **WHEN** the checkout pins sluice at 0.97.2, `beta` held 0.97.5 and then 0.98.0, `stable` moved from 0.97.2 to 0.98.0, the parameters name sluice 0.98.0, and 0.97.5's notes name a step
- **THEN** the bump moves sluice to 0.98.0, prints that step, and exits 3

#### Scenario: A step the pin is past

- **WHEN** the checkout pins sluice at 0.97.5 in the same case
- **THEN** the bump moves sluice to 0.98.0, names no step, and exits 0

#### Scenario: A version that no channel held

- **WHEN** the checkout pins sluice at 0.97.2, sluice published 0.97.5, which no channel moved to, `stable` moved from 0.97.2 to 0.98.0, and 0.97.5's notes name a step
- **THEN** the bump moves sluice to 0.98.0, prints that step, and exits 3

#### Scenario: Notes read, and an empty text among them

- **WHEN** the checkout pins sluice at 0.97.2, timber gives 0.97.5's notes as an empty text and 0.98.0's as a text that names no step
- **THEN** the bump moves sluice to 0.98.0, names no step, and exits 0

#### Scenario: Notes absent

- **WHEN** the checkout pins sluice at 0.97.2, the bump moves it to 0.98.0, and timber answers 0.97.5's notes `absent`
- **THEN** the bump says that the notes of a version since the pin could not be read, and exits 3

#### Scenario: Notes timber could not render

- **WHEN** the checkout pins sluice at 0.97.2, the bump moves it to 0.98.0, and timber answers 0.97.5's notes `unreadable`
- **THEN** the bump says that the notes of a version since the pin could not be read, and exits 3

#### Scenario: Another channel that did not answer

- **WHEN** the checkout pins sluice at 0.97.2, `stable`'s head is 0.98.0, and timber refuses `beta`'s head
- **THEN** the bump moves sluice to 0.98.0, says that the notes of a version since the pin could not be read, and exits 3

#### Scenario: A step past the version named

- **WHEN** the checkout pins sluice at 0.97.2, the parameters name sluice 0.98.0, `stable`'s head is 0.98.1, and 0.98.1's notes alone name a step
- **THEN** the bump moves sluice to 0.98.0, names no step, and exits 0

### Requirement: The bump attests the tag of a version its timber channel holds

When it spells the moves of a dependency whose dependency channel is a
`[[timber]]` entry, the bump SHALL take as attested the tag that the
dependency's tag scheme spells for the version it moves to, once the
channel is known to hold that version. It SHALL attest no tag for any
other dependency (66, C.3;
`dependency-channels-are-named-in-headwater-and-checked-in-the-merge-gate`).

#### Scenario: A flake input at a tag on stable

- **WHEN** the checkout's `flake.lock` pins sluice by the input `sluice` at the ref `v0.97.2`, claimed at `flake.nix:42`, the binding names sluice for timber's `stable`, which moved to 0.97.5, and the parameters name sluice 0.97.5
- **THEN** the bump's move for sluice is `sed -i.orig -E -e '42s#([/=])v0\.97\.2([^A-Za-z0-9._@+-]|$)#\1v0.97.5\2#' flake.nix && rm flake.nix.orig && nix flake lock`

#### Scenario: A flake input at a tag on no channel

- **WHEN** the checkout's `flake.lock` pins `pkg:github/acme/cli` by the input `cli` at the ref `v1.2.3`, claimed at `flake.nix:4`, no entry names it, and the parameters name it at 1.3.0
- **THEN** the bump names cli not moved, its declaration `flake.lock#/nodes/cli` spelling no move, and asks no channel about it

#### Scenario: The closed binary on stable

- **WHEN** the checkout's `flake.lock` pins boomdrive-cloud by the archive input `boomdrive-aarch64-darwin` at the tag `boomdrive-v1.4.0`, claimed at `flake.nix:60`, the binding names boomdrive-cloud for timber's `stable` of the component `boomdrive`, which moved to 1.5.0, and the parameters name boomdrive-cloud 1.5.0
- **THEN** the bump's move for boomdrive-cloud is `sed -i.orig -E -e '60s#([/=])boomdrive-v1\.4\.0([^A-Za-z0-9._@+-]|$)#\1boomdrive-v1.5.0\2#' flake.nix && rm flake.nix.orig && nix flake lock`

#### Scenario: A third party's input beside a family tool

- **WHEN** the checkout's `flake.lock` pins flume at `v0.56.0` by the input `flume`, claimed at `flake.nix:40`, and its archive input `flume-aarch64-darwin`, claimed at `flake.nix:44`, and pins `pkg:github/acme/cli` by the input `cli` at the ref `v1.2.3`, claimed at `flake.nix:4`; the binding names `pkg:github/boomdrivedev/` for timber's `stable`, which holds flume 0.57.0; and the parameters name flume 0.57.0 and cli 1.3.0
- **THEN** the bump's moves for flume edit `flake.nix:40` and `flake.nix:44` alone, it names cli not moved, its declaration `flake.lock#/nodes/cli` spelling no move, and it asks `stable` about flume alone

## ADDED Requirements

### Requirement: On a timber channel a pin moves to the version its launch names

The bump SHALL move a dependency on a timber channel to the newest
version that the parameters name of those the channel holds, and never
past it, whatever the channel's head is. It SHALL do so alike for a bump
of one release and for one that gathered several
(`a-bump-holds-one-version-and-its-script-makes-it-again-on-a-conflict`).

#### Scenario: A major that the channel reached meanwhile

- **WHEN** the checkout pins sluice at 0.97.2, a bump that started at once names sluice 0.98.0 alone, and `stable` has moved on to 1.0.0
- **THEN** the bump moves sluice to 0.98.0, and its commit is `chore(deps): bump sluice from 0.97.2 to 0.98.0`

#### Scenario: A major that the channel reached before the daily bump

- **WHEN** the checkout pins sluice at 0.97.2, the daily bump names sluice 0.97.5 and 0.98.0, each of which `stable` held, and `stable` has moved on to 1.0.0
- **THEN** the bump moves sluice to 0.98.0, in one commit

#### Scenario: A newer minor on the channel

- **WHEN** the checkout pins sluice at 0.97.2, the parameters name sluice 0.98.0, and `stable` has moved on to 0.99.0
- **THEN** the bump moves sluice to 0.98.0

### Requirement: A version its timber channel does not hold is left out

A channel SHALL count as holding a version where it moved to it, and has
not moved since to an older one without taking it again. The bump SHALL
leave out each version named that the channel does not hold. Where that
leaves none and the pin is older, it SHALL name the dependency not moved,
saying whether the channel moved back from the version or never held it
(`dependency-channels-are-named-in-headwater-and-checked-in-the-merge-gate`).

#### Scenario: A version the channel moved back from

- **WHEN** the checkout pins sluice at 0.97.2, the parameters name sluice 0.98.0, and `stable` moved to 0.98.0 and then back to 0.97.5
- **THEN** the bump moves nothing for sluice, and names it not moved, saying that `stable` moved back from 0.98.0 to 0.97.5

#### Scenario: An older version named that the channel holds

- **WHEN** the checkout pins sluice at 0.97.2, the parameters name sluice 0.97.5 and 0.98.0, and `stable` moved to 0.97.5, to 0.98.0 and back to 0.97.5
- **THEN** the bump moves sluice to 0.97.5

#### Scenario: A version the channel took again

- **WHEN** the parameters name sluice 0.98.0, and `stable` moved to 0.98.0, back to 0.97.5, to 0.98.0 again and on to 0.99.0
- **THEN** the bump moves sluice from 0.97.2 to 0.98.0

#### Scenario: A version the channel never held

- **WHEN** the checkout pins sluice at 0.97.2, the parameters name sluice 0.98.0, which only `beta` held, and `stable`'s head is 0.97.5
- **THEN** the bump names sluice not moved, saying that `stable` never held 0.98.0 and that its head is 0.97.5

### Requirement: A pin at the version named is met with no question

The bump SHALL ask no channel about a dependency whose pin is the newest
version that the parameters name of it, or newer, and SHALL meet it.

#### Scenario: A newer version on the channel

- **WHEN** the checkout pins sluice at 0.98.0, the parameters name sluice 0.98.0, and `stable`'s head is 0.98.1
- **THEN** the bump moves nothing for sluice, says that the checkout pins 0.98.0, and exits 4

#### Scenario: timber down

- **WHEN** the checkout pins sluice at 0.98.0, the parameters name sluice 0.98.0, and nothing answers on timber's socket
- **THEN** the bump says that the checkout pins sluice at 0.98.0, and exits 4

### Requirement: A channel that cannot be asked moves nothing

Where the dependency channel of a dependency older than the version named
is not reached, the bump SHALL name the dependency not moved, with why,
and go on with the next.

#### Scenario: A timber channel that cannot be asked

- **WHEN** the checkout pins sluice at 0.97.2, the parameters name sluice 0.98.0, the binding names sluice for timber's `stable`, and nothing answers on timber's socket
- **THEN** the bump moves nothing for sluice, naming it not moved with the socket, and goes on with the next dependency

### Requirement: A dependency on a branch moves only to the branch's head

The bump SHALL move a dependency whose dependency channel is a branch
only where the parameters name the branch's head commit. Otherwise it
SHALL name the dependency not moved, with that head
(`dependency-channels-are-named-in-headwater-and-checked-in-the-merge-gate`).

#### Scenario: A branch that has moved since the capture

- **WHEN** the parameters name schemas at `1a77e0c4d2b3f6a7e8c9d0b1a2f3e4d5c6b7a8f9`, and its branch's head is now `c0ffee00c0ffee00c0ffee00c0ffee00c0ffee00`
- **THEN** the bump names schemas not moved, with that head

### Requirement: The bump says where its commit is not what its moves made

After each commit, the bump SHALL read the commit's tree back, and the
checkout's tracked files. Where the tree is not the one that its moves
made, or a tracked file holds a change, it SHALL print one line that
names the dependency and each such file, and says that a git hook of the
repository changed them. The dependency SHALL stay moved, and the exit
SHALL be the one it would be with no such line.

#### Scenario: A hook that changes a file in the commit

- **WHEN** acme-cli moves to 1.3.0, and the repository's `pre-commit` hook writes and stages `deps.txt`
- **THEN** the bump says that acme-cli's commit differs from its moves in `deps.txt`, changed by a git hook, and exits 0

#### Scenario: A hook that leaves a change behind

- **WHEN** the repository's `post-commit` hook rewrites the tracked file `README.md` and commits nothing
- **THEN** the bump names `README.md` in the same line for that dependency

#### Scenario: No hook

- **WHEN** acme-cli's commit holds what its moves made
- **THEN** the bump prints no such line

## REMOVED Requirements

### Requirement: A dependency moves only to its dependency channel's head

**Reason**: The head as the bump runs can be a version that no rule judged.
**Migration**: On a timber channel, `On a timber channel a pin moves to the version its launch names`; on a branch, `A dependency on a branch moves only to the branch's head`.

### Requirement: A pin at the release named still follows its timber channel

**Reason**: It moved a pin past the version that its launch names.
**Migration**: `A pin at the version named is met with no question`; the newer version has a capture of its own.

### Requirement: A head of no version's form is not moved to

**Reason**: The bump moves to a version that the parameters name, whose form is checked before anything runs.
**Migration**: None is needed: `Parameters out of their form are refused whole` holds.
