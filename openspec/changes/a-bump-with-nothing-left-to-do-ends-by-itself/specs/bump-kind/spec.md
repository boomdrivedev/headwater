# Spec Delta

## RENAMED Requirements

- FROM: `### Requirement: The plugin holds one package of the kind`
- TO: `### Requirement: The plugin holds a package for each version of the kind`
- FROM: `### Requirement: The place lands with no agent only where the bump passes`
- TO: `### Requirement: The place reaches no agent where the bump passes or has nothing left to do`

## MODIFIED Requirements

### Requirement: The plugin holds a package for each version of the kind

The plugin SHALL hold the packages `kinds/bump@1/` and `kinds/bump@2/`,
whose `kind.toml` each declares one statechart kind, `bump`, at the
version of its folder, that lands, and whose every part lies inside the
package, so Flume reads them from the plugin's kinds folder as
`headwater/bump@1` and `headwater/bump@2`. Version 1 SHALL read no exit,
so a Flume that cannot read one still runs it.

#### Scenario: The package read as Flume reads it

- **WHEN** the package `plugins/boomdrive/kinds/bump@1/` is read through weir's kinds crate as the identity `headwater/bump@1`
- **THEN** it reads as one statechart kind `bump` at version 1 that lands, and names no part outside the package

#### Scenario: Version 2 read as Flume reads it

- **WHEN** the package `plugins/boomdrive/kinds/bump@2/` is read through weir's kinds crate as the identity `headwater/bump@2`
- **THEN** it reads as one statechart kind `bump` at version 2 that lands, and names no part outside the package

#### Scenario: A host whose Flume is older

- **WHEN** a repository's lock names `headwater/bump@1` alone, and a launch names `headwater/bump`
- **THEN** version 1 runs, whose statechart names no evidence but `place.submission`

### Requirement: The place reaches no agent where the bump passes or has nothing left to do

A pass of `move` SHALL take the place to its final state `landing`, so
Flume submits it with no agent. In version 2, exit 4 of `move` SHALL take
it there too, so Flume submits nothing where the place holds no change
against its base. Every other end of the bump SHALL take the place to the
agent stage `carry`
(`an-update-lands-with-no-agent-only-where-no-release-asks-a-step-by-hand`).

#### Scenario: A bump that exits 0 and commits

- **WHEN** `main.move` ends `passed`
- **THEN** the region moves to `landing`, a final state, and no agent stage is entered

#### Scenario: A bump that exits 3

- **WHEN** `main.move` ends `failed`, the bump having moved sluice and named a step by hand
- **THEN** the region moves to `carry`, whose session starts with the failure's words

#### Scenario: A bump of version 2 that exits 4

- **WHEN** the statechart of version 2 is read
- **THEN** `main.move` has the transition `{ when = { ev = "stage.exit", is = 4 }, to = "landing" }` before the one on `failed`, and no other transition reads an exit

#### Scenario: A bump of version 1 that exits 4

- **WHEN** `main.move` of version 1 ends `failed`, the bump having exited 4
- **THEN** the region moves to `carry`, as for any other failure

## ADDED Requirements

### Requirement: No agent moves a dependency with nothing left to do

The prompt of version 2's `carry` SHALL tell its agent to leave where it
is each dependency whose line in the bump's output says that nothing is
left to do for it, to carry no step for it, and to ask no one about it.

#### Scenario: A branch that moved on, beside a dependency not moved

- **WHEN** `carry` starts for a bump that exited 1, whose output names left-pad as declared nowhere, and says that nothing is left to do for schemas, whose branch moved on
- **THEN** its prompt asks it to settle left-pad, and to leave schemas at its pin
