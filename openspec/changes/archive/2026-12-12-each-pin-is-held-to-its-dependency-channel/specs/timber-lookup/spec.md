## MODIFIED Requirements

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

## ADDED Requirements

### Requirement: The versions a channel held

For the check, the lookup SHALL answer the versions a channel held: the
version its head moved it to and the version each promotion of its chain
moved it to. An empty channel SHALL have held none, and a refusal SHALL
be unreached as it is for the head (`each-pin-on-main-is-on-its-dependency-channel`;
timber 33, 105).

#### Scenario: Two promotions of stable

- **WHEN** flume's `stable` was promoted to `0.31.0` and then `0.31.2`, and its `beta` is empty
- **THEN** the lookup answers that `stable` held `0.31.0` and `0.31.2` with its head at `0.31.2`, and that `beta` held none
