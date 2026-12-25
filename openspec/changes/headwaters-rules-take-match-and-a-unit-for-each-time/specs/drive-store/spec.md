# Spec Delta

## MODIFIED Requirements

### Requirement: The store opens as the cloud speaks it

headwater SHALL open each store with the names of the events it lists as
spoken and the generated check, so a commit of an event not listed, or
that fails its check, is refused whole on the host before the store
takes it (`weir-residents-commit-checks-each-event-as-the-cloud-speaks-its-store`).
Each listed event SHALL be one the schema holds.

#### Scenario: An event its check refuses

- **WHEN** an `Acknowledged` event whose word is `forgotten` is committed
- **THEN** the commit is refused naming the event and the reason, and the store holds none of the commit's events

#### Scenario: The spoken versions

- **WHEN** the events headwater lists as spoken are read beside the events of the generated Rust
- **THEN** they are `v1.Scanned` and `v1.Acknowledged`, and each is one of them
