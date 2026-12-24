# Verify: a-bump-with-nothing-left-to-do-ends-by-itself

The work on `change/a-bump-with-nothing-left-to-do-ends-by-itself` at
`10df6405`, against `bolt/bumps-never-go-in-circles` at `24fe9772`. The
work holds: the checks pass, every task is done, the change is valid, and
each requirement and scenario of its specs is met.

## Checks

`sluice exec bolt/bumps-never-go-in-circles`, run once with no command
after it, exited 0: `passed: 12 tasks`, `recorded 12 results under their
keys for 10df640`.

| project | tasks that ran |
|---|---|
| `cli`, `plugin-boomdrive` | format, lint, test |
| `site` | format, lint, typecheck, build, with its install |
| `root` | format, openspec |

Each of the 18 `nothing_left_` tests ran in it and passed, as did
`bump_kind_reads_as_flume_reads_it`. This stage ran no other suite.

## OpenSpec

- `openspec instructions apply --change a-bump-with-nothing-left-to-do-ends-by-itself --json`:
  state `all_done`, 11 of 11 tasks complete.
- `openspec validate a-bump-with-nothing-left-to-do-ends-by-itself --strict`:
  `Change 'a-bump-with-nothing-left-to-do-ends-by-itself' is valid`.

## Tasks

Each test a task names exists under that name and passed in the run above.
`24fe9772` is an ancestor of the head (1.1). `git grep "bump@1"` outside
`openspec` prints nothing (2.1). The greps of 2.4 each print a line.
Records 0026, 0017 and 0024, the two pages of the site, `README.md` and
`CLAUDE.md` were read against the design, and say what it says.

In Flume's repository the first `v` tag that contains `07e9f0327` and
`12b4b255b` is `v0.65.0`, and the first that contains `f4cf5a6ba` is
`v0.66.1`, as the design, record 0026, the kind and the site say. No bump
was run through a live Flume here: what Flume does at `landing` with no
change is Flume's own, and no scenario of this change tests it.

## Requirements and scenarios

Tests are named without their prefix `nothing_left_`, and an earlier test
by its whole name.

### release-bumps

- The exit: `end_exit_beside_each_other_end` for a dependency out of its channel alone and beside each other end, with the count; `run_moves_the_others` for exit 0 with one commit; `bump_end_exit_follows_each_end` for the rest. No test pairs a met dependency with one not moved; `Ended::exit` was read for it, and gives 1 for any dependency not moved before it looks at another.
- A version its channel moved back from: `plan_moved_back`, `plan_moved_back_and_on_to_a_newer_one`, `plan_taken_again_moves`, `plan_never_held_is_not_one`, `plan_one_left_and_one_never_held_is_not_one`, `plan_an_unreached_channel_is_not_one`; `binary_moved_back` and `binary_moved_back_and_on` for the output and exit 4 of the program.
- A branch that moved on: `plan_a_late_bump_of_a_branch`, `plan_a_branch_past_a_pin_behind_both`, `plan_a_head_named_and_not_last_is_not_one`, `plan_an_unreached_channel_is_not_one`.
- It says why: `end_lines_of_each_case`, each line whole; `plan_pin_at_the_version_or_newer`; `run_changes_no_file_and_no_commit`; `run_keeps_a_repair`.

### bump-kind

- One package, at version 2: `kind_is_the_plugins_one_package`, `bump_kind_reads_as_flume_reads_it`.
- No agent on a pass or exit 4: `bump_kind_reads_as_flume_reads_it` holds the three transitions of `move` in their order, exit 4 before `failed`, and the form of `carry`.

The prompts were read by hand, since no test reads one for its words
(record 0001).

- A dependency the bump did not move: `carry.md` has it moved by hand to the version its line names, and no further.
- A version the channel moved back from, and a branch that moved on, each beside a dependency not moved: `carry.md` leaves the pin, carries no step and asks no one, and settles the others.
- A version the channel never held: `carry.md` leaves it and stops short to ops.
- A check that a newer version would mend: `fix.md` keeps the commit's version, and mends another way or stops short to ops.

## Noted, and not held against the work

- The Purpose of the spec `bump-kind` says that a place whose bump did not
  move everything reaches an agent. Exit 4 is now an exception. A delta
  spec carries no Purpose, so the archive leaves that sentence.
- Where the pin is at an older version named that the channel holds, and a
  newer one named was never held, the bump meets the dependency and does
  not name the newer one. Design D2 speaks only of a channel that holds
  none of the versions named, and no scenario states this case.
- Record 0026 is proposed, until the user has seen it.
