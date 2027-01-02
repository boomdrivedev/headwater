# Spec Delta

## ADDED Requirements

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
