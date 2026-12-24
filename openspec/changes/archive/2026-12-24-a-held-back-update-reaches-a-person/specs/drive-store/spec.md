# Spec Delta

## ADDED Requirements

### Requirement: The store answers which runs could not read a version

The store SHALL give, for an identity and a lookup, over every repository
of the drive: each run that could not read whether a version holds a
breaking change, with the version and when it was asked; and each
repository's last answer. It SHALL read them from the `Scanned` events it
holds, whichever build of headwater wrote them, in whatever order they
came, and SHALL add no event and no property to its schema (30, 64).

#### Scenario: Two repositories of one drive

- **WHEN** a run for `acme/infra` could not read sluice 0.97.5 at 09:00, and one for `acme/web-app` could not at 10:00
- **THEN** the store gives both for sluice and `timber`, each with its repository, 0.97.5 and its time

#### Scenario: Events that came in another order

- **WHEN** the event of 10:00 is recorded before the event of 09:00
- **THEN** the store gives the same

#### Scenario: Several versions in one run

- **WHEN** one run could not read 0.97.5, 0.97.6 and 0.98.0
- **THEN** the store gives each of the three at that run's time

#### Scenario: A lookup that was not reached

- **WHEN** a run found nothing answering at timber's address
- **THEN** the store gives no version for that run

#### Scenario: Events from before this requirement

- **WHEN** a store holds a `Scanned` event of an older headwater whose lookup failed with `0.98.0 is not offered: timber could not say whether 0.97.5 holds a breaking change: the store did not answer. You can also read what changed and move the pin by hand`
- **THEN** the store gives 0.97.5 at that lookup's time
