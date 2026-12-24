# Verify: a-bump-takes-only-the-version-that-was-judged

The work on `change/a-bump-takes-only-the-version-that-was-judged` at
`618772d5`, against `bolt/bumps-never-go-in-circles` at `53b67217`. The
work holds: the checks pass, every task is done, the change is valid, and
each requirement and scenario of its specs is met.

## Checks

`sluice exec bolt/bumps-never-go-in-circles`, run once with no command
after it, exited 0: `passed: 22 tasks`, `recorded 22 results under their
keys for 618772d`, none failed. It said `left out: site:release runs only
in forge`.

| project | tasks that ran |
|---|---|
| `core`, `lookups`, `store`, `cli`, `plugin-boomdrive` | format, lint, test |
| `site` | format, lint, typecheck, build, with its install |
| `root` | format, licenses, openspec |

Each of the 42 `judged_version_` tests ran in it and passed. This stage
ran no other suite.

## OpenSpec

- `openspec instructions apply --change a-bump-takes-only-the-version-that-was-judged --json`:
  state `all_done`, 17 of 17 tasks complete.
- `openspec validate a-bump-takes-only-the-version-that-was-judged --strict`:
  `Change 'a-bump-takes-only-the-version-that-was-judged' is valid`.

## Tasks

Each test a task names exists under that name and passed in the run above.
The greps of tasks 1.5 and 2.8 print nothing. For 1.6,
`git tag --contains 43a02c014` in timber's repository prints `v0.28.0`,
as record 0025 and design.md say, and `site-v0.2.1-pre.18`, a tag of
timber's site that is not a `v` version. The form that `timber.rs` reads
was held to timber's own `versions.rs` at that commit. The one-time
failure of 3.2, with `pin unknown` out of the first rule, was not made
again here, since this stage changes nothing.

## Requirements and scenarios

Tests are named without their prefix `judged_version_`, and an earlier
test by its whole name.

### release-bumps

- What a bump asks: `plan_met_asks_nothing`, and `planned` in `main.rs`, which asks nothing where `bump::asks` gives nothing.
- One move for each dependency: `plan_a_major_above_the_daily_bumps_minor`, in both orders of the parameters.
- Each move must reach its release: `run_a_move_past_its_release_is_not_moved`, and the earlier `bump_run_` tests for a move that fails or stops short.
- To the version named: `plan_a_major_above_an_instant_bumps_minor`, `plan_a_major_above_the_daily_bumps_minor`, `plan_a_newer_minor_on_the_channel`, `binary_moves_to_the_version_named`.
- A version the channel does not hold: `plan_moved_back_from`, `plan_an_older_version_named_that_is_held`, `plan_taken_again`, `plan_a_fix_after_a_move_back`, `plan_never_held`.
- No pin goes back, and a pin at the version named is met with no question: `timber_at_once_plan_never_moves_back`, `plan_met_asks_nothing`, `binary_moves_nothing_back`.
- A channel that cannot be asked: `plan_timber_down`, `dependency_channel_an_empty_channel_is_not_moved`.
- The steps by hand: `steps_of_a_version_no_channel_held`, `steps_none_past_the_version_named`, `steps_none_from_an_empty_text`, `steps_unread_from_absent_notes`, `steps_unread_from_unreadable_notes`, and the four `timber_at_once_steps_` tests for a version between, one that `stable` passed over, a step the pin is past and a refused channel.
- The tag attested: the earlier tests of flake and archive inputs in `tests/bump.rs`, now at the version named.
- A branch: `timber_at_once_plan_leaves_a_moved_branch_not_moved` and the `branch_pin_` tests.
- The commit read back: `hook_changes_a_file_in_the_commit`, `hook_leaves_a_change_behind`, `hook_none_says_nothing`, each with the exit.

### timber-lookup

- The question on the socket: `socket_asks_one_question`, to the byte, and `socket_nothing_answers`.
- An older timber: `socket_refuses_protocol_7`, which finds that no line was written.
- The head alone: `s17_timber_lists_the_channels_head_alone`.
- A refusal: `forty_three_timber_unreached`, `dependency_channel_timber_a_refused_answer_is_unreached`, `answer_a_refused_channel`.
- The versions a channel held: `dependency_channel_timber_answers_every_version_it_held`.
- The notes of each version: `answer_moves_in_time_order`, `answer_a_version_no_channel_held`, `answer_notes_left_out_are_unread`, `answer_a_refused_channel`.
- Notes read or unread: `answer_notes_text`, `answer_notes_empty_text_is_read`, `answer_notes_absent_is_unread`, `answer_notes_unreadable_is_unread`.
- The checkout's drive: the four `drive_` tests, `check_asks_the_repositorys_drive`, `check_drive_flag`, `scan_asks_the_repositorys_drive_and_keeps_its_store`, `binary_moves_to_the_version_named` for a bump, and `answer_no_drive_asks_nothing` where two drives keep the repository.
- A channel that nothing has moved: `answer_a_channel_with_no_place`.

### bump-kind

Read by hand, since no test reads a prompt for its words (record 0001).

- A dependency the bump did not move: `carry.md` has it moved by hand to the version its line names, and no further.
- A version the channel moved back from: `carry.md` leaves it where it is and stops short to ops.
- A check that a newer version would mend: `fix.md` keeps the commit's version, and mends another way or stops short to ops.

### default-rules

- Every level and form: `default_rules_send_every_capture`, over the facts of `AdvisoriesReport::fact`.
- A new word: `each_status` matches `AdvisoriesStatus` with no wildcard, so a new status does not compile until the test holds it.

## Noted, and not held against the work

- proposal.md's Impact says that no timber that answers the question is
  published on 2026-12-23. design.md and record 0025 name `v0.28.0`,
  which timber's tags bear out. No spec states either.
- Records 0024 and 0025 are proposed, until the user has seen them.
