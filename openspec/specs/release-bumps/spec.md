# release-bumps Specification

## Purpose
`headwater bump`, the one script of the Boomdrive plugin's kind
`headwater/bump`: it moves each dependency that a launch's parameters
name to its release, in any ecosystem headwater reads, commits each move,
and says by its exit whether the place may land with no agent
(`headwaters-plugin-carries-the-whole-update-path-as-one-package`;
`an-update-lands-with-no-agent-only-where-no-release-asks-a-step-by-hand`).

## Requirements

### Requirement: The command reads a parameters file and a checkout

`headwater bump <params>` SHALL read the parameters file that its one
argument names, and the checkout that `--repo` names, else the current
directory. It SHALL reach no lookup but the dependency channel of a
dependency the parameters name and the files that its move would name, and
SHALL change no file outside the
checkout (66; section 9;
`dependency-channels-are-named-in-headwater-and-checked-in-the-merge-gate`).

#### Scenario: A bump in the place

- **WHEN** flume runs `headwater bump /places/bump--a/params` in a place's checkout whose `.config/headwater.toml` names no dependency channel
- **THEN** the bump reads that parameters file and the place's checkout, and asks no lookup

#### Scenario: A bump of a producer on a timber channel

- **WHEN** the checkout pins sluice at 0.97.2, the parameters name sluice 0.98.0 and react 19.0.0, and the binding names sluice for timber's `stable` and names react on no channel
- **THEN** the bump asks timber about sluice alone, and asks nothing about react

### Requirement: The parameters are one fact object per release

The parameters SHALL be a JSON list of at least one object, one for each
release of the item, each holding `identity`, a Package URL headwater
reads, and `version`, text of ASCII letters, digits, `.`, `+`, `-`, `_`
and `~` alone. `host-steps` SHALL be `none`, `unread`, a list of texts,
or one text other than those two, which is one step, as weir spells a
fact of one value as the value; it SHALL be read as `unread` where
absent. Every other fact but `folder` SHALL be read as nothing.

#### Scenario: Two releases and the facts the bump reads

- **WHEN** the parameters are `[{"identity": "pkg:npm/react", "version": "19.0.0", "level": "major", "host-steps": "none"}, {"identity": "pkg:github/boomdrivedev/sluice", "version": "0.98.0"}]`
- **THEN** the bump reads react at 19.0.0 with no step by hand, and sluice at 0.98.0 with its notes unread

#### Scenario: One step, spelled as the value

- **WHEN** the parameters are `[{"identity": "pkg:github/boomdrivedev/sluice", "version": "0.98.0", "host-steps": "Move queue.toml to sluice.toml on each host."}]`
- **THEN** the bump reads sluice at 0.98.0 with that one step by hand

### Requirement: Parameters out of their form are refused whole

The bump SHALL refuse parameters out of their form before it runs or
commits anything, exiting 2 and naming the field by its place in the
list, as `params[1].version`, and why. One test SHALL read a table of
the cases, one for each kind of refusal, each answer compared whole
(`wrong-input-is-one-table-of-cases-for-each-input`).

#### Scenario: Each kind of refusal

- **WHEN** the parameters are, in turn, not JSON; a JSON object; an empty list; a list holding a number; an object with no `identity`; an `identity` of `react`; an object with no `version`; a `version` of `1.0.0;rm -rf ~`; and a `host-steps` of `3`
- **THEN** each run exits 2, names its field and why, runs no move and commits nothing

### Requirement: A checkout that holds changes is refused

The bump SHALL refuse a checkout whose tracked files hold changes that
its commit does not, exiting 2 and naming them, before it runs or commits
anything, so each commit it makes holds its own move alone.

#### Scenario: An edited manifest

- **WHEN** the checkout's `package.json` holds an edit that is not committed
- **THEN** the bump exits 2 naming `package.json`, and runs no move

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

### Requirement: The bump spells each move from the checkout

The bump SHALL run, for a dependency's release, the moves that each of
its declarations in the checkout spells, each once, as the release's
capture spells them against that checkout. A flake's inputs at a tag SHALL
have one move together. It SHALL run no text that the
parameters carry, its `move` among them (66;
`headwaters-plugin-carries-the-whole-update-path-as-one-package`).

#### Scenario: A move spelled from the checkout

- **WHEN** the checkout declares `react` at `^18.2.0`, pinned at `18.3.1`, and the parameters name react `19.0.0` with the `move` `touch pwned`
- **THEN** the bump's move for react is `npm install react@19.0.0`, and no move it runs is `touch pwned`

### Requirement: A release the checkout already pins is met

The bump SHALL move nothing for a dependency whose pin in the checkout is
the release it would move to or newer than it, by the dependency's
version rules, and SHALL say that the checkout pins it. The one exception
is a dependency on a timber channel that never held another version named,
one that the pin has not reached: the bump SHALL name it not moved.

#### Scenario: sluice moved already

- **WHEN** the checkout pins sluice at 0.98.0, sluice is on no channel, and the parameters name sluice 0.97.5
- **THEN** the bump moves nothing for sluice, and says that the checkout pins sluice at 0.98.0

### Requirement: A dependency the bump cannot move is named

The bump SHALL move nothing for a dependency that the checkout declares
nowhere, whose pin is unknown, whose release its version rules cannot
order against its pin, or whose declarations spell no move, and SHALL
name it and why. It SHALL go on with the next dependency.

#### Scenario: A dependency gone, and one with no move

- **WHEN** the parameters name `pkg:npm/left-pad` 1.3.0, which the checkout declares nowhere, then a GitHub Action whose declaration spells no move, then react 19.0.0
- **THEN** the bump names left-pad as declared nowhere and the Action as spelling no move, and moves react

#### Scenario: A release the rules cannot order

- **WHEN** the checkout pins a dependency at `main-2026`, and the parameters name its release `stable`, which its version rules cannot order against the pin
- **THEN** the bump names the dependency as not moved, its release not ordered against its pin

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

The bump SHALL exit 2 where it refused. Once it has taken each dependency
in turn, it SHALL exit 1 where one that still has something to do was not
moved, else 3 where a moved dependency's steps by hand are not `none`,
else 4 where it moved nothing, since no dependency has anything left to do,
else 0. Its last line SHALL count the dependencies moved, met and not
moved, and those with a step by hand.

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

#### Scenario: Moved beside a dependency with nothing left to do

- **WHEN** react reaches its release, whose `host-steps` is `none`, and `stable` moved back from the one version of forge that the parameters name
- **THEN** the bump exits 0, with react's commit, and its last line counts one moved and one not moved

#### Scenario: Nothing left to do beside a dependency not moved

- **WHEN** the checkout pins sluice at the version named, and left-pad is declared nowhere
- **THEN** the bump exits 1

### Requirement: A dependency on a branch is met or moved by its commit

The bump SHALL read a dependency whose dependency channel is a branch
at the commit its locks record. It SHALL meet one pinned at the release
the parameters name, and otherwise run the moves its declarations spell
to that commit, once its channel's head is that release
(`dependency-channels-are-named-in-headwater-and-checked-in-the-merge-gate`).

#### Scenario: The schema sets moved to stable's head

- **WHEN** the parameters name `pkg:github/boomdrivedev/schemas` at `1a77e0c4d2b3f6a7e8c9d0b1a2f3e4d5c6b7a8f9`, the binding names schemas for the branch `stable`, whose head is that commit, and `devenv.yaml:15` names schemas at `3713d3138a934704e357f70c646e2c693f96c8ba`
- **THEN** the bump runs the move `sed -i.orig -E -e '15s#([/=])3713d3138a934704e357f70c646e2c693f96c8ba([^A-Za-z0-9._@+-]|$)#\11a77e0c4d2b3f6a7e8c9d0b1a2f3e4d5c6b7a8f9\2#' devenv.yaml && rm devenv.yaml.orig && devenv update schemas`, and commits `chore(deps): bump schemas from 3713d3138a934704e357f70c646e2c693f96c8ba to 1a77e0c4d2b3f6a7e8c9d0b1a2f3e4d5c6b7a8f9`

#### Scenario: The schema sets already at the head

- **WHEN** `devenv.lock` locks schemas at `1a77e0c4d2b3f6a7e8c9d0b1a2f3e4d5c6b7a8f9`, and the parameters name schemas at that commit
- **THEN** the bump says that the checkout pins schemas at `1a77e0c4d2b3f6a7e8c9d0b1a2f3e4d5c6b7a8f9`, and asks no channel about schemas

### Requirement: Each lock of a moved dependency on a branch records its release

After the moves of a dependency on a branch, every declaration's lock
SHALL record the release the parameters name; otherwise the bump SHALL
name the dependency not moved, with the commit its locks record, and
restore its tracked files.

#### Scenario: A branch that moved during the bump

- **WHEN** schemas names the branch `stable` in `flake.nix`, the parameters name `stable`'s head `1a77e0c4d2b3f6a7e8c9d0b1a2f3e4d5c6b7a8f9`, and `nix flake update schemas` locks `c0ffee00c0ffee00c0ffee00c0ffee00c0ffee00`, a later head
- **THEN** the bump names schemas not moved, its lock recording `c0ffee00c0ffee00c0ffee00c0ffee00c0ffee00` and not `1a77e0c4d2b3f6a7e8c9d0b1a2f3e4d5c6b7a8f9`, and `flake.lock` is as the last commit holds it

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

### Requirement: A tool's source and its archives move together

The bump SHALL move a tool's input on GitHub and each of its archive
inputs by one command, which locks them in one run of `nix flake lock`,
and SHALL commit them as one commit only where the tool's pin, the oldest of
theirs, is then the release; otherwise it SHALL name the tool not moved
and restore its tracked files
(`the-flakes-set-is-each-tool-at-a-release-tag`).

#### Scenario: flume to stable's head

- **WHEN** the checkout's `flake.lock` pins flume at `v0.56.0` by the input `flume`, claimed at `flake.nix:40`, and by its archive inputs `flume-aarch64-darwin`, `flume-aarch64-linux` and `flume-x86_64-linux`, claimed at `flake.nix:44`, `flake.nix:48` and `flake.nix:52`; the binding names flume for timber's `stable`, whose head is 0.57.0; and the parameters name flume 0.57.0
- **THEN** the bump's move for flume is one command, `sed -i.orig -E -e '40s#([/=])v0\.56\.0([^A-Za-z0-9._@+-]|$)#\1v0.57.0\2#' -e '44s#([/=])v0\.56\.0([^A-Za-z0-9._@+-]|$)#\1v0.57.0\2#' -e '48s#([/=])v0\.56\.0([^A-Za-z0-9._@+-]|$)#\1v0.57.0\2#' -e '52s#([/=])v0\.56\.0([^A-Za-z0-9._@+-]|$)#\1v0.57.0\2#' flake.nix && rm flake.nix.orig && nix flake lock`

#### Scenario: Every input reaches the release

- **WHEN** flume's moves leave `flake.lock` recording `flume` at the ref `v0.57.0` and each archive input's address at the tag `v0.57.0`
- **THEN** the bump commits `flake.nix` and `flake.lock` as one commit, `chore(deps): bump flume from 0.56.0 to 0.57.0`

#### Scenario: An archive left behind

- **WHEN** flume's moves leave `flake.lock` recording `flume` and two archive inputs at `v0.57.0`, and the address of `flume-aarch64-linux` at the tag `v0.56.0`
- **THEN** the bump names flume not moved, its pin 0.56.0 short of 0.57.0, and `flake.nix` and `flake.lock` are as the last commit holds them

### Requirement: No pin goes back with a timber channel

Where a dependency on a timber channel is pinned at the version that the
bump would move to, or newer, by its version rules, the bump SHALL meet
it and move nothing, wherever the channel's head is
(`no-pin-goes-back-with-a-channel-and-a-fix-goes-out-as-a-new-version`).
The one exception is where the parameters also name a version that the pin
has not reached and the channel never held: the bump SHALL still move
nothing, and SHALL name the dependency not moved.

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
leaves none newer than the pin, it SHALL name as not moved a dependency
with a version named that the channel never held and that is not known to
be the pin or older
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

#### Scenario: A version never held beside one in place

- **WHEN** the checkout pins forge at 1.4.0, the parameters name forge 1.4.0, which is `stable`'s head, and 1.5.0, which `stable` never held
- **THEN** the bump names forge not moved, saying that `stable` never held 1.5.0 and that its head is 1.4.0, and exits 1

#### Scenario: A version left beside one in place

- **WHEN** the checkout pins forge at 1.4.0, the parameters name forge 1.4.0 and 1.5.0, and `stable` moved to 1.4.0, to 1.5.0 and back to 1.4.0
- **THEN** the bump says that the checkout pins forge at 1.4.0, and exits 4

#### Scenario: A version never held that has no order with the pin

- **WHEN** the checkout pins forge at 1.4.0, the parameters name forge 1.4.0, which is `stable`'s head, and then `nightly`, which `stable` never held
- **THEN** the bump names forge not moved, saying that `stable` never held `nightly`, and exits 1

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

### Requirement: A version its channel moved back from leaves nothing to do

A dependency on a timber channel SHALL have nothing left to do where the
channel moved back from each version named that is newer than its pin, and
has not taken one of them again. The bump SHALL read that from the
channel's moves, wherever its head is now
(`a-bump-holds-one-version-and-its-script-makes-it-again-on-a-conflict`).

#### Scenario: The channel is at the older version

- **WHEN** the checkout pins forge at 1.3.0, the parameters name forge 1.5.0, and `stable` moved to 1.5.0 and then back to 1.4.0
- **THEN** the bump moves nothing, says that `stable` moved back from 1.5.0 to 1.4.0, and exits 4

#### Scenario: The channel has moved on since

- **WHEN** the same `stable` then moved on to 1.5.1
- **THEN** the bump moves nothing, says that `stable` moved back from 1.5.0 and is now at 1.5.1, and exits 4

#### Scenario: Taken again

- **WHEN** the same `stable` took 1.5.0 again after 1.4.0
- **THEN** the bump moves forge to 1.5.0

#### Scenario: A version that the channel never held

- **WHEN** the checkout pins forge at 1.3.0, the parameters name forge 1.5.0, and `stable` only ever moved to 1.4.0
- **THEN** the bump names forge not moved, and exits 1

#### Scenario: One version left and one never held

- **WHEN** the checkout pins forge at 1.3.0, the parameters name forge 1.4.5, which `stable` never held, and 1.5.0, which it moved back from
- **THEN** the bump names forge not moved, and exits 1

#### Scenario: A channel that cannot be asked

- **WHEN** the checkout pins forge at 1.3.0, the parameters name forge 1.5.0, and timber does not answer
- **THEN** the bump names forge not moved, with why, and exits 1

### Requirement: A branch that moved on leaves nothing to do

A dependency on a branch SHALL have nothing left to do where the branch's
head is a commit that the parameters do not name, since that head has a
capture of its own. The bump SHALL leave its pin where it is
(`a-bump-holds-one-version-and-its-script-makes-it-again-on-a-conflict`).

#### Scenario: A late bump

- **WHEN** `devenv.lock` locks schemas at `c0ffee00c0ffee00c0ffee00c0ffee00c0ffee00`, the head of its branch `stable`, and the parameters name schemas at the older `1a77e0c4d2b3f6a7e8c9d0b1a2f3e4d5c6b7a8f9`
- **THEN** the bump moves nothing, says that branch `stable` is at `c0ffee00c0ffee00c0ffee00c0ffee00c0ffee00` now, and exits 4

#### Scenario: A pin behind both commits

- **WHEN** `devenv.lock` locks schemas at `3713d3138a934704e357f70c646e2c693f96c8ba` in the same case
- **THEN** the bump moves nothing, says the same, and exits 4

#### Scenario: The head named, and not last

- **WHEN** the parameters name schemas at `c0ffee00c0ffee00c0ffee00c0ffee00c0ffee00`, the head of `stable`, and then at `1a77e0c4d2b3f6a7e8c9d0b1a2f3e4d5c6b7a8f9`
- **THEN** the bump names schemas not moved, with that head, and exits 1

#### Scenario: A branch that cannot be asked

- **WHEN** the branch of schemas cannot be reached, and its pin is not the commit named
- **THEN** the bump names schemas not moved, with why, and exits 1

### Requirement: A bump with nothing left to do says why

For each dependency that it moves nothing for, the bump SHALL print one
line that says which case holds: the version that the checkout pins, the
version that the channel moved back from, the commit that the branch is
at, or the file that is not there yet. Where it exits 4, it SHALL also print, before the count, that
nothing is left to do. For such a dependency it SHALL run no move and make
no commit.

#### Scenario: The version is in place

- **WHEN** the checkout pins forge at 1.5.1, and the parameters name forge 1.5.0 alone
- **THEN** the bump prints `met pkg:github/acme/forge: the checkout pins 1.5.1`, then the line that nothing is left to do, then the count, and exits 4

#### Scenario: A repair is kept

- **WHEN** the checkout's branch holds a commit that repairs `src/app.ts`, its lock pins forge at 1.5.0, and the parameters name forge 1.5.0
- **THEN** the bump exits 4, the commit with the repair stays on the branch, and `src/app.ts` still differs from the base's

### Requirement: The bump takes in the revision that its change conflicts with

Where `FLUME_CONFLICT_REVISION` names a revision, the bump SHALL merge it
into the checkout's branch, and commit the merge, before it reads the
checkout or asks a channel. It SHALL merge nothing where the branch holds
the revision already, or where the variable is absent. It SHALL refuse a
value that is no full commit id, and a checkout in which a merge is under
way, exiting 2
(`a-bump-holds-one-version-and-its-script-makes-it-again-on-a-conflict`).

#### Scenario: Two tools in one lock file

- **WHEN** a bump moved forge from 1.4.0 to 1.5.0 in `flake.nix` and `flake.lock`, the base took anvil 2.1.0 in the same two files, git merges `flake.nix` cleanly and finds `flake.lock` in conflict, and the bump runs with the base's revision
- **THEN** it commits a merge whose parents are the branch's head and that revision, then forge's move from 1.4.0 to 1.5.0 as one commit, both files pin forge 1.5.0 and anvil 2.1.0, and it exits 0

#### Scenario: A first run

- **WHEN** the bump runs with no `FLUME_CONFLICT_REVISION`
- **THEN** it merges nothing, and its commits, output and exit are those of a bump that knows no such variable

#### Scenario: A revision taken in already

- **WHEN** the bump runs a second time with the same revision
- **THEN** it makes no second merge, and goes on from the branch's head

#### Scenario: A value of another form

- **WHEN** `FLUME_CONFLICT_REVISION` is `--abort`, empty, or `main`
- **THEN** the bump exits 2, naming the variable, and changes nothing

#### Scenario: A merge under way

- **WHEN** the bump runs with the base's revision in a checkout where someone's merge waits for its commit, with no tracked file changed
- **THEN** the bump exits 2, and that merge is still under way

### Requirement: The merge holds the base's copy of each file that the bump moved

In that merge, the bump SHALL take the base's copy, whole, of each file
that a move's commit on the branch changed, whether or not git finds the
file in conflict. Every other file SHALL be as git merges it. A move's
commit is one since the base's revision that the branch last took in, with
a subject of the form that the bump writes.

#### Scenario: A file that merges cleanly

- **WHEN** the bump moved forge in `flake.nix` and `flake.lock`, and only `flake.lock` is in conflict
- **THEN** the merge's copies of both files are the base's own, so forge's pin and its claim are again at 1.4.0 when the bump plans its move

#### Scenario: A carried step in a file of its own

- **WHEN** an agent's commit on the branch changed `hosts.toml` alone, the base did not, and `flake.lock` is in conflict
- **THEN** the merge holds the agent's `hosts.toml`

### Requirement: A conflict that is not the bump's own is left to an agent

The bump SHALL exit 5 where a file that no move changed is in conflict,
where a file that a move changed now holds another change, where the
revision holds no such file, or where git cannot merge it. It SHALL name
each file and why, plan no move, and leave the branch and the tracked files
as they were. No other end SHALL exit 5.

#### Scenario: Another file in conflict

- **WHEN** an agent's commit on the branch changed `src/app.rs`, and the base changed the same line
- **THEN** the bump names `src/app.rs`, exits 5, and the branch's head, the tracked files and the absence of a merge under way are as before it ran

#### Scenario: A repair in a file that the bump moved

- **WHEN** the bump moved forge in `flake.nix`, an agent then changed another line of `flake.nix`, and `flake.lock` is in conflict
- **THEN** the bump names `flake.nix` as holding a change that no move made, and exits 5

#### Scenario: A file that the base removed

- **WHEN** the bump moved forge in `tools.toml`, and the base removed that file
- **THEN** the bump names `tools.toml`, and exits 5

#### Scenario: A revision that the clone does not hold

- **WHEN** the revision is a full commit id that the checkout's repository does not hold
- **THEN** the bump says so with git's words, and exits 5

### Requirement: A change that no move made is found by each copy that a move began from

The bump SHALL count a file that a move changed as holding another change
where the copy that a move's commit began from is neither one that an
earlier move's commit left nor that of the base's revision last taken in.
It SHALL count it so too where the branch's head holds neither the copy that
the last move's commit left nor that revision's.

#### Scenario: A repair under a later move

- **WHEN** an agent merged the base's revision, kept its own repair of `flake.nix` in that merge, and moved forge again on top of it, and the bump then runs with a later revision of the base
- **THEN** the bump names `flake.nix` as holding a change that no move made, exits 5, and the branch's head and the tracked files are as before it ran

#### Scenario: Made again twice with no repair

- **WHEN** a bump was made again on one revision of the base, no commit but its moves and its merge is on the branch, and it runs with a later revision
- **THEN** it takes that revision in, and does not exit 5

### Requirement: A bump made again moves to the version its launch names

After it took in a revision, the bump SHALL plan and move each dependency
as a first run does, by the parameters of its launch and the pins of the
merged checkout. It SHALL move none past the newest version that they name,
whatever its channel's head is
(`a-bump-holds-one-version-and-its-script-makes-it-again-on-a-conflict`).

#### Scenario: The channel moved on meanwhile

- **WHEN** the launch names forge 1.5.0, the base pins forge at 1.4.0 after the merge, and `stable` holds 1.5.0 and has moved on to 1.6.0
- **THEN** the bump moves forge to 1.5.0

#### Scenario: One of two tools merged first

- **WHEN** the launch names forge 1.5.0 and anvil 2.1.0, another bump moved forge to 1.5.0 and merged first, and the bump, whose branch holds both its moves, runs with the base's revision
- **THEN** forge is met, the bump's one new move is anvil's to 2.1.0, and it exits 0, so the place is submitted

#### Scenario: The older version merged first

- **WHEN** the launch names forge 1.5.0, and the base took forge 1.4.1 from another bump
- **THEN** the bump's second commit on the branch is `chore(deps): bump forge from 1.4.1 to 1.5.0`

### Requirement: A bump made again can find nothing left to do

Where the merged checkout leaves nothing to move, the bump SHALL keep the
merge that it committed, and exit with its code for nothing left to do.
Where the branch held no change but the moves, its files SHALL then be
those of the revision taken in
(`a-bump-holds-one-version-and-its-script-makes-it-again-on-a-conflict`).

#### Scenario: Two quick versions of one tool, the second merged first

- **WHEN** forge 1.4.1 and 1.5.0 each started a bump from 1.4.0, the bump to 1.5.0 merged first, and the bump to 1.4.1 runs again on its branch, which holds its older commit, with the base's revision
- **THEN** it commits the merge, moves nothing, exits with the code for nothing left to do, and `git diff` between that revision and the branch's head is empty

#### Scenario: An agent's repair still in the files

- **WHEN** the same bump's branch also holds an agent's change of `src/app.rs`, which the base did not touch
- **THEN** it exits with the same code, and the branch's head differs from that revision in `src/app.rs` alone

### Requirement: The bump never moves work that is committed

The bump SHALL rebase nothing and rewrite no commit. Each commit that the
branch held before a run SHALL be an ancestor of the branch's head after
it (`flume-never-keeps-a-place-current-with-its-base`).

#### Scenario: Made again twice

- **WHEN** a bump conflicts, is made again, and conflicts again with a later revision of the base
- **THEN** after the third run the branch's head descends from each move's commit, from both merges and from both revisions

### Requirement: A bump with a binding it cannot read is refused

Where `.config/headwater.toml` is refused, or cannot be read as text, the
bump SHALL be refused: it SHALL exit 2 with the file in its words, and the
table and the key where they are what is refused, as `headwater check` gives
them, move nothing, commit no move and ask no channel. The bump SHALL read the
file after it has taken in a revision that its change conflicts with.

#### Scenario: A cadence under the least

- **WHEN** `.config/headwater.toml` holds a `[[timber]]` entry for forge and, under `[tiers.favorites]`, `cadence = "30m"`, and the parameters name forge 1.5.0
- **THEN** the bump prints `` refused .config/headwater.toml: [tiers.favorites] cadence: `30m` is under the least time, `1h`: write `1h` or more ``, exits 2, asks timber nothing and changes no file

### Requirement: A binding is missing only where nothing stands at its path

The bump SHALL take `.config/headwater.toml` for missing only where nothing
stands at its path. A link to nothing there, or at `.config`, SHALL be a file
that cannot be read, which refuses the bump.

#### Scenario: A link to nothing

- **WHEN** `.config` is a link to a folder that is not there
- **THEN** the bump exits 2, says that `.config` is a link to nothing, and moves nothing

#### Scenario: No binding

- **WHEN** the checkout holds no `.config/headwater.toml`
- **THEN** the bump goes on, with no dependency on a channel

### Requirement: A dependency with an unread declaration of its own is not moved

Where the reading of the checkout gives a declaration as unread, and it may be
one of a dependency that the parameters name, the bump SHALL name that
dependency not moved, with the declaration's place and the reason in its line,
and exit 1, whatever its other pins say, and SHALL ask no channel about it.
Every other dependency SHALL go on.

#### Scenario: A file that does not parse

- **WHEN** the watch list pins forge at 1.4.0, `mise.toml` does not parse, and the parameters name forge 1.5.0
- **THEN** the bump names forge not moved, says that `mise.toml` may declare it and why it is unread, and exits 1

#### Scenario: One dependency of a bump

- **WHEN** one file declares `react` at 18.2.0, a `package.json` declares it at `catalog:`, and the parameters name react 19.0.0 and forge 1.5.0
- **THEN** the bump moves forge and commits it, names react not moved with the second declaration, and exits 1

### Requirement: An unread declaration is matched to a dependency

An unread declaration may be a dependency's where it is a whole file that can
declare its Package URL type, where its address names its repository, or where
its address names none, or it gives none, and its entry has the dependency's
name. The bump SHALL compare Python's names as Python does, any run of `-`,
`_` and `.` as one.

#### Scenario: A Python name in another spelling

- **WHEN** a `pyproject.toml` holds an unread entry `foo__.Bar`, and the parameters name `pkg:pypi/foo-bar`
- **THEN** the bump names `pkg:pypi/foo-bar` not moved

#### Scenario: A package of another scope

- **WHEN** a `package.json` declares `@acme/react` at `catalog:`, and the parameters name `pkg:npm/react`
- **THEN** that entry does not keep `pkg:npm/react` from its move

### Requirement: A bump names each other unread declaration

The bump SHALL print one line for each other declaration that the reading of
the checkout gives as unread and that can declare the Package URL type of a
dependency that the parameters name, with its place and the reason. Such a
line SHALL change no exit and keep no dependency from its move.

#### Scenario: An entry of another name

- **WHEN** a `package.json` declares `left-pad` at `catalog:`, and the parameters name react 19.0.0, which every declaration of it pins
- **THEN** the bump moves react, prints a line that begins `unread package.json#/dependencies/left-pad (npm): `, and exits as it would without that entry

#### Scenario: A file of another ecosystem

- **WHEN** a `Dockerfile` holds `FROM $BASE`, and the parameters name react 19.0.0
- **THEN** the bump moves react and says nothing of the `Dockerfile`

### Requirement: A move that leaves a file unread is no move

After a dependency's moves, the bump SHALL compare the reading of the checkout
with the one before them. Where the later one gives as unread what the earlier
one read, or the binding cannot be read, the bump SHALL name the dependency
not moved, with the place and the reason, and restore its files. What was
unread before the moves SHALL undo none. The bump SHALL compare a file or an
entry with a name by that name, and a line or a lock's node by the count of its
reason in its file.

#### Scenario: A file that no longer parses

- **WHEN** the moves of acme-cli bring its pin in the watch list to 1.3.0, and leave a `mise.toml` that does not parse
- **THEN** the bump names acme-cli not moved, with that file, and the tracked files are as the last commit holds them

#### Scenario: One entry broken and another mended

- **WHEN** a `package.json` declares `react` at `catalog:` under `dependencies` and at 18.2.0 under `devDependencies`, and the moves of acme-cli, which reach its release, leave the two the other way round
- **THEN** the bump names acme-cli not moved, with `package.json#/devDependencies/react`, and the tracked files are as the last commit holds them

#### Scenario: An entry unread all along

- **WHEN** a `package.json` declares `left-pad` at `catalog:` before and after the moves of acme-cli, which reach its release
- **THEN** the bump commits the move of acme-cli

### Requirement: A version whose file is not there yet moves nothing

Before it runs any move, the bump SHALL ask for each file that the moves
of a dependency would name. Where one is not there, it SHALL run no move of
that dependency, change no line and make no commit for it, and say which
file and that a later bump moves it. Such a dependency SHALL count as one
with nothing left to do in this run, so the bump exits 4 where every other
is so too.

#### Scenario: A bump minutes after the channel moved

- **WHEN** the checkout's `flake.nix` and `flake.lock` take cli's source and its file for `x86_64-linux` at `v1.2.3`, the parameters name cli 1.3.0, `stable` moved there two minutes ago, and the file at `v1.3.0` answers 404
- **THEN** the bump prints `not moved pkg:github/acme/cli 1.3.0: https://github.com/acme/cli/releases/download/v1.3.0/cli-x86_64-linux.tar.gz is not there yet, so its pin stays, and a later bump moves it`, exits 4, and both files and the branch's head are as before it ran

#### Scenario: The next try

- **WHEN** the same bump runs again in the same checkout, and the file now answers 200
- **THEN** it moves the source and the file to 1.3.0 in one commit, `chore(deps): bump cli from 1.2.3 to 1.3.0`, and exits 0 where no step by hand is named

#### Scenario: One file of three

- **WHEN** the checkout takes cli's source and its files for three systems, and one of the three answers 404 at `v1.3.0`
- **THEN** the bump moves none of the four

#### Scenario: Beside a dependency that moves

- **WHEN** the parameters also name react 19.0.0, whose move reaches it with no step by hand
- **THEN** the bump commits react's move, leaves cli where it is, and exits 0

### Requirement: A file that is not known to be missing holds back no move

The bump SHALL run a dependency's moves where no file of it answered 404:
where each is there, where one could not be asked for, and where the
channel moved to the version an hour ago or more. A move that then fails
SHALL leave the dependency not moved, as any move that fails does.

#### Scenario: A server's fault

- **WHEN** cli's file at `v1.3.0` answers 503
- **THEN** the bump runs cli's move

#### Scenario: A file that never came

- **WHEN** `stable` moved to 1.3.0 two hours ago, and `nix flake lock` fails since the file for `x86_64-linux` answers 404
- **THEN** the bump names cli not moved, with nix's words in its output, restores `flake.nix` and `flake.lock`, and exits 1

### Requirement: The parameters can name one folder

A release in the parameters MAY hold `folder`, the path of a folder inside the
checkout: names with `/` between them, none of them empty, `.` or `..`, and no
control character. Each release SHALL name the same folder, or none SHALL name
one. The bump SHALL refuse any other `folder` as it refuses each parameter out
of its form.

#### Scenario: A folder named

- **WHEN** the parameters are `[{"identity": "pkg:github/acme/forge", "version": "1.5.0", "folder": "playgrounds/next"}]`
- **THEN** the bump reads forge at 1.5.0, for the folder `playgrounds/next`

#### Scenario: Each kind of refusal of a folder

- **WHEN** the one release's `folder` is, in turn, `3`, `../next`, `/playgrounds/next`, an empty text and a text with a line break
- **THEN** each run exits 2, names `params[0].folder` and why, asks no channel and commits nothing

#### Scenario: Two folders in one launch

- **WHEN** the first release names the folder `playgrounds/next`, and the second names `playgrounds/beta`, or none
- **THEN** the bump exits 2, names `params[1].folder`, says that a bump is for one folder, and commits nothing

### Requirement: A folder that the checkout does not track is refused

Where git tracks no file under the folder that the parameters name, the bump
SHALL exit 2, naming the folder, ask no channel and run no move. It SHALL look
after it has taken in a revision that its change conflicts with. A link to a
folder SHALL be no folder.

#### Scenario: A misspelt folder

- **WHEN** the parameters name the folder `playgrounds/nxt`, which the checkout does not hold
- **THEN** the bump prints `refused params[0].folder: "playgrounds/nxt" is no folder of the checkout that holds a file git tracks`, exits 2, and the branch's head is as before it ran

#### Scenario: A link to a folder

- **WHEN** the parameters name `current`, a link that git tracks to `playgrounds/next`
- **THEN** the bump exits 2, naming `current`

### Requirement: A bump for a folder goes by the folder alone

Where the parameters name a folder, the bump SHALL read the pins, the
declarations and `.config/headwater.toml` of that folder as it reads those of
a checkout, and run each move in it. It SHALL read no declaration and no
settings outside the folder. It SHALL take in a conflicting revision for the
whole checkout
(`dependency-channels-are-named-in-headwater-and-checked-in-the-merge-gate`).

#### Scenario: One playground of two

- **WHEN** `playgrounds/next` and `playgrounds/beta` each pin forge at 1.4.0, the settings of `playgrounds/next` name forge for timber's `stable`, which holds 1.5.0, and the parameters name forge 1.5.0 for the folder `playgrounds/next`
- **THEN** the bump moves forge to 1.5.0 in `playgrounds/next`, each file of `playgrounds/beta` is as before it ran, and it exits 0 where no step by hand is named

#### Scenario: Settings at the root

- **WHEN** the root's `.config/headwater.toml` names forge for `stable`, and the folder that the parameters name holds no such file
- **THEN** the bump takes forge as a dependency on no channel

#### Scenario: Made again after a conflict

- **WHEN** a bump moved forge in `playgrounds/next`, the base changed the same lines of `playgrounds/next/flake.lock` and took forge 1.5.0 in `playgrounds/beta`, and the bump runs again with the base's revision
- **THEN** it takes in the base's copy of each file that it moved in `playgrounds/next`, moves forge there again, and `playgrounds/beta` is as the base holds it

### Requirement: A bump in a folder changes no tracked file outside it

Where the checkout that the bump moves is a folder of a repository, named by
the parameters or by `--repo`, and the moves of a dependency change a tracked
file outside it, the bump SHALL name that dependency not moved, with each such
file. Whatever keeps a dependency from its move, the bump SHALL restore each
tracked file that its moves changed, in the folder and outside it.

#### Scenario: A move that reaches outside

- **WHEN** the moves of acme-cli in `playgrounds/next` bring its pin to its release and also change `versions.txt` at the repository's root
- **THEN** the bump names acme-cli not moved, with `versions.txt`, commits nothing for it, and both files are as the last commit holds them

#### Scenario: A move that fails after a change outside

- **WHEN** the moves of acme-cli in `playgrounds/next` change `versions.txt` at the repository's root and exit 1, and zod's move after it reaches its release
- **THEN** `versions.txt` is as the last commit holds it, and zod's commit holds zod's change alone

### Requirement: The bump says which folder it moved

Where the parameters name a folder that the bump goes by, the bump SHALL print
the line `folder <path>` before it reads any pin. The body of each move's
commit in a folder of a repository SHALL begin with the line `In the folder
<path>:`, the path from the repository's root, and then give the moves. The
commit's subject SHALL be the one that any move has.

#### Scenario: The output and the commit

- **WHEN** the bump moves forge from 1.4.0 to 1.5.0 by `mise use github:acme/forge@1.5.0` in the folder `playgrounds/next`
- **THEN** its output holds the line `folder playgrounds/next`, and its commit is `chore(deps): bump forge from 1.4.0 to 1.5.0`, whose body is `In the folder playgrounds/next:`, an empty line and `mise use github:acme/forge@1.5.0`

#### Scenario: A bump for the whole repository

- **WHEN** the parameters name no folder, and the bump runs at the repository's root
- **THEN** its output holds no line `folder`, and its commit's body is the moves alone
