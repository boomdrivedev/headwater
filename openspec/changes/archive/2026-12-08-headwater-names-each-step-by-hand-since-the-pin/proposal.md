## Why

An update place lands with no agent only where no release from the pin
up to the new one names a step that a host takes by hand
(`an-update-lands-with-no-agent-only-where-no-release-asks-a-step-by-hand`).
Each release of the family names each such step in its notes, under the
heading `Moving a host` (`each-release-names-each-tools-least-version`),
and a repository's checks can pass while a step is not met: crew v0.72.0
asked a host to link its drives, and swancloud's checks passed without
it. A millpond rule can send a release to the kind that lands with no
agent only by its capture's facts, and today no capture names a step. The
capture of sluice 0.98.0 against a pin of 0.97.2 gives 0.98.0's notes
alone, so a step that 0.97.5 named is lost.

## What Changes

- **The steps a release's notes name.** headwater reads each item under
  a heading `Moving a host` of a release's notes as one step that a host
  takes by hand, given as upstream wrote the item. Notes with no such
  heading, or whose section says that a host takes no step by hand, name
  none. headwater reads them from the notes whole, rewords none, and no
  model reads them (11, 12).
- **Each newer release's steps since the pin.** Each release newer than
  its dependency's pin carries `host_steps`: each step that the notes of
  each release from the pin up to it name, oldest release first, with the
  release and the notes lookup that name it, and each release in that
  span whose notes are unread, with the reason (55). The span is every
  release a lookup lists newer than the pin and not newer than the
  release, by the version order (6), a prerelease the report leaves out
  and a withdrawn release among them. The steps stand apart from the
  release's facts, which headwater reads from no notes (71), and from the
  facts a lookup gives as upstream states them (72).
- **The fact in the capture.** Each capture carries the fact
  `host-steps`: each step once, in its order; `unread` where the notes of
  any release in its span are unread; and `none` otherwise, never a list
  of no values. Its `release.json` gives `host_steps` whole, for the
  agent that finds a step met, carries it or stops short.

Out of scope, each waiting on a later change or on none:

- The default rules that send a release whose `host-steps` is not `none`
  to an agent's work, and the agent stage of the kind `headwater/bump`
  that finds a step met, carries it or stops short to the drive's ops
  (`headwaters-plugin-carries-the-whole-update-path-as-one-package`). They
  wait on the change `headwaters-plugin-carries-the-bump-kind`, which
  reads this fact.
- Ending an earlier update of the same dependency that has not landed
  when a later release's update starts: the kind's and flume's, with the
  same change. headwater's part is that each capture reads from the pin,
  so a later capture names each step that an earlier one names.
- A brief's steps: briefs wait on plan step H4, and a brief names no step
  a fixer must take (27).
- The text for a person names no step: it gives the notes, which name
  them. No change is planned for it.
- A step named in any form but the family's section. An ecosystem whose
  releases name no such step names none, and a major release goes to an
  agent's work by the drive's rule.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `scan-report`: each release newer than its pin carries the steps that
  a host takes by hand, named by the notes of each release from the pin
  up to it, and each release in that span whose notes are unread.
- `release-captures`: each capture carries the fact `host-steps`, and its
  `release.json` the steps whole.

## Impact

- `crates/headwater-core`: a module `host_steps.rs`, which reads the
  steps of one release's notes and gives the fact's value, and
  `report.rs`, which gives each newer release its `host_steps`. The
  report only gains a field (35).
- `plugins/boomdrive`: the fact `host-steps` in each offer.
- `Cargo.toml`, `crates/headwater-core/Cargo.toml` and `Cargo.lock`:
  `proptest` as a dev-dependency, for the one property test of the
  section's reading (`a-rule-over-every-input-is-one-property-test`).
- The site's how-it-fits page and the README.
- No lookup is asked anything new: the notes are those the release
  lookups already give with each release they list.
