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
