# Verify: a-version-from-a-timber-channel-starts-its-bump-at-once

The work on `change/a-version-from-a-timber-channel-starts-its-bump-at-once`
at `e464a56`, against `bolt/headwater-starts-a-bump-at-once`. The work
holds: the checks pass, every task is done, the change is valid, and each
requirement and scenario of its specs is met.

## Checks

`sluice exec bolt/headwater-starts-a-bump-at-once`, run once with no
command after it, exited 0: `passed: 26 tasks`, `recorded 26 results
under their keys for e464a56`, none failed.

| project | tasks passed |
|---|---|
| `core`, `lookups`, `store`, `cli`, `plugin-boomdrive` | format, lint, typecheck, test |
| `site` | format, lint, typecheck, build |
| `root` | format, openspec |

Each of the 36 `timber_at_once_` tests ran in it and passed. This stage
ran no other suite.

## OpenSpec

- `openspec instructions apply --change a-version-from-a-timber-channel-starts-its-bump-at-once --json`:
  state `all_done`, 16 of 16 tasks complete.
- `openspec validate a-version-from-a-timber-channel-starts-its-bump-at-once --strict`:
  `Change 'a-version-from-a-timber-channel-starts-its-bump-at-once' is valid`.

## Tasks

Each test a task names exists under that name and passed in the gate.

| task | where it is done |
|---|---|
| 1.1 | `CommitType`, `TimberBinding.commit`, `GitEntry.commit` and `Config::commit_type` in `config.rs` |
| 1.2 | `Planned.commit`, set in `planned` and read by `carry`'s subject, in `bump.rs` |
| 1.3, 2.5, 3.5, 5.2 | the site's how-it-works and how-it-fits pages, the README, CLAUDE.md and record 0023, read by hand; records 0013, 0017 and 0020 follow too |
| 2.1 | `Reading::asked_each_run`; `held::tiers`, `held::findings` and `held::by_cadence` |
| 2.2, 2.3 | `report` and `write` in `scan.rs`; `Held::holds_each_run` |
| 2.4 | `timber_at_once_capture_offers_a_channel_moved_within_the_hour` |
| 3.1 | `component_notes` in `timber.rs`; `ComponentNotes` in `seams.rs`, which the check's answer leaves out |
| 3.2, 3.3 | `asks`, `plan`, `to_head`, `to_commit` and `steps_between` in `bump.rs`; `planned` in `main.rs` asks first |
| 3.4 | the two `timber_at_once_binary_` tests |
| 4.1 | `lookups` in `drive.rs` |
| 5.1 | `release-channel-bump`, third in `rules.toml`, and the two advisory rules' four words |

## Requirements and scenarios

Tests are named without their prefix `timber_at_once_`. A scenario that
the change leaves as it was is held by its earlier test.

### tiers-declaration

- An entry gives the type: `commit_type_is_the_closest_entrys` (flume `fix`, sluice and lodash `chore`), `commit_type_of_a_branchs_entry` (`feat`).
- A type of no form refuses the file: `commit_type_of_no_form_is_refused`, with `docs` in a `[[timber]]` entry and `fix!` in a `[[git]]` one.

### due-tiers

- When a tier is due: the earlier `vocabulary_due_` tests, and `due_ignores_a_tool_never_scanned` for a gained tool on a channel.
- An incomplete scan leaves its tier due: the earlier tests; `due_ignores_an_unreached_timber` finds the tier complete with timber alone unreached.
- A run reaches only the due tiers' release lookups, and a package on a timber channel is asked at each run: `scan_asks_timber_within_the_cadence`, whose second run reports 0.97.5 with a GitHub that fails the test if asked.
- timber not bound: `due_by_cadence_where_timber_is_not_bound`; sluice's tier is not due, and `asked_each_run` is false, so `report` leaves it out of what it asks.
- A package on a timber channel makes no tier due: `scan_unread_timber_leaves_its_tier_not_due`, `due_ignores_a_tool_never_scanned`, `due_always_for_a_tier_of_timbers_packages_alone`.

### command-line

- A scan of a checkout: the due-tiers tests of `scan.rs`, and the earlier tests of its three scenarios.

### held-state

- One event for each scan: the earlier `c6_` tests; `event_moves_no_tiers_times`.
- An ask of timber is written only where its answer changed: `event_none_where_the_channel_has_not_moved` (the later time, and the reason), `event_one_where_the_channel_moved` (no tier named, 0.97.6 held), `event_one_for_a_failure_seen_twice`.

### timber-lookup

- Two promotions, asked once: `notes_of_two_promotions`.
- A version held by another channel alone: `notes_of_a_version_beta_alone_held`.
- Notes the status leaves out: `notes_the_status_leaves_out_are_unread`.
- Another channel refused: `notes_of_a_refused_channel_are_unread`.

### release-captures

- A channel that moved within the hour: `capture_offers_a_channel_moved_within_the_hour`.
- One repository of two on the channel: `lookup_is_the_union_of_the_stated_uses`, `capture_states_both_lookups`, which holds the pack to no breach.
- A pin ten versions behind: `capture_offers_the_head_alone_ten_versions_behind`.

### default-rules

- The rules read whole: `default_rules_read_as_a_policy`, five rules in order, `release-channel-bump` with no repository.
- A release an advisory names, the daily bump, and every capture matching one rule: `default_rules_send_every_capture`, over each level, each form of advisories and the lookups timber, npm and both.
- A minor and a major from timber: `rule_launches_in_each_repository_offered`, `rule_leaves_a_major_to_a_person`.

### release-bumps

- What is asked: `dependency_channel_` tests of `asks`, sluice alone and never react.
- The head of `stable`, and a channel moved on: `plan_moves_to_a_newer_head`. `run` commits the plan's version under the subject that `commit_opens_with_the_entrys_type` holds; no one test takes a timber move from the binary to its commit.
- A channel that cannot be asked, or is empty: the plan names sluice not moved with the address, and react still moves.
- No pin goes back: `plan_never_moves_back`, and `binary_moves_nothing_back`, exit 4 with no commit.
- A pin at the release named: `plan_moves_a_pin_at_the_release_named`, `plan_meets_the_release_named_with_timber_down`.
- A branch that has moved: `plan_leaves_a_moved_branch_not_moved`.
- The steps from timber: `steps_of_a_version_between`, `steps_of_a_version_stable_passed_over`, `steps_unread_where_any_notes_are`, `steps_the_pin_is_past_are_none`. `Ended::exit` gives 3 for steps named or unread, and 0 for none.
- A head of no version's form: `plan_refuses_a_head_of_no_versions_form`.
- An entry that gives the type: `commit_opens_with_the_entrys_type`.
- The other modified requirements keep their earlier scenarios and tests.

## Coherence

The code follows design D1 to D6, and `plugins/boomdrive/kinds` is
unchanged, as the proposal says. No requirement outside the change's
specs says otherwise than the work does.

One thing to note, which fails nothing: the Purpose of
`openspec/specs/due-tiers/spec.md` says a run reaches the due tiers'
release lookups "and of no others". A delta carries no Purpose, so the
archive leaves that line; its requirements add the packages on a timber
channel.
