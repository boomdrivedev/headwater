## Why

headwater keeps no held state, so every run reaches the release lookups
of every tier, whatever its cadence. A repository that watches one
dependency every day and the rest every week spends the same lookups on
the rest each day, and the update path's scheduled runs (millpond's
adapter, a repository's CI) multiply it. This change keeps the held
state in the clone's git directory (C.6) and has each run reach the
release lookups of the tiers that are due and of no others (15), so a
tier's cadence decides how often its sources are asked.

## What Changes

- **The held state (A.7, B.6, C.6).** headwater keeps, under
  `<git common dir>/headwater/`, each release lookup's last answer for
  each identity with its time, a failure kept beside the last answer
  and never erasing it (64), and each identity's newest scan and last
  complete scan. It is kept by identity and lookup, never by repository
  state (63), so every worktree of the clone shares it (28, 50). A write
  is all or nothing and succeeds only at the version read; two runs at
  once leave it as if one ran after the other, the later answer winning
  (30, 49). Deleted, it is rebuilt by the next run (29).
- **Due tiers.** A tier is due where one of its dependencies was never
  scanned, its newest scan was incomplete, or its cadence has passed
  since the start of its last complete scan (vocabulary: due). A tier
  that names a dependency another tier names alike stays due (57). A run
  reaches the release lookups of the due tiers' dependencies, and of the
  unplaced ones, and of no others (15). A scan that a release lookup or
  advisory lookup did not answer leaves its tier due (16); a dependency
  known to no lookup never does (58).
- **Every tier is still reported.** A tier that is not due is reported
  from the lookups' last answers held, each with its time. Each tier
  says when its newest scan was made, when its last complete scan began,
  whether it is due and when it falls due (17). A lookup that fails
  gives its last answer and that answer's time beside the failure (64,
  S15).
- **The cadence's spelling.** A cadence is a whole number of hours,
  days or weeks, `12h`, `1d`, `2w`. A tiers declaration that gives any
  other is refused, with why, and read as no file (C.7). **BREAKING** for
  a file whose cadence was spelt otherwise, which no version before this
  one read.
- **The surfaces.** `headwater scan` and `headwater capture` both scan
  what is due. The text for a person gives each tier's scan times and
  whether it is due; the JSON form gains those fields and each lookup's
  answer time, and loses none (35). The capture still offers one capture
  for every newer release in every tier, a tier not due from its held
  answers, so millpond still lands each once by its key (S6).

Advisory lookups are not narrowed: every run still asks the bound
advisory lookup about every known pin, whichever tiers it covers (59), in
one batched request.

Out of scope, each waiting on a later change:

- A scan of a named tier whether or not it is due (15, second sentence),
  and asking what headwater holds with no lookup reached (17, I5), with
  its dependencies not yet looked for, wait on `headwater overview` and
  the scan's tier argument, plan step H4.
- Keeping an advisory lookup's last answer beside its failure (64 for
  advisory lookups), which waits on the held advisories, plan step H4.
- Acknowledgements (A.5), the part of the held state that cannot be
  discarded (29), wait on `headwater ack`, plan step H4.
- One held state shared by clones on several hosts (statement section
  10, first question) waits on the statement's answer to it; until then
  each clone keeps its own (C.6).

## Capabilities

### New Capabilities

- `held-state`: the store of C.6, where it is kept, what it holds by
  identity and lookup, how a write is all or nothing and two runs at
  once are serialised, that a failure never erases a last answer, and
  that it can be discarded and rebuilt.
- `due-tiers`: when a tier is due, what a run reaches by it, what leaves
  a tier due, and what a report says of each tier's scans.

### Modified Capabilities

- `tiers-declaration`: a cadence's spelling, and a file refused where a
  cadence is spelt otherwise.
- `scan-report`: a dependency of a tier not asked is reported from its
  held answers, and a lookup that fails gives its last answer and that
  answer's time beside the failure.
- `command-line`: `headwater scan` scans what is due and reports every
  tier; the text gives each tier's scan times and whether it is due.
- `release-captures`: a run scans what is due, and offers the releases
  of a tier not due from its held answers.

## Impact

- `crates/headwater-core`: the cadence's parse (`config.rs`); a new
  `held.rs` for the held state, what a scan records and when a tier is
  due; a new `store.rs` for the store's seam, its git directory profile
  and its fake; the derivation (`report.rs`), whose answers carry their
  times and a held answer beside a failure, and whose tiers carry their
  scans. `proptest` becomes a dev-dependency, for the due rule's
  property test.
- `crates/headwater`: the scan reads the store, asks the due tiers'
  release lookups, records the answers and writes the store; the text
  gives each tier's scans.
- `plugins/boomdrive`: none in code; its run goes through the same scan.
- A file the clone keeps outside its content:
  `<git common dir>/headwater/held.json` and its lock.
- The site's how-it-works and roadmap pages, the README and CLAUDE.md,
  and a record in `docs/adr/` for where and how the held state is kept.
