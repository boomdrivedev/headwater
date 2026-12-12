## ADDED Requirements

### Requirement: The revision the lock records

Each declaration SHALL carry the commit its lock node records as its
locked `rev`, whatever its pin, so a branch can be asked about it; and
none where the node records none (C.2; `pin`).

#### Scenario: An input on a branch

- **WHEN** the input `schemas` records the ref `stable` and the locked `rev` `1a77e0c4d2b3f6a7e8c9d0b1a2f3e4d5c6b7a8f9`
- **THEN** its pin is unknown, naming `stable`, and its declaration carries the revision `1a77e0c4d2b3f6a7e8c9d0b1a2f3e4d5c6b7a8f9`

#### Scenario: An input at a tag

- **WHEN** the input `sluice` records the ref `v0.97.2` and the locked `rev` `5b1f0a2e3c4d5e6f7a8b9c0d1e2f3a4b5c6d7e8f`
- **THEN** its pin is `0.97.2`, and its declaration carries the revision `5b1f0a2e3c4d5e6f7a8b9c0d1e2f3a4b5c6d7e8f`
