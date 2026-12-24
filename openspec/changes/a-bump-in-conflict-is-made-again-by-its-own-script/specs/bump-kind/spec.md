# Spec Delta

## MODIFIED Requirements

### Requirement: The kind's first stage runs the bump

The kind's region `main` SHALL start at the command stage `move`, whose
command is `headwater bump {{params}}`. In version 1 it takes one failure
on. In version 2 it takes six: one of its first run, and one of each run
after a conflict. A launch of the kind SHALL carry parameters, the item's
facts that millpond gives.

#### Scenario: The move stage's command

- **WHEN** the statechart of each version is read
- **THEN** `main.move` is a state of the machine `command`, its command the words `headwater`, `bump` and `{{params}}`, and its `max_send_backs` 1 in version 1 and 6 in version 2

## ADDED Requirements

### Requirement: A submission in conflict runs the bump again

In version 2, the final state `landing` SHALL take a submission in conflict to `move`
while the place was submitted at most five times, and to `fix` after that.
A submission that failed SHALL go to `fix`, as before
(`a-failed-submission-sends-the-place-back-to-its-kinds-fix-stage-within-its-bound`).

#### Scenario: Two bumps change one lock file

- **WHEN** the place's first submission reads `conflict`
- **THEN** the region moves from `landing` to `move`, and where the bump then exits 0, to `landing` again, with no stage of agents entered

#### Scenario: Conflicts past the limit

- **WHEN** the place's sixth submission reads `conflict`
- **THEN** the region moves from `landing` to `fix`

#### Scenario: Version 1 and a conflict

- **WHEN** the statechart of version 1 is read
- **THEN** no transition of `landing` names a conflict, so the place waits on its caller, as before

### Requirement: A conflict that the bump leaves goes to the fix stage

In version 2, `move` SHALL take the bump's exit 5 to `fix`, and each other
failure that no exit names to `carry`.

#### Scenario: Another file in conflict

- **WHEN** the bump, run after a conflict, exits 5
- **THEN** the region moves from `move` to `fix`, and `carry` is not entered

#### Scenario: Made again with a step by hand

- **WHEN** the bump, run after a conflict, moves forge and exits 3
- **THEN** the region moves from `move` to `carry`

### Requirement: Each agent is told how a conflict stands

In version 2, the prompt of `fix` SHALL ask its agent, after an exit 5, to read the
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
