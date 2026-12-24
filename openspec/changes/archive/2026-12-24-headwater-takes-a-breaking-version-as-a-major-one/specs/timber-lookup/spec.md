# Spec Delta

## ADDED Requirements

### Requirement: The lookup gives each version that breaks something

Beside the release it lists, the lookup SHALL give each version of the
same component that timber's answer says holds a breaking change,
whether or not a channel held it, with its notes as timber answers them
(`a-version-that-timber-calls-breaking-is-offered-as-a-major-one`). It
SHALL give none of which timber says that it holds no such change, and
none of which timber does not say.

#### Scenario: A version between that no channel held

- **WHEN** timber says that sluice 0.97.5 holds a breaking change and that 0.98.0 holds none, no channel held 0.97.5, and `stable`'s head is 0.98.0
- **THEN** the lookup lists 0.98.0 alone, and gives 0.97.5 beside it as a version that breaks something, with 0.97.5's notes

#### Scenario: A version that says nothing

- **WHEN** timber's answer gives sluice 0.98.0, `stable`'s head, and does not say whether it holds a breaking change
- **THEN** the lookup lists 0.98.0 and gives no version that breaks something

#### Scenario: A break of another component

- **WHEN** the binding names the component `sluice`, and timber says that 2.0.0 of the component `site` holds a breaking change
- **THEN** the lookup gives no version that breaks something

### Requirement: A version whose answer could not be read is given with the reason

Where timber answers of a version of the component that it could not read
whether the version breaks something, or answers in a form that headwater
does not know, the lookup SHALL give that version beside those that break
something, with the reason, and SHALL never read it as no break (43;
`absent-refused-and-unreadable-are-three-answers`). The reason SHALL name
the repository whose checkout timber reads it through.

#### Scenario: An index that timber could not read

- **WHEN** timber answers for sluice 0.97.5 that its word is unreadable, with `the store did not answer`, and that 0.98.0, `stable`'s head, holds no breaking change
- **THEN** the lookup lists 0.98.0, and gives 0.97.5 beside it as unread, with `the store did not answer`

#### Scenario: An unknown form

- **WHEN** timber's answer gives, for sluice 0.98.0, the text `perhaps` where it says whether the version breaks something
- **THEN** the lookup gives 0.98.0 as unread, naming `perhaps`

### Requirement: Each question of a run names the event that triggered it

The lookup SHALL name, in each question it asks timber, the number of
the event of the drive's timber store that its run was handed, and SHALL
name none where the run was handed none. It SHALL wait 120 seconds for an
answer, longer than timber waits for the event and reads indexes
(`timber-answers-for-a-followed-repository-as-for-the-drives-own`).

#### Scenario: A run that an event triggered

- **WHEN** a run for the drive `d1` was handed the number 4190, and two of its packages are on timber channels
- **THEN** both questions name the drive `d1` and the event 4190

#### Scenario: A run on its schedule

- **WHEN** a run was handed no number
- **THEN** no question of it names an event

#### Scenario: timber holds the event

- **WHEN** a run hands the event 4190, which moved sluice's `stable` from 0.97.5 to 0.98.0, and timber answers once its copy holds it
- **THEN** the lookup lists 0.98.0

### Requirement: An event that timber does not hold leaves each package unread

Where timber answers that its copy of the store does not hold the event
named, the lookup SHALL answer unreached with timber's words, for that
repository and for each other that the run then comes to, and SHALL ask
timber nothing more in that run.

#### Scenario: The copy stays behind

- **WHEN** a run hands the event 4190, sluice and flume are on timber channels, and timber answers the question about sluice that this computer does not hold event 4190 of `timber_d1` yet
- **THEN** sluice and flume are both unreached with those words, and timber was asked one question

### Requirement: A question that ran out of time is asked again by the next run

Where timber gives no answer in the time the lookup waits, the lookup
SHALL answer unreached, saying how long it waited, for that repository
and for each other that the run then comes to, and SHALL ask timber
nothing more in that run. The next run SHALL ask again.

#### Scenario: timber stays silent

- **WHEN** sluice and flume are on timber channels, and timber takes the question about sluice and writes nothing for the time the lookup waits
- **THEN** sluice and flume are both unreached, naming that time, and timber was asked one question
