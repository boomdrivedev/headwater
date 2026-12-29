## MODIFIED Requirements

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
