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

## ADDED Requirements

### Requirement: A write is held whole to its version

headwater SHALL hold the JSON of each event that it writes to the event's
version, as the schema gives it, before it reads the JSON as that event.
It SHALL refuse a property that the version lacks, at any depth, naming
the event and the reason, and SHALL write nothing. A read of an event
that a store gave SHALL leave such a property out.

#### Scenario: A property that the version lacks

- **WHEN** a `v1.Scanned` that its version takes is to be written with one property more, `mood`
- **THEN** the write is refused, saying that `v1.Scanned` is refused and why

#### Scenario: The same property in a read

- **WHEN** a store gives that `v1.Scanned`
- **THEN** it is read, without `mood`
