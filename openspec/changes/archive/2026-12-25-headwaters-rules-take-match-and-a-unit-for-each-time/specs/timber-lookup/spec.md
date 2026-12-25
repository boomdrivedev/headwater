# Spec Delta

## ADDED Requirements

### Requirement: An error of timber is read in both forms

The lookup SHALL read an error of timber in the tools' one form, an
object `error` with `kind`, `message` and `next`, and in timber's form
of before, where `answer` names it: for the whole answer, a channel, a
version's notes and whether a version holds a breaking change. Its reason
SHALL hold the kind and the message, unchanged, then each command of
`next` (`every-tool-prints-an-error-in-one-json-form`).

#### Scenario: A whole answer that is absent

- **WHEN** timber answers `{"error":{"kind":"absent","message":"the drive d1 holds nothing of acme/forge","next":["timber policy"]}}`
- **THEN** the identity is unreached, and its reason holds `absent`, those words and `timber policy`

#### Scenario: One channel refused

- **WHEN** timber answers for `acme/forge`, and gives an `error` of the kind `refused` for its channel `stable`
- **THEN** the package on `stable` is unreached with the error's message, and never read as a channel that holds no version

#### Scenario: Notes that are absent

- **WHEN** timber gives the head of `stable`, and an `error` of the kind `absent` for its notes
- **THEN** the version is listed, and its notes are unread, saying that timber holds none for it

#### Scenario: A version that says nothing of a break

- **WHEN** timber gives an `error` of the kind `absent` for whether the version 1.5.0 holds a breaking change
- **THEN** 1.5.0 is given neither as a version that breaks something nor as one that could not be read

#### Scenario: A break that could not be read

- **WHEN** timber gives an `error` of the kind `unreadable` with the message `the store did not answer` for whether 1.5.0 holds a breaking change
- **THEN** 1.5.0 is given as unread, and its reason holds `unreadable` and those words

#### Scenario: The form of before

- **WHEN** timber answers `{"answer":"refused","refused":{"why":"said","said":"not a drive"}}`
- **THEN** the identity is unreached, and its reason holds `refused` and `not a drive`

### Requirement: An error of timber that is not known is still an error

The lookup SHALL take an `error` whose `kind` it does not know as an
error, with its kind and its message, and SHALL pass over a member of
`error` that it does not know. An `error` that is no object, or has no
text under `kind` or `message`, SHALL be of no form that it reads,
whatever stands beside it. It SHALL take none of these
for an answer, for a channel with no version, for notes that name no step
or for a version with no breaking change.

#### Scenario: A kind of a later timber

- **WHEN** timber answers an `error` of the kind `expired` with the message `the key has ended` and a member `until`
- **THEN** the identity is unreached, and its reason holds `expired` and `the key has ended`

#### Scenario: An error with no message

- **WHEN** timber answers `{"error":{"kind":"refused"}}`
- **THEN** the identity is unreached, saying that the answer is of no form headwater reads

#### Scenario: An error that is no object, beside an answer

- **WHEN** timber answers for whether 1.5.0 holds a breaking change `{"error":"lost","answer":"ok","value":false}`
- **THEN** 1.5.0 is given as unread, saying that the answer is of no form headwater reads

#### Scenario: A kind that is not known, for notes

- **WHEN** timber gives an `error` of the kind `expired` for a version's notes
- **THEN** the notes are unread with its message

### Requirement: The moment of a move is read in both forms

The lookup SHALL read each `moved_at` of timber's answer as text in UTC,
in RFC 3339, and as a whole number of seconds since the Unix epoch, and
SHALL compare the two as one moment. A text that is no moment in UTC
SHALL be read as a `moved_at` that is missing
(`a-recorded-time-is-rfc-3339-in-a-field-named-at`).

#### Scenario: A head as text and a move as a number

- **WHEN** timber gives `stable`'s head 1.5.0 the `moved_at` `2026-01-01T00:00:02Z`, and the version 1.5.0 a move to `stable` at `1767225602`
- **THEN** the two are one move of `stable`, its newest, and the release is dated `2026-01-01T00:00:02Z`

#### Scenario: A text that is no moment

- **WHEN** timber gives `stable`'s head the `moved_at` `soon`, or `2026-01-01T02:00:02+02:00`
- **THEN** the package is unreached, saying that the head of `stable` has no version or moment
