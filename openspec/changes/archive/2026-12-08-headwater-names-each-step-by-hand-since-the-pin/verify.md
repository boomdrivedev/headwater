# Verify: headwater-names-each-step-by-hand-since-the-pin

The report on this change as the branch
`change/headwater-names-each-step-by-hand-since-the-pin` holds it at
7a5b905, which takes in the bolt `bolt/headwaters-plugin-carries-the-update-path`
at 86006e0. The whole checks pass, every task is done, the change
validates strictly, and every requirement and scenario of its two specs
is met by the work.

## The whole checks

Run once at 7a5b905 on 2026-12-08, both layers in one run:
`devenv shell -- moon run ':#check-static' ':#check-fast'`. The tasks of
`check-static`, the layer `.config/sluice.toml` requires of `main` and
every bolt, are each also of `check-fast`, so the run is the fast layer
whole: 27 tasks completed (2 cached: `nix:lint`, `nix:typecheck`), none
failed.

| project | tasks |
|---|---|
| `core` | format, lint, typecheck, test |
| `lookups` | format, lint, typecheck, test |
| `cli` | format, lint, typecheck, test |
| `plugin-boomdrive` | format, lint, typecheck, test |
| `nix` | lint, typecheck |
| `site` | install, format, lint, typecheck, build |
| `root` | format, toolchain, versions, release |

Every test of every suite passed, 252 in all and none failed:

| project | suite | passed |
|---|---|---|
| `core` | unit tests | 126 |
| `core` | `tests/host_steps.rs` | 2 |
| `core` | `tests/reading.rs` | 7 |
| `core` | `tests/report.rs` | 28 |
| `lookups` | unit tests | 8 |
| `lookups` | `tests/lookups.rs` | 36 |
| `cli` | `tests/bump.rs` | 2 |
| `cli` | `tests/scan.rs` | 14 |
| `plugin-boomdrive` | `tests/bump.rs` | 9 |
| `plugin-boomdrive` | `tests/bump_run.rs` | 4 |
| `plugin-boomdrive` | `tests/capture.rs` | 12 |
| `plugin-boomdrive` | `tests/kind.rs` | 1 |
| `plugin-boomdrive` | `tests/rules.rs` | 3 |

Each test a task names is in those suites and passed with them:
`moving_a_host_names_each_item_as_a_step` and
`the_host_steps_fact_is_unread_first_then_the_steps_then_none` in
`core`'s `tests/host_steps.rs`;
`steps_since_the_pin_a_step_named_before_the_newest`,
`steps_since_the_pin_none`, `steps_since_the_pin_a_prerelease_left_out`,
`steps_since_the_pin_an_undecided_release_in_none`,
`steps_since_the_pin_a_portion_never_hides_one` and
`fifty_five_unread_notes_in_the_span_are_named` in `core`'s
`tests/report.rs`; and
`host_steps_a_step_named_before_the_release_travels_in_both_offers`,
`host_steps_none_where_no_release_since_the_pin_names_one`,
`host_steps_unread_beside_a_step` and
`host_steps_none_for_a_release_no_notes_lookup_reads` in
`plugin-boomdrive`'s `tests/capture.rs`.

## OpenSpec

- `devenv shell -- openspec instructions apply --change headwater-names-each-step-by-hand-since-the-pin --json`:
  state `all_done`, 10 of 10 tasks complete, none remaining.
- `devenv shell -- openspec validate headwater-names-each-step-by-hand-since-the-pin --strict`:
  `Change 'headwater-names-each-step-by-hand-since-the-pin' is valid`,
  exit 0.

## Each spec against the work

### `scan-report` (modified)

- **A release's notes name each step a host takes by hand.**
  `crates/headwater-core/src/host_steps.rs`'s `steps_named` opens a
  section at a heading of one to six `#` and a space whose text, trimmed,
  is `Moving a host` in any ASCII case, ends it at the next heading, and
  names each unindented `- `, `* ` or `+ ` item as written, its `\r` and
  trailing whitespace dropped; prose and indented lines name none. The
  property test `moving_a_host_names_each_item_as_a_step` generates
  sections, prose, the family's no-step line, indented items, heading
  levels and cases, and LF or CRLF.
  - *The family's section with one step*: `notes_naming(MOVE_QUEUE)` in
    `tests/report.rs` is that section between `### Features` and
    `### Tools`, the step carrying its commit link, and
    `steps_since_the_pin_a_step_named_before_the_newest` finds it named
    whole: met.
  - *A section that says no step is taken*: `naming_no_step()` is that
    section, and 0.98.0 names no step in the same test: met.
  - *The section past a portion*: `report.rs`'s `release_steps` reads
    each account's `NotesAnswer` before `Context::release` cuts a
    portion; `steps_since_the_pin_a_portion_never_hides_one` asks 1000
    bytes, finds the notes a portion without the section, and the step
    named: met.
- **Each newer release carries the steps since the pin.**
  `dependency_report` builds the span from every merged release `Newer`
  than the pin, the prereleases the report leaves out among them, sorted
  oldest first, and gives each release in `newer` `Some(HostSteps)` of
  those `Older` or `Same` against it. `HostSteps` stands apart from
  `facts` and `upstream_facts` on `ReleaseReport`.
  - *A step named by a release before the newest*:
    `steps_since_the_pin_a_step_named_before_the_newest` finds 0.98.0's
    `releases` `["0.97.5", "0.98.0"]`, 0.97.5's `["0.97.5"]`, both
    naming the step through `github-release`, the pin's own step in no
    span, and no `facts` naming it: met.
  - *Every release since the pin names none*: `steps_since_the_pin_none`:
    met.
  - *A prerelease the report leaves out*:
    `steps_since_the_pin_a_prerelease_left_out` finds one prerelease
    left out and 1.1.0 carrying `1.1.0-rc.1`'s step: met.
  - *A release in no span*: `steps_since_the_pin_an_undecided_release_in_none`
    finds `2026.10` undecided with `host_steps` `None`, its step in no
    newer release's span, and an unknown pin's newest with `None`: met.
- **Unread notes in the span are never no step.** `release_steps` gives
  one `UnreadNotes` for each `NotesAnswer::Unread`, with its lookup and
  reason. *An earlier release's notes unread*:
  `fifty_five_unread_notes_in_the_span_are_named` finds 0.98.0 carrying
  0.97.5's notes unread through `github-release` with `HTTP 502`, and
  0.98.0 still reported with its own notes as text: met.

### `release-captures` (modified)

- **The steps by hand since the pin travel in the offer.**
  `plugins/boomdrive/src/lib.rs`'s `facts` inserts `host-steps` from
  `HostSteps::fact`, which gives `unread` where any notes are unread,
  else each step once in order, else `none`, and fails the capture,
  naming the release, where a newer release carries no `host_steps`.
  `release.json` serialises the release whole, `host_steps` with it. The
  fact's three forms are `the_host_steps_fact_is_unread_first_then_the_steps_then_none`.
  - *A step named before the release captured*:
    `host_steps_a_step_named_before_the_release_travels_in_both_offers`
    finds both offers giving `Move queue.toml to sluice.toml on each
    host.`, and the pack no breach: met.
  - *No release since the pin names a step*:
    `host_steps_none_where_no_release_since_the_pin_names_one` finds both
    giving `none`, and the pack no breach: met.
  - *Notes unread beside a step*: `host_steps_unread_beside_a_step` finds
    0.98.0's offer giving `unread`, and its `release.json`'s
    `host_steps` holding 0.98.0's step and 0.97.5's notes unread with
    `HTTP 502`: met.
  - *A release no notes lookup reads*:
    `host_steps_none_for_a_release_no_notes_lookup_reads` finds `react`
    19.0.0's offer giving `none`: met.

## The pages

- `site/src/content/docs/how-it-fits.mdx`, under "Alone, or feeding an
  inbox", names the fact `host-steps`, its `none` and `unread`, that a
  rule lands an update with no agent only where it is `none`, and gives
  an example of a capture's fact; then the paragraphs on
  `headwater bump`, its output, the kind's statechart and the default
  rules follow whole. `site:typecheck` and `site:build` passed.
- `README.md`'s status names each capture's move and each step by hand
  since the pin, then the kind `headwater/bump`, `headwater bump` and the
  default rules, read by hand.
