# Verify: headwater-takes-a-breaking-version-as-a-major-one

The report on this change as the branch
`change/headwater-takes-a-breaking-version-as-a-major-one` holds it at
9a634d26, cut from `bolt/bumps-never-go-in-circles`. The checks pass, every
task is done, the change validates strictly, and every requirement and
scenario of its six specs is met by the work.

## The checks

`sluice exec bolt/bumps-never-go-in-circles`, run once at 9a634d26 on
2026-12-24 with no command after it: exit 0, `passed: 21 tasks`, none failed.
It ran the checks that the branch's changes affect since d2ddbf0:

| project | tasks |
|---|---|
| `core`, `lookups`, `store`, `cli`, `plugin-boomdrive` | format, lint, test |
| `site` | format, lint, typecheck, build |
| `root` | format, openspec |

It left out `site:release`, which runs only in the pool `forge`, so the
site's archive is not checked here: the bolt's gate runs it at the merge.

All 58 tests that the tasks name, each `breaking_` or `trigger_`, are in the
run's output by name, and each passed.

## OpenSpec

- `devenv shell -- openspec instructions apply --change headwater-takes-a-breaking-version-as-a-major-one --json`:
  state `all_done`, 22 of 22 tasks complete, none remaining.
- `devenv shell -- openspec validate headwater-takes-a-breaking-version-as-a-major-one --strict`:
  `Change 'headwater-takes-a-breaking-version-as-a-major-one' is valid`.

## Each spec against the work

Each requirement was read against the code and its tests.

### `scan-report`

| requirement | where it is met |
|---|---|
| Every release has a level by the version rules | `Rules::level` stands as it was; `breaking_report_level_is_major_or_the_rules` holds it over every input tried |
| A break since the pin makes a release a major one | `breaking_changes::level`, which `Context::release` calls; the six `breaking_report_` tests of a level, one for each scenario |
| Each newer release names each break since the pin | `Context::breaking_changes` in `report.rs`; `breaking_report_two_since_the_pin`, `breaking_report_no_version_says` |
| The notes' lines that say what broke | `breaking_changes::lines_named` over `host_steps::items`; the three `breaking_lines_` tests, `breaking_report_a_portion_never_hides_a_line` |
| A break with no line is still said | `BreakingChange::of`; `breaking_report_notes_unread`, `breaking_report_notes_that_name_none` |
| A version since the pin that could not be read holds the release back | `breaking_changes::not_offered` and `hold_back`; the three `breaking_unread_` tests of `report.rs` |

### `timber-lookup`

| requirement | where it is met |
|---|---|
| The lookup gives each version that breaks something | `Asked::breaking` in `timber.rs`; `breaking_timber_gives_a_version_no_channel_held`, `breaking_timber_gives_none_that_says_nothing`, `breaking_timber_leaves_out_another_component` |
| A version whose answer could not be read is given with the reason | `breaks`, over `ok`; the three `breaking_timber_answer_` tests |
| Each question of a run names the event that triggered it | `HostTimber::event`, and `WAIT` of 120 seconds; `trigger_question_names_the_event`, `trigger_question_names_none_where_none_was_handed`, `trigger_event_held_gives_the_new_head` |
| An event that timber does not hold leaves each package unread | `HostTimber::lacks_the_event`; `trigger_event_not_held_is_asked_once`, `trigger_another_unreadable_answer_is_its_repositorys_alone` |
| A question that ran out of time is asked again by the next run | the memory `ended`, which one run holds; `trigger_question_out_of_time_is_asked_once` |

`lacks_the_event` knows the answer by the words `event <number> `. timber
v0.31.0 writes `event {event} of the store {store}` there, in
`crates/timber/src/commands/serve/drive_store.rs`, so the two agree.
timber's `breaking` is first in v0.30.0, as the design says.

### `held-state`

| requirement | where it is met |
|---|---|
| A kept release keeps the versions that break something | `found_release` in `held.rs`; `breaking_held_the_event_keeps_the_versions_since_the_pin`, `breaking_held_no_fact_where_none_breaks` |
| A kept break stands while timber does not answer | `FoundRelease::listed` and `HeldAnswer::for_pin`; `breaking_scan_stands_while_timber_does_not_answer`, `breaking_held_a_later_pin_drops_the_break`, `breaking_held_never_an_upstream_fact_of_the_report` |
| The notes of a version that breaks something are kept on the host | `with_notes` in `scan.rs`; `breaking_scan_stands_while_timber_does_not_answer`, `breaking_scan_on_a_second_host_says_it_keeps_no_notes` |

### `release-captures`

| requirement | where it is met |
|---|---|
| A break makes the capture a major one | `drive_release` in `drive.rs`; the three `breaking_drive_` tests, `breaking_rule_sends_a_break_from_timber_to_a_person` |
| The lines that say what broke travel in the offer | `breaking_lines` and `facts` in the plugin; the four `breaking_capture_` tests of the fact |
| The excerpt and the raw material give each break | `capture` and `repository_use` in the plugin; `breaking_capture_says_it_in_the_excerpt`, `breaking_capture_gives_each_repository_its_own` |
| The adapter names timber as its trigger | `adapter.toml`; `trigger_the_declaration_names_timbers` |
| A run hands timber the number of the event that triggered it | `event` in `capture.rs`, and one `HostTimber` for the run in `main.rs`; `trigger_capture_names_the_event_for_each_checkout`, `trigger_capture_offers_the_move_that_timber_holds`, `trigger_capture_refuses_a_value_that_is_no_number`, `trigger_scan_names_no_event` |
| A run that timber could not answer in time names what it did not read | `trigger_capture_fails_each_package_and_keeps_its_offers`, `trigger_capture_with_nothing_kept_still_fails_the_package` |
| A run fails a package whose newer version it could not judge | `hold_back` in `scan::report`; `breaking_unread_capture_fails_the_package`, `breaking_unread_scan_keeps_the_last_answer_and_one_event` |

### `command-line`

| requirement | where it is met |
|---|---|
| The text gives each break of a release | `release_text` in `render.rs`; `breaking_text_gives_each_line`, `breaking_text_says_where_notes_name_none` |

### `pin-check`

| requirement | where it is met |
|---|---|
| The check says why a newer version is not offered | `held_back` in the core's `check.rs`, and the text of the command's; `breaking_unread_check_says_why_and_passes`, `breaking_unread_check_says_nothing_at_the_head` |

## Read by hand

- Record 0028 is proposed, names the accepted decision that it carries out,
  and says what stands beside clause 70.
- The site's two pages, the README and CLAUDE.md say what the tasks ask of
  them, and agree with the code.
- No published millpond acts on the trigger yet, as the design says. Until
  one does, the source runs on its schedule.
