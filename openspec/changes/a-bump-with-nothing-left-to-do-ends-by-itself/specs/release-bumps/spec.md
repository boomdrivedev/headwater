# Spec Delta

## MODIFIED Requirements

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

## ADDED Requirements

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
version that the channel moved back from, or the commit that the branch
is at. Where it exits 4, it SHALL also print, before the count, that
nothing is left to do. For such a dependency it SHALL run no move and make
no commit.

#### Scenario: The version is in place

- **WHEN** the checkout pins forge at 1.5.1, and the parameters name forge 1.5.0 alone
- **THEN** the bump prints `met pkg:github/acme/forge: the checkout pins 1.5.1`, then the line that nothing is left to do, then the count, and exits 4

#### Scenario: A repair is kept

- **WHEN** the checkout's branch holds a commit that repairs `src/app.ts`, its lock pins forge at 1.5.0, and the parameters name forge 1.5.0
- **THEN** the bump exits 4, the commit with the repair stays on the branch, and `src/app.ts` still differs from the base's
