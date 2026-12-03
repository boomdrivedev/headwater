## ADDED Requirements

### Requirement: The binding names the advisory lookups

`[binding] advisory_lookups` SHALL name the advisory lookups bound. Where
it is absent, every advisory lookup that knows one of the repository's
identities SHALL be bound; where it names none, no advisory lookup SHALL
be bound (51, 67, C.7).

#### Scenario: No advisory lookups named

- **WHEN** `.config/headwater.toml` holds no `advisory_lookups`
- **THEN** the binding binds the advisory lookup `osv`

#### Scenario: An empty list

- **WHEN** `[binding] advisory_lookups = []`
- **THEN** the binding binds no advisory lookup
