## RENAMED Requirements

- FROM: `### Requirement: The binding gives each identity one lookup`
- TO: `### Requirement: Timber alone answers what the binding names for it`

## MODIFIED Requirements

### Requirement: Timber alone answers what the binding names for it

A scan SHALL ask the timber lookup alone for an identity the binding names
for it, while the binding binds it, and SHALL ask no other release lookup
about that identity. Every other identity SHALL be asked of the lookups
the lookup-binding capability gives it (51, C.3).

#### Scenario: A flake's tool bound to timber

- **WHEN** a flake pins sluice at 0.21.2 and worktrunk, and the binding names sluice for timber's `stable` channel, whose head is 0.22.0
- **THEN** the report holds 0.22.0 for sluice at level minor, attested by `timber`, GitHub is never asked about sluice, and worktrunk's releases come from GitHub

#### Scenario: A binding that names GitHub's lookup alone

- **WHEN** `[binding] release_lookups` names `github-releases` alone
- **THEN** timber is never asked, and the report's release lookups are `github-releases` alone
