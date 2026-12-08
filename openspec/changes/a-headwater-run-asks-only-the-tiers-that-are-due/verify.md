# Verify: a-headwater-run-asks-only-the-tiers-that-are-due

Verified on `change/a-headwater-run-asks-only-the-tiers-that-are-due` at
7cd885f, 2026-12-08.

**Verdict: not archived.** The whole checks fail: two tests of
`crates/headwater/tests/scan.rs`, unchanged from `main`, fail because a
dependency's release lookups are now reported in the order of their
names, not in the order they were asked. OpenSpec's own checks pass.

## The whole checks

`devenv shell -- moon run ':#check-fast'`, run once. `check-fast` holds
every task of `check-static`, so this run is both layers. It exited 1:
moon stopped at the first failing task.

| Result | Tasks |
|---|---|
| Failed | `cli:test` |
| Passed | `core:format`, `core:typecheck`, `core:test`; `lookups:format`, `lookups:typecheck`, `lookups:test`; `cli:format`, `cli:typecheck`; `plugin-boomdrive:format`; `nix:lint`, `nix:typecheck` (both replayed from cache); `site:install`, `site:format`, `site:lint`, `site:typecheck`, `site:build`; `root:format`, `root:toolchain`, `root:versions`, `root:release` |
| Not finished (moon stopped them when `cli:test` failed) | `core:lint`, `lookups:lint`, `cli:lint`, `plugin-boomdrive:lint`, `plugin-boomdrive:typecheck`, `plugin-boomdrive:test` |

### What fails

`cli:test`, the test binary `scan`: 23 passed, 2 failed.

```
---- fifty_one_timbers_identity_unbound_asks_its_package_manager stdout ----
thread 'fifty_one_timbers_identity_unbound_asks_its_package_manager' panicked at crates/headwater/tests/scan.rs:864:5:
assertion `left == right` failed
  left: ["github-releases", "mise"]
 right: ["mise", "github-releases"]

---- thirty_nine_a_mise_tool_carries_both_accounts stdout ----
thread 'thirty_nine_a_mise_tool_carries_both_accounts' panicked at crates/headwater/tests/scan.rs:794:5:
assertion `left == right` failed
  left: ["github-releases", "mise"]
 right: ["mise", "github-releases"]
```

Both assertions are as they stand on `main`; this change did not touch
them. The cause is in the change: the scan now derives each
dependency's answers from `Held::answers`
(`crates/headwater-core/src/held.rs:171`), which iterates
`HeldIdentity::lookups`, a `BTreeMap<String, HeldLookup>`. A
dependency's lookups therefore come out in the alphabetical order of
their names (`github-releases` before `mise`), where before this change
they came out in the order the binding asks them (the package manager,
then GitHub's releases). The report's `lookups` of each dependency, and
so its JSON form and its text, change order for every dependency asked
of more than one release lookup.

The task list's checks named single tests through `test-files`; no task
ran the crate's whole suite, which is why the two tests were not seen.

## OpenSpec

- `openspec instructions apply --change a-headwater-run-asks-only-the-tiers-that-are-due --json`:
  state `all_done`, 23 of 23 tasks marked done.
- `openspec validate a-headwater-run-asks-only-the-tiers-that-are-due --strict`:
  `Change 'a-headwater-run-asks-only-the-tiers-that-are-due' is valid`.

## The specs against the work

Each scenario has a test that exercises it, and each of these tests
passed in the run above. The two failing tests are not tests of this
change's scenarios, but they are a requirement of the work: the report's
order of a dependency's lookups changed, which no spec of this change
asks for.

| Spec | Scenario | Test |
|---|---|---|
| held-state | Two worktrees of one clone | `c6_every_worktree_of_a_clone_reaches_one_held_state`; `sixty_three_worktrees_at_two_commits_share_one_held_state` |
| held-state | A checkout at another commit | `sixty_three_worktrees_at_two_commits_share_one_held_state` |
| held-state | npm answered yesterday and fails today | `sixty_four_a_failure_never_erases_the_last_answer` |
| held-state | Two writes from one version | store suite, `b6_the_store_suite_holds_memory`, `b6_the_store_suite_holds_the_git_directory` |
| held-state | Two runs that finish out of order | `thirty_records_in_either_order_keep_the_later_answer`; the store suite's two threads |
| held-state | The held state deleted | `twenty_nine_a_discarded_held_state_rebuilds_the_report` |
| held-state | A held state that does not parse | `c6_a_held_state_that_does_not_read_says_why`; `b6_a_run_never_writes_over_a_held_state_it_cannot_read` |
| held-state | No git directory | `c6_a_checkout_in_no_git_repository_says_so`; `b6_a_run_in_no_git_repository_writes_nothing` |
| due-tiers | Never scanned | `vocabulary_due_when_a_dependency_was_never_scanned`; `fifteen_a_run_asks_only_the_due_tiers` |
| due-tiers | Its cadence has passed; Within its cadence | `vocabulary_due_exactly_when_its_cadence_has_passed` |
| due-tiers | A dependency the tier gained | `vocabulary_due_when_a_dependency_was_never_scanned` |
| due-tiers | One tier due of two | `fifteen_a_run_asks_only_the_due_tiers` |
| due-tiers | Asked again within every cadence | `fifteen_a_run_within_every_cadence_asks_no_release_lookup` |
| due-tiers | A favorite's lookup unreached | `sixteen_an_unreached_lookup_leaves_its_tier_due`; `vocabulary_due_when_its_newest_scan_was_incomplete` |
| due-tiers | Container images alone | `vocabulary_due_never_kept_by_one_known_to_no_lookup` |
| due-tiers | Two tiers outright | `vocabulary_due_while_two_tiers_name_one_alike`; `fifty_seven_two_tiers_alike_are_asked_every_run` |
| due-tiers | A tier not asked | `seventeen_each_tier_says_how_it_was_scanned` |
| tiers-declaration | Three spellings | `c7_a_cadence_is_hours_days_or_weeks` |
| tiers-declaration | An identity with a version; A cadence in words | `c7_each_refusal_of_the_tiers_declaration` |
| scan-report | Yesterday's answer beside today's failure; A lookup that answered yesterday and fails today | `sixty_four_the_report_gives_yesterdays_answer_beside_todays_failure` |
| scan-report | A dependency of a tier not asked | `sixty_four_the_report_gives_a_held_answer_of_a_tier_not_asked` |
| scan-report | A held state that cannot be written | `b6_a_run_gives_its_report_when_the_held_state_cannot_be_written` |
| scan-report | A lookup answering HTTP 502; An identity no lookup knows; An unreached advisory lookup | `sixteen_a_lookup_unreached_beside_one_that_lists`; `three_unknown_pins_and_fifty_eight_unknown_identities`; `fifty_eight_a_container_image_is_known_to_no_lookup` |
| scan-report | A package manager unreached beside GitHub's releases | the `scan` suite's mise tests, two of which fail on the lookups' order |
| command-line | A tier not asked; A held answer beside a failure | `thirty_five_the_text_gives_each_tiers_scans` |
| command-line | A second scan within every cadence | `fifteen_a_run_within_every_cadence_asks_no_release_lookup` |
| release-captures | A run an hour after another | `s6_a_capture_an_hour_later_asks_nothing_and_offers_the_same_keys` |
| release-captures | The configuration names the checkout | `c1_the_binarys_capture_passes_the_pack` |

## What the code stage owes

- Report a dependency's release lookups in the order they were asked,
  as before this change, so `fifty_one_timbers_identity_unbound_asks_its_package_manager`
  and `thirty_nine_a_mise_tool_carries_both_accounts` pass as written.
- Run every project's whole `check-fast` layer, the lints and
  `plugin-boomdrive`'s typecheck and test among it, none of which
  finished in this run.
