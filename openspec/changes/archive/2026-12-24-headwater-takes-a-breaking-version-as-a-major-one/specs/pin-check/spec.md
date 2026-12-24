# Spec Delta

## ADDED Requirements

### Requirement: The check says why a newer version is not offered

Where a pin's timber channel is at a newer version, and timber could not
read whether a version since the pin, up to that one, holds a breaking
change, the check SHALL give, beside the pin's verdict, the reason that a
scan gives, in its text and as `not_offered` in its JSON. It SHALL change
no verdict and no exit.

#### Scenario: A version that timber cannot read

- **WHEN** sluice is pinned at 0.97.2, which `stable` held, `stable`'s head is 0.98.0, and timber could not read of 0.98.0, with `the store did not answer`
- **THEN** the pin is held, the text gives under its line that 0.98.0 is not offered and `the store did not answer`, and the check exits 0

#### Scenario: A pin at the head

- **WHEN** sluice is pinned at 0.98.0, `stable`'s head, in the same case
- **THEN** the check gives the pin's line alone
