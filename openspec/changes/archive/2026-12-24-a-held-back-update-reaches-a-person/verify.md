# Verify: a-held-back-update-reaches-a-person

The report on this change as the branch
`change/a-held-back-update-reaches-a-person` holds it at 640d6bc5, cut from
`bolt/an-update-that-timber-cannot-read-reaches-a-person`. The checks pass,
every task is done, the change validates strictly, and every scenario of its
four specs is met. One requirement has a rare case that the store, as the
change's own `drive-store` spec asks it to answer, cannot tell: see "One
case to know of".

## The checks

`sluice exec bolt/an-update-that-timber-cannot-read-reaches-a-person`, run
once at 640d6bc5 on 2026-12-24 with no command after it: exit 0, `passed: 25
tasks (25 replayed)`, `recorded already under their keys for 640d6bc`. So
each result is that of an earlier run over the same content, which sluice
gave again; no task ran anew. It took the checks that the branch affects
since 53b6721:

| project | tasks |
|---|---|
| `core`, `lookups`, `store`, `cli`, `plugin-boomdrive` | format, lint, test |
| `store` | schema-generated |
| `site` | format, lint, typecheck, build |
| `root` | format, licenses, openspec, release, release-cases |

It left out `site:release`, which runs only in the pool `forge`, so the
site's archive is not checked here.

The output names 43 tests that begin `held_back_`, each `ok`, among them
every one that the tasks name.

## OpenSpec

- `devenv shell -- openspec instructions apply --change a-held-back-update-reaches-a-person --json`:
  state `all_done`, 16 of 16 tasks complete, none remaining.
- `devenv shell -- openspec validate a-held-back-update-reaches-a-person --strict`:
  `Change 'a-held-back-update-reaches-a-person' is valid`.

## Each spec against the work

Each requirement was read against the code and its tests.

### `drive-store`

| requirement | where it is met |
|---|---|
| The store answers which runs could not read a version | `Store::unread_versions`, in `Memory` and in `DriveStore` over the table `unread_versions`; `suite_of_unread_versions`, which both stores pass, holds two repositories, either order, several versions and a lookup not reached; `held_back_rows_of_an_event_there_today` holds an older event. No schema file changed, and `store:schema-generated` passes |

### `scan-report`

| requirement | where it is met |
|---|---|
| Every release has a level by the version rules; A break since the pin makes a release a major one | `Context::release` stands as it was, and `Context::held_back` alone sets `undecided` |
| A release held back is given apart | `hold_back` and `Context::held_back`; `held_back_report_gives_the_release_apart`, `_is_undecided_beside_a_known_break`, `_none_where_the_last_answer_gave_it`, `_none_where_every_version_is_read`, and `held_back_scan_json_gives_it` |
| A report leaves out a held-back release as it does any other | `acknowledged` and the prerelease rule of `dependency_report`; `held_back_report_none_for_a_dismissed_release`, `_none_for_a_prerelease_not_asked_for` |
| A release held back says since when | `held::since`, which `scan::report` asks; the five cases `held_back_since_` and their property, `held_back_scan_counts_from_the_first_run_of_the_drive`, `held_back_scan_with_no_store_counts_from_now`. Each scenario holds; the rare case is below |

### `timber-lookup`

| requirement | where it is met |
|---|---|
| A version whose answer could not be read is given with the reason | the reason in `timber.rs` names `timber status --page` on the computer where headwater runs; `held_back_reason_names_the_page_command`, `breaking_timber_answer_unreadable_is_unread`, `breaking_timber_answer_of_no_known_form_is_unread` |

### `release-captures`

| requirement | where it is met |
|---|---|
| The raw material and the excerpt | `capture` in the plugin's `lib.rs`; `held_back_capture_passes_the_pack` holds the raw files under the key |
| A break makes the capture a major one | `drive::held_back` sets `undecided` after `drive_release`; `held_back_drive_stays_undecided_beside_a_known_break` |
| A run fails a package whose newer version it could not judge | `held_back_run_still_fails_the_package`, before and after the offer; `breaking_unread_capture_fails_the_package` |
| A security fix held back is offered at once | `held_back_drive_an_advisory_is_at_once`, `_unread_advisories_wait`, `_a_withdrawn_advisory_waits`; `held_back_rule_an_advisory_goes_to_a_person_at_high` |
| Any other release held back is offered a day later | `HELD_FOR`; `held_back_drive_a_second_short_of_a_day_is_none`, `_a_day_is_given`; the `held_back_run_` tests at 08:59 and 09:00; `held_back_rule_any_other_goes_to_a_person` |
| A release held back is offered once under its own key | `held_back_key`; `held_back_capture_keeps_one_key_over_runs_and_repositories`, `_leaves_the_ordinary_key_free`, `_beside_an_ordinary_one`; `held_back_run_offers_the_ordinary_capture_once_read` |
| A release held back is offered to the repositories that take it | `held_back_drive_states_the_oldest_pin`, `_none_where_no_repository_takes_it` |
| The words of a release held back give the reason and two ways out | `held_back::words`; the five `held_back_words_` tests. Every text that an ecosystem's move puts into a command was read against `spliced`: each is held to plain characters there, or the command that finds the pin, which quotes it, is given instead |

The advisory case and the second host are held by tests over given answers
and one store. No advisory lookup bound today knows a package on a timber
channel, as the proposal says, and no test syncs two hosts' stores.

## One case to know of

"A release held back says since when" passes over each run that a later
answer followed. `held::since` sees only each repository's last answer,
which is what `drive-store` and design D2 give it. So this was read in the
code, and not run:

1. A run could not read 0.97.5, and the next one read it.
2. Each repository then moved its pin to 0.97.5 or past it, and was
   answered again, so that no last answer covers 0.97.5.
3. A repository new to the drive pins a version older than 0.97.5, and its
   first run cannot read 0.97.5 either.

`first_unread_at` is then the time of step 1, so the release can be offered
to a person at once, not a day later. Nothing is lost and no bump starts:
one offer comes early. It does not hold the change back, since both the
design and the `drive-store` spec name the last answer as what is kept.
Record 0029 does not name the case.

## Beside the change

- 97ff27ae moves weir's crates to 9485643a. No task names it; the checks
  pass with it.
- Record 0029 is `proposed`, until the person has seen it as a record.
