# timber-lookup Specification

## Purpose
The timber release lookup and notes lookup (C.3, C.4, C.7): for each
identity the binding names for it, the head of the channel the binding
names, as the host's timber serving process answers, dated by the
promotion that moved the channel there and carrying the notes its index
carries.

## Requirements

### Requirement: The host's serving process answers

The lookup SHALL ask the host's timber serving process the question
`versions`, on the socket `drive-store.sock` of timber's state folder,
`$XDG_STATE_HOME/timber`, else `~/.local/state/timber`. It SHALL send the
drive asked about and the repository's owner and name, and nothing else.
It SHALL start no process (37, 38;
`timber-answers-for-a-followed-repository-as-for-the-drives-own`).

#### Scenario: One question

- **WHEN** a checkout of the drive `d1` holds sluice on timber's `stable`
- **THEN** the lookup reads the socket's first line, and then writes `{"question":"versions","drive":"d1","repository":{"owner":"boomdrivedev","name":"sluice"}}`

#### Scenario: No serving process

- **WHEN** nothing answers on the socket
- **THEN** the identity is unreached, naming the socket and that `timber status --page` in a checkout of the repository starts it

### Requirement: The channel's head alone

The lookup SHALL list one release, the head of the channel the binding
names, for the component the binding names or, where it names none, the
component `repository` or the one of the repository's own name. It SHALL
be dated by the move that brought the channel to it, linked to the GitHub
release at the version's tag under the dependency's tag scheme, and carry
the notes that timber gives for that version (C.3, C.4, timber 31, 134).

#### Scenario: The stable channel behind the newest version

- **WHEN** sluice publishes 0.22.0 and 0.22.1 and its `stable` channel's head is 0.22.0
- **THEN** the lookup lists 0.22.0 alone, dated by its move, linked to `https://github.com/boomdrivedev/sluice/releases/tag/v0.22.0`, with its notes

### Requirement: A refusal is unreached

The lookup SHALL answer unreached, with timber's words, where the answer
is `absent`, `refused` or `unreadable`, or the channel's head is; and
where the answer, or the head, is of no form that it reads. It SHALL
never read one of these as a channel that holds no version (43, 55).

#### Scenario: A repository that the drive has nothing of

- **WHEN** timber answers that the drive `d1` holds nothing of boomdrivedev/sluice
- **THEN** sluice is unreached with those words, which name the repository and the drive

#### Scenario: A channel the policy does not declare

- **WHEN** the binding names the channel `beta`, and timber's answer has no place for one of that name
- **THEN** the identity is unreached, saying that nothing has moved `beta` or that the policy declares no such channel

#### Scenario: A forked chain

- **WHEN** the head of sluice's `stable` is refused, naming the claims of a fork, and the head of `beta` is answered
- **THEN** sluice on `stable` is unreached with those words, and sluice on `beta` is listed

### Requirement: Timber alone answers what the binding names for it

A scan SHALL ask the timber lookup alone for an identity whose
dependency channel is a `[[timber]]` entry, while the binding binds it,
and SHALL ask no other release lookup about that identity. Every other
identity SHALL be asked of the lookups the lookup-binding capability
gives it (51, C.3; `dependency-channel`).

#### Scenario: A flake's tool bound to timber

- **WHEN** a flake pins sluice at 0.21.2 and worktrunk, and the binding names sluice for timber's `stable` channel, whose head is 0.22.0
- **THEN** the report holds 0.22.0 for sluice at level minor, attested by `timber`, GitHub is never asked about sluice, and worktrunk's releases come from GitHub

#### Scenario: A binding that names GitHub's lookup alone

- **WHEN** `[binding] release_lookups` names `github-releases` alone
- **THEN** timber is never asked, and the report's release lookups are `github-releases` alone

#### Scenario: A branch named outright beside a timber prefix

- **WHEN** a `[[timber]]` entry names the prefix `pkg:github/boomdrivedev/`, and a `[[git]]` entry names `pkg:github/boomdrivedev/schemas` outright
- **THEN** timber is never asked about schemas

### Requirement: The versions a channel held

For the check, the lookup SHALL answer the versions a channel held: its
head, and each version that says a move of that channel brought the
channel to it. A refusal SHALL be unreached as it is for the head
(`each-pin-on-main-is-on-its-dependency-channel`; timber 33, 105).

#### Scenario: Two promotions of stable

- **WHEN** flume's `stable` moved to `0.31.0` and then to `0.31.2`, and its `beta` moved to `0.32.0`
- **THEN** the lookup answers that `stable` held `0.31.0` and `0.31.2` with its head at `0.31.2`, and not `0.32.0`

### Requirement: The notes of each version of a component

For the bump, the lookup SHALL answer, from one question, a channel's
head, the channel's moves in their order, and the notes of each version
of the same component, one that no channel held among them. Where
another channel of the component is refused, it SHALL say so, since a
version that it held may be missing (55; timber 134).

#### Scenario: Two promotions since the pin

- **WHEN** sluice's `stable` moved to 0.97.5 and then to 0.98.0, and timber gives both versions' notes
- **THEN** the lookup answers the head 0.98.0, with 0.97.5's notes and 0.98.0's, having asked once

#### Scenario: A version held by another channel alone

- **WHEN** sluice's `beta` held 0.97.5 and 0.98.0, and its `stable` moved from 0.97.2 to 0.98.0
- **THEN** the lookup answers 0.97.5's notes among them

#### Scenario: A version whose notes the status leaves out

- **WHEN** `stable` moved to 0.97.5 and then to 0.98.0, and timber's answer gives notes for 0.98.0 alone
- **THEN** 0.97.5's notes are unread, saying that timber's answer carries none for it

#### Scenario: A version that no channel held

- **WHEN** sluice published 0.97.6, no channel moved to it, and `stable` moved from 0.97.5 to 0.98.0
- **THEN** the lookup answers 0.97.6's notes among them

#### Scenario: Another channel refused

- **WHEN** timber answers `stable`'s head and refuses `beta`'s
- **THEN** the lookup answers `stable`'s head, and says that `beta` was refused, with the refusal

### Requirement: A version's notes are read, or unread with why

Notes that timber answers as text SHALL be read, an empty text among
them, which names no step. Notes that timber answers as `absent`,
`refused` or `unreadable`, or in no form that the lookup reads, SHALL be
unread, with timber's words. No notes that are unread SHALL be taken for
notes that name no step (55;
`an-update-lands-with-no-agent-only-where-no-release-asks-a-step-by-hand`).

#### Scenario: An empty text

- **WHEN** timber answers sluice 0.98.0's notes `ok` with an empty text
- **THEN** its notes are read, and name no step

#### Scenario: Absent notes

- **WHEN** timber answers sluice 0.98.0's notes `absent`
- **THEN** its notes are unread, saying that timber holds none for it

#### Scenario: Unreadable notes

- **WHEN** timber answers sluice 0.98.0's notes `unreadable`, since no checkout on the host has named boomdrivedev/sluice
- **THEN** its notes are unread with that reason

### Requirement: timber is asked about the checkout's drive

Each question SHALL name the drive that the command names, by `--drive`,
a capture's configuration or `HEADWATER_DRIVE`, else the drive that keeps
the checkout's repository, else the host's default drive, as weir reads
the host's files, else `local` on a host that has no `host.toml`.
Where weir takes no drive for another reason, each package on a timber
channel SHALL be unreached with weir's words
(`every-tool-takes-its-drive-through-weirs-one-reading-of-host-toml`).

#### Scenario: No drive named

- **WHEN** `headwater bump` runs in a checkout of `acme/web`, which the host's drive `d1` keeps, with no `--drive` and no `HEADWATER_DRIVE`
- **THEN** timber is asked about the drive `d1`

#### Scenario: A drive named

- **WHEN** `headwater check --drive d2` runs in the same checkout
- **THEN** timber is asked about the drive `d2`

#### Scenario: A host with no drive of its own

- **WHEN** a command names no drive on a host that has no `host.toml`
- **THEN** timber is asked about the drive `local`

#### Scenario: Two drives keep the repository

- **WHEN** the host's drives `d1` and `d2` both keep `acme/web`, and a command in its checkout names no drive
- **THEN** each package on a timber channel is unreached, naming both drives, and timber is not asked

### Requirement: A timber that does not know the question is unreached

The lookup SHALL ask only where the serving process's first line names
timber and a protocol of 8 or later. Otherwise each identity SHALL be
unreached, naming the protocol that answered and that a newer timber is
needed.

#### Scenario: An older timber

- **WHEN** the serving process's first line is `{"hello":"timber","protocol":7}`
- **THEN** sluice is unreached, saying that this timber speaks protocol 7, that headwater needs 8 or later, and to update timber, and no question is written

### Requirement: A channel that nothing has moved is unread

timber gives no place to a channel that nothing has moved, whether or not
the policy declares it. Where the answer has no place for the channel the
binding names, the identity SHALL be unreached, saying that nothing has
moved that channel yet, or that the policy declares none of that name.

#### Scenario: A channel's name misspelt

- **WHEN** the binding names sluice for the channel `stabel`, and timber's answer gives `beta` and `stable`
- **THEN** sluice is unreached, saying that nothing has moved `stabel` or that no channel has that name, and naming `beta` and `stable`

### Requirement: The producer's policy says whether an unmoved channel is declared

For a check or a bump, where timber's answer has no place for the channel,
headwater SHALL read `.config/timber.toml` on the producer's default
branch, through `gh` signed in as the asker, sending the repository and
that path alone. Where the policy declares the channel for the component,
the channel SHALL be one that held no version; else unreached, saying why.

#### Scenario: What a policy declares

- **WHEN** a policy that names no component has the table `[channels."alpha/*"]` and an installation `prod` whose policy is `manual`
- **THEN** it declares `beta` and `stable`, which timber gives each component, `alpha/x` and `prod`, and not `stabel`

#### Scenario: A component the policy does not name

- **WHEN** the binding names the component `stie`, and the policy names `flume` and `site`
- **THEN** the channel is unreached, saying that the policy declares no component `stie`, and naming the two

#### Scenario: A policy that cannot be read

- **WHEN** `gh` is not signed in
- **THEN** the channel is unreached, saying that nothing has moved it or that the policy declares none of that name, and that the policy could not be read, with the words of `gh`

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
the repository whose checkout timber reads it through, and the command
there that lets it, `timber status --page`.

#### Scenario: An index that timber could not read

- **WHEN** timber answers for sluice 0.97.5 that its word is unreadable, with `the store did not answer`, and that 0.98.0, `stable`'s head, holds no breaking change
- **THEN** the lookup lists 0.98.0, and gives 0.97.5 beside it as unread, with `the store did not answer`

#### Scenario: An unknown form

- **WHEN** timber's answer gives, for sluice 0.98.0, the text `perhaps` where it says whether the version breaks something
- **THEN** the lookup gives 0.98.0 as unread, naming `perhaps`

#### Scenario: A repository with no checkout on the computer

- **WHEN** timber answers of 0.98.0 that no command run in a checkout of acme/app on this host has named it
- **THEN** the reason gives those words, and says to run `timber status --page` in a checkout of acme/app on the computer where headwater runs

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
