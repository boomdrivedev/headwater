# Verify: a-bump-in-conflict-is-made-again-by-its-own-script

The work on `change/a-bump-in-conflict-is-made-again-by-its-own-script` at
`7333344f`, against `bolt/bumps-never-go-in-circles` at `d6745c7f`. **The
work holds**: the checks pass, every task is done, the change is valid, and
each requirement and scenario is met.

## Checks

`sluice exec bolt/bumps-never-go-in-circles`, run once with no command after
it, exited 0: `passed: 12 tasks (4 replayed)`, `recorded 8 results under
their keys for 7333344`. It left out `site:release`, which runs only in
sluice's pool `forge`. Its output names each `made_again_` test of
`plugin-boomdrive` and of `cli` as passed. This stage ran no other suite.

## OpenSpec

- `openspec instructions apply --change a-bump-in-conflict-is-made-again-by-its-own-script --json`:
  state `all_done`, 12 of 12 tasks complete.
- `openspec validate a-bump-in-conflict-is-made-again-by-its-own-script --strict`:
  `Change 'a-bump-in-conflict-is-made-again-by-its-own-script' is valid`.

## A repair under a later move

Beside the tests, the binary that the checks built ran in a scratch
repository with one watch list:

1. The branch moves acme-cli from 1.2.0 to 1.3.0, a repair is committed in
   the same file, and the base takes 1.2.5. The bump exits 5.
2. As the agent of `fix`, that revision is merged with the repair kept, and
   `chore(deps): bump acme-cli from 1.2.5 to 1.3.0` is committed on top.
3. The base takes 1.4.0, and the bump runs with that revision. It exits 5,
   `.config/headwater-watch.toml holds a change that no move made`. The head
   and the files are as before, no merge is under way, and the repair is in
   the file.

## Requirements and scenarios

Tests are named without their prefix `made_again_`.

### release-bumps

- Takes in the revision: `take_in_two_tools_in_one_lock`, `binary_first_run_merges_nothing`, `take_in_twice_merges_once`, `take_in_refuses_a_value_of_another_form`, `take_in_refuses_a_checkout_under_work`.
- The base's copy of each file moved: `take_in_a_clean_file_is_the_bases`, `take_in_keeps_a_carried_step_in_its_own_file`.
- Left to an agent: `left_another_file_in_conflict`, `left_a_repair_in_a_moved_file`, `left_a_file_the_base_removed`, `left_a_revision_not_held`, `left_a_hook_that_refuses_the_merge`, with `left_exits_5` and `binary_leaves_another_conflict` for the exit.
- A change found by each copy that a move began from: `left_a_repair_under_a_later_move`, `twice_with_no_repair_is_taken_in`, `a_repair_taken_back_is_no_change`.
- The version that the launch names: `moves_to_the_version_named`, `one_of_two_tools_merged_first`, `older_version_merged_first`.
- Nothing left to do: `binary_second_version_merged_first`, `binary_a_repair_stays`.
- Moves nothing committed: `twice_keeps_every_commit`.

### bump-kind

- The move stage's command, a submission in conflict, and exit 5: `kind_sends_a_conflict_to_its_script` and `bump_kind_reads_as_flume_reads_it` hold the statechart's text. No live Flume ran it.
- Each agent is told how a conflict stands: `carry.md` and `fix.md`, read against the two scenarios. Both say it, and neither lets an agent rebase.

## Known limit

A person's commit with the bump's own subject counts as a move, so what else
it changed in a moved file is lost under the base's copy. The design's risks
and record 0027 state it, and the bump's output names each file it took.
