## ADDED Requirements

### Requirement: The steps by hand since the pin travel in the offer

Each capture SHALL carry, among its facts, `host-steps`: `unread` where
the notes of any release from the pin up to its release are unread; else
each step those notes name, once, in its order; else `none`, never a
list of no values. Its `release.json` SHALL give the release's
`host_steps` whole (weir C.9;
`an-update-lands-with-no-agent-only-where-no-release-asks-a-step-by-hand`).

#### Scenario: A step named before the release captured

- **WHEN** a flake pins sluice at 0.97.2, 0.97.5's notes name the step `Move queue.toml to sluice.toml on each host.`, and 0.98.0's say that a host takes no step by hand
- **THEN** the captures of 0.97.5 and 0.98.0 each carry `host-steps` `["Move queue.toml to sluice.toml on each host."]`, and the pack finds no breach

#### Scenario: No release since the pin names a step

- **WHEN** a flake pins sluice at 0.97.2, and neither 0.97.5's notes nor 0.98.0's name a step
- **THEN** both captures carry `host-steps` `none`, and the pack finds no breach

#### Scenario: Notes unread beside a step

- **WHEN** a flake pins sluice at 0.97.2, 0.97.5's notes are unread with `HTTP 502`, and 0.98.0's name one step
- **THEN** the capture of 0.98.0 carries `host-steps` `unread`, and its `release.json` gives 0.98.0's step and 0.97.5's notes as unread with `HTTP 502`

#### Scenario: A release no notes lookup reads

- **WHEN** `react` is pinned at `18.3.1`, and npm alone lists `19.0.0`, with no notes
- **THEN** the capture of `19.0.0` carries `host-steps` `none`
