# Verify: a-headwater-run-asks-only-the-tiers-that-are-due

Verified on `change/a-headwater-run-asks-only-the-tiers-that-are-due` at
c19b20a, 2026-12-08.

**Verdict: archived.** The whole checks pass, OpenSpec's own checks
pass, and every requirement and scenario of the change's specs is met
by a test that ran and passed.

## The whole checks

`devenv shell -- moon run ':#check-fast' --summary detailed`, run once.
Every task tagged `check-static` is also tagged `check-fast`, so this
run is both layers. It exited 0: 35 actions completed, 2 of them
replayed from cache, and 4 skipped (moon's setup actions).

| Project | Tasks, each passed |
|---|---|
| `core` | `format`, `lint`, `typecheck`, `test` |
| `lookups` | `format`, `lint`, `typecheck`, `test` |
| `cli` | `format`, `lint`, `typecheck`, `test` |
| `plugin-boomdrive` | `format`, `lint`, `typecheck`, `test` |
| `nix` | `lint`, `typecheck` (both replayed from cache) |
| `site` | `install`, `format`, `lint`, `typecheck`, `build` |
| `root` | `format`, `toolchain`, `versions`, `release` |

The test suites, each whole: `core` 125, 8, 7, 25, 5 and 1 passed;
`lookups` 8 and 36; `cli` 25 (the `scan` suite); `plugin-boomdrive` 8.
None failed and none was ignored.

The two `scan` tests the last verify found failing,
`fifty_one_timbers_identity_unbound_asks_its_package_manager` and
`thirty_nine_a_mise_tool_carries_both_accounts`, pass as written: the
scan now puts each dependency's answers, asked or held, in the order a
run asks its lookups (`crates/headwater/src/scan.rs`, `ORDER` and
`in_order`), which names each of the eight release lookups.

## OpenSpec

- `openspec instructions apply --change a-headwater-run-asks-only-the-tiers-that-are-due --json`:
  state `all_done`, 25 of 25 tasks done.
- `openspec validate a-headwater-run-asks-only-the-tiers-that-are-due --strict`:
  `Change 'a-headwater-run-asks-only-the-tiers-that-are-due' is valid`.

## The specs against the work

Each scenario has a test that exercises it, and each of these tests
passed in the run above.

| Spec | Scenario | Test |
|---|---|---|
| held-state | Two worktrees of one clone | `c6_every_worktree_of_a_clone_reaches_one_held_state`; `sixty_three_worktrees_at_two_commits_share_one_held_state` |
| held-state | A checkout at another commit | `sixty_three_worktrees_at_two_commits_share_one_held_state` |
| held-state | npm answered yesterday and fails today | `sixty_four_a_failure_never_erases_the_last_answer` |
| held-state | Two writes from one version | the store suite, `b6_the_store_suite_holds_memory`, `b6_the_store_suite_holds_the_git_directory` |
| held-state | Two runs that finish out of order | `thirty_records_in_either_order_keep_the_later_answer`; the store suite's two threads |
| held-state | The held state deleted | `twenty_nine_a_discarded_held_state_rebuilds_the_report` |
| held-state | A held state that does not parse | `c6_a_held_state_that_does_not_read_says_why`; `b6_a_run_never_writes_over_a_held_state_it_cannot_read` |
| held-state | No git directory | `c6_a_checkout_in_no_git_repository_says_so`; `b6_a_run_in_no_git_repository_writes_nothing` |
| due-tiers | Never scanned | `vocabulary_due_when_a_dependency_was_never_scanned`; `fifteen_a_run_asks_only_the_due_tiers` |
| due-tiers | Its cadence has passed; Within its cadence | `vocabulary_due_exactly_when_its_cadence_has_passed`, which also holds when it falls due |
| due-tiers | A dependency the tier gained | `vocabulary_due_when_a_dependency_was_never_scanned` |
| due-tiers | One tier due of two | `fifteen_a_run_asks_only_the_due_tiers` |
| due-tiers | Asked again within every cadence | `fifteen_a_run_within_every_cadence_asks_no_release_lookup` |
| due-tiers | A favorite's lookup unreached | `sixteen_an_unreached_lookup_leaves_its_tier_due`; `vocabulary_due_when_its_newest_scan_was_incomplete` |
| due-tiers | Container images alone | `vocabulary_due_never_kept_by_one_known_to_no_lookup` |
| due-tiers | Two tiers outright | `vocabulary_due_while_two_tiers_name_one_alike`; `fifty_seven_two_tiers_alike_are_asked_every_run` |
| due-tiers | A tier not asked | `seventeen_each_tier_says_how_it_was_scanned` |
| tiers-declaration | Three spellings | `c7_a_cadence_is_hours_days_or_weeks` |
| tiers-declaration | An identity with a version; A cadence in words | `c7_each_refusal_of_the_tiers_declaration` |
| scan-report | Yesterday's answer beside today's failure; A lookup that answered yesterday and fails today | `sixty_four_the_report_gives_yesterdays_answer_beside_todays_failure`; `sixty_four_answers_give_the_last_listing_beside_a_failure` |
| scan-report | A dependency of a tier not asked | `sixty_four_the_report_gives_a_held_answer_of_a_tier_not_asked` |
| scan-report | A held state that cannot be written | `b6_a_run_gives_its_report_when_the_held_state_cannot_be_written` |
| scan-report | A lookup answering HTTP 502; An identity no lookup knows; An unreached advisory lookup | `sixteen_a_lookup_unreached_beside_one_that_lists`; `three_unknown_pins_and_fifty_eight_unknown_identities`; `fifty_eight_a_container_image_is_known_to_no_lookup` |
| scan-report | A package manager unreached beside GitHub's releases | `thirty_nine_a_mise_tool_carries_both_accounts`; `fifty_one_timbers_identity_unbound_asks_its_package_manager` |
| command-line | A tier not asked; A held answer beside a failure | `thirty_five_the_text_gives_each_tiers_scans` |
| command-line | A scan of the current directory | the `scan` suite's flake checkouts, `s17_the_binding_gives_each_identity_its_lookup` and `fifty_one_the_binding_names_its_lookups` |
| command-line | A second scan within every cadence | `fifteen_a_run_within_every_cadence_asks_no_release_lookup` |
| release-captures | A run an hour after another | `s6_a_capture_an_hour_later_asks_nothing_and_offers_the_same_keys` |
| release-captures | The configuration names the checkout | `c1_the_binarys_capture_passes_the_pack` |
