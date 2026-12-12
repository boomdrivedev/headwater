## MODIFIED Requirements

### Requirement: The command reads a parameters file and a checkout

`headwater bump <params>` SHALL read the parameters file that its one
argument names, and the checkout that `--repo` names, else the current
directory. It SHALL reach no lookup but the dependency channel of a
dependency it is about to move, and SHALL change no file outside the
checkout (66; section 9;
`dependency-channels-are-named-in-headwater-and-checked-in-the-merge-gate`).

#### Scenario: A bump in the place

- **WHEN** flume runs `headwater bump /places/bump--a/params` in a place's checkout whose `.config/headwater.toml` names no dependency channel
- **THEN** the bump reads that parameters file and the place's checkout, and asks no lookup

#### Scenario: A bump of a producer on a timber channel

- **WHEN** the parameters name sluice 0.98.0 and react 19.0.0, and the binding names sluice for timber's `stable` and names react on no channel
- **THEN** the bump asks timber for `stable`'s head of sluice alone, and asks nothing about react

## ADDED Requirements

### Requirement: A dependency moves only to its dependency channel's head

Before it moves a dependency that has a dependency channel, the bump
SHALL ask the channel's head, and SHALL move it only where the release
the parameters name is that head: a timber channel's head version, by
the dependency's version rules, or a branch's head commit. Otherwise it
SHALL name the dependency not moved, with the head or why the channel
was not reached
(`dependency-channels-are-named-in-headwater-and-checked-in-the-merge-gate`).

#### Scenario: The head of stable

- **WHEN** the parameters name sluice 0.98.0, the binding names sluice for timber's `stable`, and `stable`'s head is 0.98.0
- **THEN** the bump moves sluice to 0.98.0

#### Scenario: A channel that has moved since the capture

- **WHEN** the parameters name sluice 0.98.0, and `stable` was moved back to 0.97.5 after the capture
- **THEN** the bump moves nothing for sluice, naming it not moved since `stable`'s head is 0.97.5, and exits 1

#### Scenario: A channel that cannot be asked

- **WHEN** the parameters name sluice 0.98.0, the binding names sluice for timber's `stable`, and nothing answers at timber's address
- **THEN** the bump moves nothing for sluice, naming it not moved with the address, and goes on with the next dependency

#### Scenario: A release the checkout already pins

- **WHEN** the checkout pins sluice at 0.98.0, and the parameters name sluice 0.98.0
- **THEN** the bump says that the checkout pins sluice at 0.98.0, and asks no channel about sluice
