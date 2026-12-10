# Verify: headwater-remembers-what-it-has-seen

The verify stage's report on `change/headwater-remembers-what-it-has-seen`
at `3461e54`, cut from `bolt/headwater-remembers-what-it-has-seen`.

## The whole checks

`devenv shell -- moon run ':#check-static' ':#check-fast'`, run once, as
the change's tasks and the repository's CLAUDE.md name the whole checks.

It passed: exit 0, `Tasks: 32 completed` in 4m 38s, every task run
and none failed. The projects `core`, `lookups`, `store`, `cli` and
`plugin-boomdrive` each ran `format`, `lint`, `typecheck` and `test`,
and `store` its `schema-generated`; `nix` ran `lint` and `typecheck`;
`site` ran `install`, `format`, `lint`, `typecheck` and `build`; `root`
ran `format`, `toolchain`, `versions` and `release`. The tests' results
add up to 330 passed, 0 failed and 0 ignored. The shell's treefmt
changed no file.

## OpenSpec

- `devenv shell -- openspec instructions apply --change
  headwater-remembers-what-it-has-seen --json`: state `all_done`, every
  one of the 35 tasks marked done.
- `devenv shell -- openspec validate headwater-remembers-what-it-has-seen
  --strict`: `Change 'headwater-remembers-what-it-has-seen' is valid`.

## Each scenario and what meets it

Each test named here runs in the `check-fast` layer above. A scenario
with no test of its own is met by the code named beside it.

### drive-store

| Scenario | Met by |
|---|---|
| The schema's folder | `schema/v1/` holds the three files; `c6_the_committed_events_are_what_weir_writes` |
| A schema changed and its Rust not | `c6_the_committed_events_are_what_weir_writes`, `store:schema-generated` |
| An event its check refuses | `c6_an_event_its_check_refuses_is_refused_whole` |
| The spoken versions | `c6_each_spoken_version_is_generated` |
| No drive named | `c6_no_drive_named_is_local` |
| A drive of no drive's form | `c6_a_drive_of_no_drives_form_is_refused`, `c6_a_drive_of_no_drives_form_refuses_the_scan` |
| A store opened again | `c6_a_store_opened_again_keeps_its_events` |
| A host with no host.toml | `c6_the_drive_local_has_no_backend`, `c6_a_scan_of_a_named_drive_keeps_its_store` |
| A host.toml that names the drive | `c6_the_first_account_that_names_the_drive_attaches_it` |
| A scan and its lookups | `scan::report` reads before the lookups and records after them; `DriveStore::with_store` opens and shuts the store for each `read` and each `record` |
| A store held past the wait | `c6_a_store_held_past_the_wait_is_named`; `scan::report` takes an unread held state as every tier due and writes nothing |
| A cloud that does not answer | `c6_a_write_waits_at_most_thirty_seconds_for_its_push` |
| Two spellings of one address | `c6_each_origin_names_its_repository` |
| A clone with no origin | `c6_a_clone_with_no_origin_writes_nothing` |
| A release with notes | `c6_a_scan_keeps_no_notes` (40 KiB of notes) |
| An acknowledgement withdrawn | the `acknowledgements` table's materializer keeps one row for each event by its sequence; `sixty_acknowledgements_in_either_order_decide_alike` |

### held-state

| Scenario | Met by |
|---|---|
| Two clones of one repository | `sixty_one_two_clones_of_one_repository_share_one_held_state` |
| A run that finds one tier due | `c6_a_run_that_scans_a_tier_writes_one_event` |
| A run that finds no tier due | `c6_a_run_that_scans_no_tier_writes_nothing` |
| Releases at and after the pin | `sixty_three_a_scan_keeps_the_releases_at_and_after_the_pin` |
| A pin unknown | `three_an_unknown_pin_keeps_each_lookups_newest_release` |
| A checkout at a later pin | `sixty_three_a_kept_answer_stands_for_a_later_pin` |
| A checkout at an earlier pin | `sixty_three_a_kept_answer_of_a_later_pin_leaves_the_tier_due`, `sixty_three_a_checkout_at_an_earlier_pin_asks_again` |
| A held tier on a second host; The notes read again | `fifty_five_a_second_host_keeps_no_notes_until_the_tiers_next_scan` |
| A scan too large for one event | `thirty_an_event_past_the_cap_is_never_half_written` |
| A checkout at another commit | `sixty_one_two_clones_of_one_repository_share_one_held_state` (the first clone with uncommitted changes) |
| Two writes from one version | the store suite's `Moved` case, from `b6_the_store_suite_holds_memory` and `b6_the_store_suite_holds_the_drive_store` |
| Two runs that finish out of order | the store suite's 10:00 and 10:01 case; `thirty_records_in_either_order_keep_the_later_answer` |
| A run beside an acknowledgement | the store suite's run recorded after a dismissal |
| The held state deleted | `twenty_nine_a_discarded_held_state_rebuilds_the_report` |
| A held state that does not parse | `b6_a_run_never_writes_over_a_held_state_it_cannot_read` |
| A store that does not open | `c6_a_store_that_does_not_open_says_why` |
| No git directory | `b6_a_run_in_no_git_repository_writes_nothing` |

### acknowledgements

| Scenario | Met by |
|---|---|
| A release dismissed | `twenty_the_ack_records_one_event_and_reaches_no_lookup` |
| A pin moved past a release | `scan::write` records `Recorded::Scanned` alone; only `ack::record` records an `Acknowledged` |
| No one named | `twenty_who_gives_an_acknowledgement` |
| A tag's spelling | `twenty_the_ack_records_one_event_and_reaches_no_lookup` (`v0.98.0` kept as `0.98.0`) |
| An identity not declared | `twenty_each_refusal_of_an_ack`, case `not-declared` |
| A dismissed release and a newer one | `twenty_one_a_dismissed_release_is_left_out` |
| Skipped and no newer release; Skipped and a newer release listed; Skipped and a newer release withdrawn | `twenty_one_a_skipped_release_waits_for_a_newer_one` |
| A dismissal withdrawn | `sixty_acknowledgements_in_either_order_decide_alike`, `twenty_four_every_acknowledgement_stays_readable` |
| The fix dismissed | `twenty_two_an_acknowledgement_never_hides_an_advisory` |
| A dismissed release disregarded | `twenty_three_a_report_that_disregards_every_acknowledgement` |
| A release the pin has passed | `twenty_four_every_acknowledgement_stays_readable` |
| Another checkout of the repository | `sixty_one_an_acknowledgement_holds_in_another_checkout` |
| A store held by another process | `twenty_an_ack_not_written_fails_saying_why` |

### command-line

| Scenario | Met by |
|---|---|
| A scan of the current directory; A second scan within every cadence | the scan's tests as before, `fifteen_a_run_within_every_cadence_asks_no_release_lookup` |
| A scan of a named drive | `c6_a_scan_of_a_named_drive_keeps_its_store` |
| A tier not asked | `thirty_five_the_text_gives_each_tiers_scans` |
| A held answer beside a failure | `thirty_five_the_text_gives_each_tiers_scans`, `sixty_four_the_report_gives_yesterdays_answer_beside_todays_failure` |
| The drive named | `thirty_five_the_text_names_the_drive_and_its_store` |
| A skip as JSON | `thirty_five_the_ack_prints_what_it_kept` |
| No word given | `twenty_each_refusal_of_an_ack`, case `no-word` |
| A dismissed release in the text | `thirty_five_the_text_gives_acknowledgements` |

### due-tiers

| Scenario | Met by |
|---|---|
| Never scanned; Its cadence has passed; Within its cadence; A dependency the tier gained | the core's tier tests as before |
| A pin earlier than the kept answers' | `sixty_three_a_kept_answer_of_a_later_pin_leaves_the_tier_due`, `sixty_three_a_checkout_at_an_earlier_pin_asks_again` |

### release-captures

| Scenario | Met by |
|---|---|
| The declaration read | `c1_the_declaration_reads` |
| The configuration's schema | `c1_the_configurations_schema_admits_repository_and_drive` |
| The configuration names the checkout | `c1_the_binarys_capture_passes_the_pack` |
| The configuration names the drive | `c1_the_configuration_names_the_drive` |
| A dismissed release | `twenty_one_a_capture_offers_no_dismissed_release` |

### scan-report

| Scenario | Met by |
|---|---|
| A held state that cannot be written | `b6_a_run_gives_its_report_when_the_held_state_cannot_be_written` |
| The drive and its store | `c6_the_report_names_its_drive_store_and_repository` |

## Left for a later change

held-state's Purpose in `openspec/specs/held-state/spec.md` names the
clone's git directory as the store, and no delta of this change carries
a Purpose for a spec that exists. The tasks' follow-up gives that edit to
this stage, but the repository's CLAUDE.md says a spec changes only
through an OpenSpec change, so the archive leaves the Purpose as it was
and an OpenSpec change brings it to headwater's store for the drive.
