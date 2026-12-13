## MODIFIED Requirements

### Requirement: A branch held a commit on its line

A pin of a dependency whose dependency channel is a `[[git]]` entry
SHALL be held where the commit its declaration's lock records is the
branch's head or a commit the head descends from; and otherwise SHALL be
refused, saying the commit is not on the branch
(`each-pin-on-main-is-on-its-dependency-channel`).

#### Scenario: A commit only another branch holds

- **WHEN** the binding names `pkg:github/boomdrivedev/schemas` for the branch `stable`, and `flake.lock` locks the input `schemas` at `9f2c1a07`, which `stable` does not descend from
- **THEN** the pin is refused, saying `9f2c1a07` is not on boomdrivedev/schemas `stable`

#### Scenario: A commit behind the head

- **WHEN** `flake.lock` locks `schemas` at `3713d313`, and `stable`'s head `1a77e0c4` descends from it
- **THEN** the pin is held by `stable`

#### Scenario: A revision in devenv.lock only beta held

- **WHEN** the binding names schemas for the branch `stable`, and `devenv.lock` locks the input `schemas` at `9f2c1a07e0b1c2d3e4f5a6b7c8d9e0f1a2b3c4d5`, which `stable` does not descend from
- **THEN** the pin at `devenv.lock#/nodes/schemas` is refused, saying `9f2c1a07e0b1c2d3e4f5a6b7c8d9e0f1a2b3c4d5` is not on boomdrivedev/schemas `stable`, and the check exits 1
