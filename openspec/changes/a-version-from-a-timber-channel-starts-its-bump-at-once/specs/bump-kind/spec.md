# Spec Delta

## MODIFIED Requirements

### Requirement: The plugin holds one package of the kind

The plugin SHALL hold the packages `kinds/bump@1/` and `kinds/bump@2/`,
each of whose `kind.toml` declares one statechart kind, `bump`, at its
package's version, that lands, and whose every part lies inside the
package, so Flume reads them from the plugin's kinds folder as
`headwater/bump@1` and `headwater/bump@2`
(`the-set-gives-headwaters-plugin-to-millpond-and-flume-and-locks-no-kind`).

#### Scenario: The package read as Flume reads it

- **WHEN** each package is read through weir's kinds crate as its identity, `headwater/bump@1` and `headwater/bump@2`
- **THEN** each reads as one statechart kind `bump` at its version that lands, and names no part outside its package

### Requirement: The place lands with no agent only where the bump passes

A pass of `move` SHALL take the place to its final state `landing`, so
Flume submits it with no agent. Every other end of the bump SHALL take
the place to the agent stage `carry`, save, in version 2, a bump with
nothing left to move
(`an-update-lands-with-no-agent-only-where-no-release-asks-a-step-by-hand`).

#### Scenario: A bump that exits 0 and commits

- **WHEN** `main.move` ends `passed`
- **THEN** the region moves to `landing`, a final state, and no agent stage is entered

#### Scenario: A bump that exits 3

- **WHEN** `main.move` ends `failed`, the bump having moved sluice and named a step by hand
- **THEN** the region moves to `carry`, whose session starts with the failure's words

## ADDED Requirements

### Requirement: A bump with nothing left to move ends its place

In `headwater/bump@2`, the bump's exit 4, with nothing committed, SHALL
take the place to a final state that ends its work with nothing
submitted, no agent and no wait on its caller, through the ends Flume
gives a command stage and a kind that lands
(`a-bump-holds-one-version-and-its-script-makes-it-again-on-a-conflict`).

#### Scenario: The channel moved back before the bump ran

- **WHEN** the bump of a place of `headwater/bump@2` exits 4
- **THEN** the region moves from `move` to that final state, `carry`, `fix` and `landing` are never entered, and nothing is submitted

#### Scenario: A dependency not moved

- **WHEN** the bump of a place of `headwater/bump@2` exits 1, 2 or 3
- **THEN** the region moves to `carry`
