# bump-kind Specification

## Purpose
The kind `headwater/bump`, which headwater's Boomdrive plugin holds as a
package that Flume reads from the source `headwater`: a place that runs
the bump, lands with no agent only where the bump moved everything and no
release asks a host for a step by hand, and otherwise reaches an agent
(`headwaters-plugin-carries-the-whole-update-path-as-one-package`;
`an-update-lands-with-no-agent-only-where-no-release-asks-a-step-by-hand`).

## Requirements

### Requirement: The plugin holds one package of the kind

The plugin SHALL hold one package of the kind, `kinds/bump@2/`, whose
`kind.toml` declares one statechart kind, `bump`, at version 2, that lands,
and whose every part lies inside the package, so Flume reads it from the
plugin's kinds folder as `headwater/bump@2`
(`the-set-gives-each-tools-plugin-to-the-tools-that-read-it-and-locks-no-kind`;
`until-an-outside-account-holds-data-each-tool-reads-only-the-newest-format`).

#### Scenario: The package read as Flume reads it

- **WHEN** the package `plugins/boomdrive/kinds/bump@2/` is read through weir's kinds crate as the identity `headwater/bump@2`
- **THEN** it reads as one statechart kind `bump` at version 2 that lands, and names no part outside the package

#### Scenario: The kinds folder

- **WHEN** the plugin's folder `kinds/` is listed
- **THEN** it holds `bump@2` and no other package

### Requirement: The kind's first stage runs the bump

The kind's region `main` SHALL start at the command stage `move`, whose
command is `headwater bump {{params}}`, and which takes six failures on:
one of its first run, and one of each run after a conflict. A launch of the kind SHALL carry parameters, the item's
facts that millpond gives.

#### Scenario: The move stage's command

- **WHEN** the package's statechart is read
- **THEN** `main.move` is a state of the machine `command`, its command the words `headwater`, `bump` and `{{params}}`, and its `max_send_backs` 6

### Requirement: The place reaches no agent where the bump passes or has nothing left to do

A pass of `move` SHALL take the place to its final state `landing`, so
Flume submits it with no agent. Exit 4 of `move` SHALL take it there too, so
Flume submits nothing where the place holds no change against its base. Each
failure of `move` whose exit the statechart does not name SHALL take the
place to the agent stage `carry`
(`an-update-lands-with-no-agent-only-where-no-release-asks-a-step-by-hand`).

#### Scenario: A bump that exits 0 and commits

- **WHEN** `main.move` ends `passed`
- **THEN** the region moves to `landing`, a final state, and no agent stage is entered

#### Scenario: A bump that exits 3

- **WHEN** `main.move` ends `failed`, the bump having moved sluice and named a step by hand
- **THEN** the region moves to `carry`, whose session starts with the failure's words

#### Scenario: A bump that exits 4

- **WHEN** the package's statechart is read
- **THEN** `main.move` has the transition `{ when = { ev = "stage.exit", is = 4 }, to = "landing" }` before the one on `failed`

### Requirement: The carry stage settles each step and each dependency not moved

`carry` SHALL be a stage of one agent whose prompt, in the package, asks
it to read the bump's output; for each step by hand, to find it met by
what the place takes, carry it in the change, or stop short with `flume
needs --to ops`; and for each dependency not moved that still has
something to do, to move it or stop short. Its deliverable SHALL be a
report of how each stands, and its pass SHALL take the place to `landing`.

#### Scenario: The carry stage's form

- **WHEN** the package's statechart is read
- **THEN** `main.carry` is a state of the machine `stage` with one agent, its prompt `prompts/carry.md` inside the package, its deliverable `report:{{state}}/carry.md`, and its `passed` end going to `landing`

### Requirement: A failed submission goes to the fix stage

The final state `landing` SHALL take a failed submission to `fix`, a
stage of one agent whose prompt, in the package, asks it to mend the
change so the repository's checks pass with the new releases, or stop
short with `flume needs --to ops`. Its deliverable SHALL be a commit,
and its pass SHALL take the place back to `landing`.

#### Scenario: The merge queue fails the bump

- **WHEN** the place's submission reads `failed`
- **THEN** the region moves from `landing` to `fix`, whose deliverable is `commits` and whose prompt is `prompts/fix.md`, and its `passed` end goes to `landing`

### Requirement: No agent moves a pin past the version that was judged

The prompts of `carry` and `fix` SHALL each tell its agent to move no
dependency of the bump past the version that the bump's output or its
commit names, and to no version that its channel does not hold. Where
only another version would do, the agent SHALL stop short with `flume
needs --to ops`, since the other version gets a judgement of its own
(`a-bump-holds-one-version-and-its-script-makes-it-again-on-a-conflict`).

#### Scenario: A dependency that the bump did not move

- **WHEN** `carry` starts for a bump whose output says `not moved pkg:github/acme/forge 1.5.0`, its declaration spelling no move, and `stable` is at 2.0.0
- **THEN** its prompt asks it to move forge by hand to 1.5.0, and no further

#### Scenario: A version that the channel moved back from

- **WHEN** `carry` starts for a bump that exited 1, whose output says that `stable` moved back from forge 1.5.0, so nothing is left to do for it, and names left-pad not moved
- **THEN** its prompt asks it to leave forge where it is, and to ask no one about forge

#### Scenario: A version that the channel never held

- **WHEN** `carry` starts for a bump whose output says that `stable` never held forge 1.5.0
- **THEN** its prompt asks it to leave forge where it is and stop short to the drive's ops

#### Scenario: A check that a newer version would mend

- **WHEN** `fix` starts for a bump that moved forge to 1.5.0, whose fault forge 1.5.1 mends
- **THEN** its prompt asks it to keep 1.5.0, and to mend the change another way or stop short to the drive's ops

### Requirement: No agent moves a dependency with nothing left to do

The prompt of `carry` SHALL tell its agent to leave where it is each
dependency whose line in the bump's output says that nothing is left to do
for it, or that a file of it is not there yet, to carry no step for it,
and to ask no one about it.

#### Scenario: A branch that moved on, beside a dependency not moved

- **WHEN** `carry` starts for a bump that exited 1, whose output names left-pad as declared nowhere, and says that nothing is left to do for schemas, whose branch moved on
- **THEN** its prompt asks it to settle left-pad, and to leave schemas at its pin

#### Scenario: A file not there yet, beside a dependency not moved

- **WHEN** `carry` starts for a bump that exited 1, whose output names left-pad as declared nowhere, and says that a file of cli 1.3.0 is not there yet
- **THEN** its prompt asks it to settle left-pad, and to leave cli at its pin

### Requirement: A submission in conflict runs the bump again

The final state `landing` SHALL take a submission in conflict to `move`
while the place was submitted at most five times, and to `fix` after that.
A submission that failed SHALL go to `fix`, as before
(`a-failed-submission-sends-the-place-back-to-its-kinds-fix-stage-within-its-bound`).

#### Scenario: Two bumps change one lock file

- **WHEN** the place's first submission reads `conflict`
- **THEN** the region moves from `landing` to `move`, and where the bump then exits 0, to `landing` again, with no stage of agents entered

#### Scenario: Conflicts past the limit

- **WHEN** the place's sixth submission reads `conflict`
- **THEN** the region moves from `landing` to `fix`

### Requirement: A conflict that the bump leaves goes to the fix stage

`move` SHALL take the bump's exit 5 to `fix`, and each other
failure that no exit names to `carry`.

#### Scenario: Another file in conflict

- **WHEN** the bump, run after a conflict, exits 5
- **THEN** the region moves from `move` to `fix`, and `carry` is not entered

#### Scenario: Made again with a step by hand

- **WHEN** the bump, run after a conflict, moves forge and exits 3
- **THEN** the region moves from `move` to `carry`

### Requirement: Each agent is told how a conflict stands

The prompt of `fix` SHALL ask its agent, after an exit 5, to read the
bump's output, merge the revision that the merge queue names, and keep the
version of each move. The prompt of `carry` SHALL say that the bump has
taken that revision in where it exited 1 or 3, and that a step which the
branch already settles is settled. Neither SHALL let an agent rebase.

#### Scenario: The agent takes a conflict over

- **WHEN** `fix` starts after the bump exited 5, naming `src/app.rs`
- **THEN** its prompt asks it to merge the revision, resolve `src/app.rs`, and pin each dependency that the bump moved at the version that its commit names, or at the base's where that is newer

#### Scenario: A step carried before the conflict

- **WHEN** `carry` starts after the bump, run after a conflict, exited 3, and a commit of the branch already carries the step
- **THEN** its prompt asks it to report the step as carried by that commit, and to make no second change for it

### Requirement: A launch of the kind can be for one folder

A launch of the kind SHALL be for one folder of the repository where each
release in its parameters holds the fact `folder` with that folder's path,
and for the repository's root where none does. The kind's command SHALL be
the same for both
(`headwaters-plugin-carries-the-whole-update-path-as-one-package`).

#### Scenario: Two playgrounds of one repository

- **WHEN** `playgrounds/next` and `playgrounds/beta` each pin forge at 1.4.0, and the kind is launched with the parameters `[{"identity": "pkg:github/acme/forge", "version": "1.5.0", "host-steps": "none", "folder": "playgrounds/next"}]`
- **THEN** the place's branch moves forge to 1.5.0 in `playgrounds/next`, `playgrounds/beta` still pins 1.4.0, and the place lands with no agent

### Requirement: Each agent is told of the bump's folder

The prompt of `carry` SHALL tell its agent that a line `folder <path>` in the
bump's output means that each path in that output is relative to that folder,
and to make each move by hand there and leave each pin outside it. The prompt
of `fix` SHALL tell its agent the same of a commit whose body names a folder.

#### Scenario: A dependency to move by hand in a folder

- **WHEN** `carry` starts for a bump whose output holds the line `folder playgrounds/next` and names forge 1.5.0 not moved
- **THEN** its prompt asks it to move forge to 1.5.0 in `playgrounds/next`, and to leave forge in `playgrounds/beta` where it is

#### Scenario: A failed check after a move in a folder

- **WHEN** `fix` starts for a bump whose commit's body begins `In the folder playgrounds/next:`
- **THEN** its prompt asks it to run that commit's commands in `playgrounds/next` where it has to make the move again
