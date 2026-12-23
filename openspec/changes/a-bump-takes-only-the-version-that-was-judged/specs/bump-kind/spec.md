# Spec Delta

## ADDED Requirements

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

- **WHEN** `carry` starts for a bump whose output says that `stable` moved back from forge 1.5.0
- **THEN** its prompt asks it to leave forge where it is and stop short to the drive's ops

#### Scenario: A check that a newer version would mend

- **WHEN** `fix` starts for a bump that moved forge to 1.5.0, whose fault forge 1.5.1 mends
- **THEN** its prompt asks it to keep 1.5.0, and to mend the change another way or stop short to the drive's ops
