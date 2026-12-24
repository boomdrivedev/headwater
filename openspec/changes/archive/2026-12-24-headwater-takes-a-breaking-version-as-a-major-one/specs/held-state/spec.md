# Spec Delta

## ADDED Requirements

### Requirement: A kept release keeps the versions that break something

A `Scanned` event SHALL give, among the facts that upstream states of a
release, as `breaking`, each version newer than the pin and not newer
than the release that its lookup says breaks something, and no such fact
where there is none; and SHALL give the release's level as a report does.
It SHALL hold no line of their notes
(`a-headwater-scan-keeps-its-findings-as-one-event-without-notes`).

#### Scenario: The event of a break

- **WHEN** a scan of sluice pinned at 0.97.2 is answered 0.98.0, with 0.90.0 and 0.97.5 as versions that break something
- **THEN** the event gives 0.98.0 at level major with the upstream fact `breaking` `["0.97.5"]`, and holds no text of 0.97.5's notes

#### Scenario: No break

- **WHEN** a scan is answered with no version that breaks something
- **THEN** the event gives its releases with no upstream fact `breaking`

### Requirement: A kept break stands while timber does not answer

A release that a report gives from a kept answer SHALL have the level and
the `breaking_changes` that the answer's versions give against the pin now, and
its upstream facts SHALL NOT hold `breaking` (64).

#### Scenario: timber unreached after a break was read

- **WHEN** a run was answered 0.98.0 of sluice with 0.97.5 as a version that breaks something, and in the next run nothing answers at timber's socket
- **THEN** sluice is unread, and its report holds 0.98.0 at level major, naming 0.97.5

#### Scenario: A pin past the break

- **WHEN** the checkout then pins sluice at 0.97.5, and nothing answers
- **THEN** its report holds 0.98.0 at level minor, with no break

### Requirement: The notes of a version that breaks something are kept on the host

The notes that a scan reads of a version that breaks something SHALL be
kept on the host as a listed release's are, and a kept answer SHALL give
that version's lines from them. Where the host keeps none, the version
SHALL be given as unread, saying so (54, 55, C.6).

#### Scenario: The host that read them

- **WHEN** a run read 0.97.5's notes from timber as those of a version that breaks something, and in the next run timber does not answer
- **THEN** the report gives 0.97.5's line

#### Scenario: Another host

- **WHEN** a second host of the drive, which keeps no notes of sluice, gives its report from that kept answer
- **THEN** its report holds the release at level major, and gives 0.97.5 as unread, saying this host keeps none of its notes
