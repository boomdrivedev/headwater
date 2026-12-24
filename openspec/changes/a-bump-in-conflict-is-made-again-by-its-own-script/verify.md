# Verify: a-bump-in-conflict-is-made-again-by-its-own-script

The work on `change/a-bump-in-conflict-is-made-again-by-its-own-script` at
`f3c0664f`, against `bolt/bumps-never-go-in-circles`. **The work falls
short in one requirement**: a repair that an agent committed before a later
move of the same file is lost under the base's copy, with no word of it.
The checks pass, every task is ticked and the change is valid. It is not
archived.

## What fails

release-bumps, "A conflict that is not the bump's own is left to an agent":
the bump SHALL exit 5 "where a file that a move changed now holds another
change". `moved_files` in `plugins/boomdrive/src/bump.rs` compares the
head's copy only with the copy that the last move's commit left, and with
the merge base's. A move's commit made on top of a repair holds the repair
in its own copy, so the two are equal and the repair counts as the move's.

The kind's own prompt leads there: after an exit 5, `fix.md` has the agent
merge the revision, keep what the branch did, and move a dependency again
by the commands in its commit's body. Run with the binary that the checks
built, in a scratch repository with one watch list:

1. The branch moves acme-cli from 1.2.0 to 1.3.0, and an agent then commits
   a repair in the same file. The base takes 1.2.5. The bump exits 5, rightly:
   `.config/headwater-watch.toml holds a change that no move made`.
2. As the agent of `fix`, merge that revision, keep the repair, and commit
   `chore(deps): bump acme-cli from 1.2.5 to 1.3.0`.
3. The base takes 1.4.0, and the bump runs with that revision:

```text
took in 9cf36c8eeb5b: the base's copy of .config/headwater-watch.toml
met pkg:npm/acme-cli: the checkout pins 1.4.0
nothing left to do: each version named is in the checkout already, or its channel has left it
headwater bump: 0 moved, 1 met, 0 not moved, 0 with a step by hand
```

It exits 4, the repair is gone from the file, and `git diff` against the
base is empty, so by the design's D4 Flume would end the place and submit
nothing. Expected: exit 5, naming the file, the branch as it was.

The code does what design D3 says, so D3's rule is what misses the case. The
proposal's scope, the design's goal ("no repair of an agent is lost in it")
and record 0027's consequence ("no repair of an agent is lost in it") do
not hold until it is mended. What a mend has to hold:

- The copy that each move's commit began from is also a move's own or the
  merge base's; any other is a change that no move made.
- The moves read are those since the revision last taken in, as the spec
  says. `<merge base>..HEAD` also lists moves made before that revision came
  in, and their starting copies are an older base's, so such a check over
  them would refuse a bump made again twice.
- A test of the case above, and D3 and record 0027 brought to the rule.

## Checks

`sluice exec bolt/bumps-never-go-in-circles`, run once with no command after
it, exited 0: `passed: 12 tasks`, `recorded 12 results under their keys for
f3c0664`. Its output shows the `made_again_` tests of `plugin-boomdrive`
passing by name. The task `cli:test` passed; the part of its output kept here
does not list its tests' names. This stage ran no other suite.

## OpenSpec

- `openspec instructions apply --change a-bump-in-conflict-is-made-again-by-its-own-script --json`:
  state `all_done`, 11 of 11 tasks complete.
- `openspec validate a-bump-in-conflict-is-made-again-by-its-own-script --strict`:
  `Change 'a-bump-in-conflict-is-made-again-by-its-own-script' is valid`.
- `openspec archive` was not run.

## Requirements and scenarios

Each scenario that the specs write is met by a test or, for a prompt, by
reading. Tests are named without their prefix `made_again_`.

### release-bumps

- Takes in the revision: `take_in_two_tools_in_one_lock`, `binary_first_run_merges_nothing`, `take_in_twice_merges_once`, `take_in_refuses_a_value_of_another_form`, `take_in_refuses_a_checkout_under_work`.
- The base's copy of each file moved: `take_in_a_clean_file_is_the_bases`, `take_in_keeps_a_carried_step_in_its_own_file`.
- Left to an agent: **not met**, as above. Its four scenarios are: `left_another_file_in_conflict`, `left_a_repair_in_a_moved_file`, `left_a_file_the_base_removed`, `left_a_revision_not_held`, with `binary_leaves_another_conflict` for the program's exit 5.
- The version that the launch names: `moves_to_the_version_named`, `one_of_two_tools_merged_first`, `older_version_merged_first`.
- Nothing left to do: `binary_second_version_merged_first`, `binary_a_repair_stays`.
- Moves nothing committed: `twice_keeps_every_commit`.

### bump-kind

- The move stage's command, a submission in conflict, and exit 5: `kind_sends_a_conflict_to_its_script` and `bump_kind_reads_as_flume_reads_it` hold the statechart's text. No live Flume ran it.
- Each agent is told how a conflict stands: `carry.md` and `fix.md`, read against the two scenarios. Both say it, and neither lets an agent rebase.
