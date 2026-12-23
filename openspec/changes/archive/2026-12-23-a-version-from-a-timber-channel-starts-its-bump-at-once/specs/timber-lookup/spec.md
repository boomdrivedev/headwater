# Spec Delta

## ADDED Requirements

### Requirement: The notes of each version a component's channels held

For the bump, the lookup SHALL answer, from one status, a channel's head
and the notes of each version that any channel of the same component
held, as that status carries them. Notes timber could not render, or
carries none of for such a version, SHALL be unread with the reason, and
a refusal of the channel SHALL be unreached as it is for the head (55;
timber 134).

#### Scenario: Two promotions since the pin

- **WHEN** sluice's `stable` was promoted to 0.97.5 and then to 0.98.0, and timber's status carries both versions' notes
- **THEN** the lookup answers the head 0.98.0, with 0.97.5's notes and 0.98.0's, having asked for the status once

#### Scenario: A version held by another channel alone

- **WHEN** sluice's `beta` held 0.97.5 and 0.98.0, and its `stable` moved from 0.97.2 to 0.98.0
- **THEN** the lookup answers 0.97.5's notes among them

#### Scenario: A version whose notes the status leaves out

- **WHEN** the chain promoted `stable` to 0.97.5 and then 0.98.0, and the status carries 0.98.0's notes alone
- **THEN** 0.97.5's notes are unread, saying timber's status carries none for it

#### Scenario: Another channel refused

- **WHEN** the status answers `stable`'s chain and refuses `beta`'s
- **THEN** the lookup answers `stable`'s head, and says the notes of the versions `beta` held are unread, with the refusal
