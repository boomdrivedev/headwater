## MODIFIED Requirements

### Requirement: One form, derived the same way every time

A report SHALL name the revision of headwater that derived it, the
repository state, when it was asked, the dependency descriptions and
lookups it bound, and SHALL be the same, field for field, for the same
reading, answers and options (32, 35).

#### Scenario: Derived twice

- **WHEN** one reading and one set of answers are derived twice with the same options
- **THEN** the two reports are equal

#### Scenario: The revision that derived it

- **WHEN** `headwater scan --json` reads a checkout
- **THEN** the report's `headwater` is the revision that the same binary's `headwater --version` names, and no version
