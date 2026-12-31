# Proposal

## Why

`headwater check` judges every pin of a checkout alike, so a repository whose main already holds one refused pin cannot require the check: each change would be red for a pin it did not bring. The rule asks for less: the check "refuses a pin that the change brings, and only reports one that the branch holds already" (`dependency-channels-are-named-in-headwater-and-checked-in-the-merge-gate`, point 3).

## What Changes

- `headwater check --base <revision>`, a flag and no settings key. A pin that the base holds at the same version is given with its verdict and fails nothing. A pin that is new or that moved is held to its channel as today. Without the flag, the verdicts and the exits stay as they are.
- The base is read from git's objects alone: no checkout, no fetch. A revision that git cannot read ends the check at exit 2, naming it.
- The JSON says of each pin whether it is new, moved (and from what) or held by the base, and whether it fails the check.
- The text gives the pins that fail the check first, with and without `--base`.
- A change of `.config/headwater.toml` lets no pin through unnamed. Where the change moves a producer to another channel, each pin of it counts as new. Where it takes a producer out, each pin of it is held to the channel that the base names, and one that stood counts as new. Where it takes a dependency description out, the check still reads what that description reads. Each such change of the settings is named.
- A first settings file, or an entry for a producer that the base names nowhere, makes no standing pin new, so a repository can require the check from its first day.

Out of scope, each unchanged here:

- Whether main may name a bolt's channel, `alpha/<name>`, and whether a producer may leave the settings at all: design rules both (design.md, "What design must rule").
- The words and the verdict for a producer that never released on its channel: `unreached`, and red where the pin is new, until design rules it.
- `--channel <name>` (point 5 of the rule), the pass of a fix build (point 3, its last sentence), and the commits of Actions and npm locks as pins: later changes of their own.
- Any repository's gate that calls the flag.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `pin-check`: the check takes a base, tells a pin that stood there from one that the change brings, names the changes of the settings, and gives the failing pins first.

## Impact

- `crates/headwater-core`: `files.rs` (a view of a revision's files), `reading.rs`, `config.rs`, `check.rs`.
- `crates/headwater-command`: `check.rs`, `command.rs`.
- README, CLAUDE.md, the site's page "How it works", and record 0036.
- `headwater check --json` gains fields, all of them only with `--base`. No stored event and no published schema changes. `scan`, `capture` and `bump` behave as before.
