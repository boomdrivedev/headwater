# Proposal

## Why

Where timber cannot say whether a version after the pin holds a breaking
change, headwater offers no release at or past that version. It says so
only as a failure of its run, which reaches no person, so a security fix
can wait there unseen
(`a-version-that-timber-calls-breaking-is-offered-as-a-major-one@e65fc1c1e75a`:
headwater never reads silence as a no).

## What Changes

- A security fix past a version that timber cannot read is offered at
  once, to a person at high priority, with the reason.
- Any other release that is held back is offered once a day has passed
  since the first run that could not read the version, over every host and
  repository of the drive. A read that failed once says nothing.
- Such an offer has the level `undecided`, whatever part of the version
  changed, so the default rules send it to a person as they stand:
  `release-advisory` where an advisory names a pin, `release-to-a-person`
  otherwise. No rule is added, and no fact marks it.
- It is offered once for each version of each package, under a key of its
  own, so that the ordinary offer still comes once the version can be read,
  as what the versions then say.
- Its words give the reason and two ways out, each a command to paste: let
  timber read the version, or move the pin by hand.
- The way out that headwater names today, `timber status`, does not let
  timber read a version. It becomes `timber status --page`, which does.
- A scan's JSON gives the release held back, since when, and why, as
  `held_back`. The time stands there as `first_unread_at`
  (`a-recorded-time-is-rfc-3339-in-a-field-named-at@3033ec0a79ec`).

Unchanged: the package is unread and fails the run while the version cannot
be read, no bump starts for it, and advisories that could not be read stay
`unread`, never `none`.

## New names

| name | where | what it is |
|---|---|---|
| `held_back` | a dependency in the scan's JSON | the release held back, the lookup, the versions it could not read with each reason, and since when |
| `first_unread_at` | `held_back` in the scan's JSON | when a run of the drive first could not read one of the versions that it names |
| `held-back` | the last part of a capture's key | sets the offer of a held-back release apart from the ordinary one |
| `unread_versions` | a table of headwater's store | each ask that could not read a version, built from the events already there |

## Out of scope

- A bump of a held-back release. It stays held back, as record 0028 (D5)
  decides, and waits on no later change.
- An advisory lookup that knows a GitHub repository's identity. OSV knows
  none, and timber answers for GitHub identities alone, so today no
  package on a timber channel has an advisory. The offer at once is built
  and tested here, and first acts when such a lookup is bound.
- A second word where an advisory is published after the first one was
  offered. Ordinary captures have the same limit.
- A change to timber, so that it can read a version with no checkout.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `scan-report`: a release held back is given apart from the newer ones, at
  the level undecided, with since when.
- `drive-store`: the store answers since when a version could not be read,
  over the drive's repositories, from the events it holds.
- `release-captures`: when a held-back release is offered, its key, its
  level and its words.
- `timber-lookup`: the reason names the command that lets timber read a
  version.

## Impact

- `crates/headwater-core` (`breaking_changes.rs`, `held.rs`, `report.rs`,
  `drive.rs`, `store.rs` and its suite), `crates/headwater-store`
  (`open.rs`, `drive_store.rs`), `crates/headwater-lookups` (`timber.rs`),
  `crates/headwater` (`scan.rs`) and `plugins/boomdrive` (`lib.rs`).
- The store's schema does not change: no event and no property is added. An
  older headwater reads and writes the store as it does today.
- `plugins/boomdrive/rules.toml` does not change.
- A record in `docs/adr/`, the site's pages, the README and CLAUDE.md.
