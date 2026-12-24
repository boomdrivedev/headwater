# Spec Delta

## ADDED Requirements

### Requirement: An error of timber is read in both forms

The lookup SHALL read an error of timber in the tools' one form, an
object `error` with `kind`, `message` and `next`, and in timber's form
of before, where `answer` names the error. It SHALL read both wherever
timber can give an error: for its whole answer, for a channel and for a
version's notes. Its reason SHALL hold the error's kind and its message,
unchanged, then each command of `next`
(`every-tool-prints-an-error-in-one-json-form`).

#### Scenario: A whole answer that is absent

- **WHEN** timber answers `{"error":{"kind":"absent","message":"the drive d1 holds nothing of acme/forge","next":["timber policy"]}}`
- **THEN** the identity is unreached, and its reason holds `absent`, those words and `timber policy`

#### Scenario: One channel refused

- **WHEN** timber answers for `acme/forge`, and gives an `error` of the kind `refused` for its channel `stable`
- **THEN** the package on `stable` is unreached with the error's message, and never read as a channel that holds no version

#### Scenario: Notes that are absent

- **WHEN** timber gives the head of `stable`, and an `error` of the kind `absent` for its notes
- **THEN** the version is listed, and its notes are unread, saying that timber holds none for it

#### Scenario: The form of before

- **WHEN** timber answers `{"answer":"refused","refused":{"why":"said","said":"not a drive"}}`
- **THEN** the identity is unreached, and its reason holds `refused` and `not a drive`

### Requirement: An error of timber that is not known is still an error

The lookup SHALL take an `error` whose `kind` it does not know as an
error, with its kind and its message, and SHALL pass over a member of
`error` that it does not know. An `error` with no text under `kind` or
`message` SHALL be of no form that it reads. It SHALL take none of these
for an answer, for a channel with no version or for notes that name no
step.

#### Scenario: A kind of a later timber

- **WHEN** timber answers an `error` of the kind `expired` with the message `the key has ended` and a member `until`
- **THEN** the identity is unreached, and its reason holds `expired` and `the key has ended`

#### Scenario: An error with no message

- **WHEN** timber answers `{"error":{"kind":"refused"}}`
- **THEN** the identity is unreached, saying that the answer is of no form headwater reads

#### Scenario: A kind that is not known, for notes

- **WHEN** timber gives an `error` of the kind `expired` for a version's notes
- **THEN** the notes are unread with its message
