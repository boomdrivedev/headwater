# Verify: headwaters-rules-take-match-and-a-unit-for-each-time

The change holds on the branch
`change/headwaters-rules-take-match-and-a-unit-for-each-time` at 1475059e,
cut from `bolt/headwaters-rules-have-their-lasting-form`. The checks pass,
every task is done, the change validates strictly, and each requirement and
scenario of its six specs is met. Nothing is open.

## The checks

`sluice exec bolt/headwaters-rules-have-their-lasting-form`, run once at
1475059e on 2026-12-25 with no command after it: exit 0, `passed: 32 tasks
(31 replayed)`, `recorded already under their keys for 1475059`. A replayed
task gives the result of an earlier run over the same content. The run left
out `site:release`, which runs only in the pool `forge`, so the site's
archive is not checked here.

## OpenSpec

- `devenv shell -- openspec instructions apply --change headwaters-rules-take-match-and-a-unit-for-each-time --json`:
  22 of 22 tasks complete, none remaining, `all_done`.
- `devenv shell -- openspec validate headwaters-rules-take-match-and-a-unit-for-each-time --strict`:
  `Change 'headwaters-rules-take-match-and-a-unit-for-each-time' is valid`.

## Each spec against the work

Each requirement was read against the code. Each test named here is `ok` in
the output of the run.

### `default-rules`

| scenario | where it is met |
|---|---|
| The keys of each rule | `plugins/boomdrive/rules.toml`; `default_rules_hold_their_condition_under_match` |
| Several facts in one table | `default_rules_send_every_capture` |

### `tiers-declaration`

| scenario | where it is met |
|---|---|
| Three spellings; Minutes and seconds | `Cadence::length` over weir's `parse_duration`; `c7_a_cadence_is_a_whole_number_and_one_unit` |
| A cadence in words; Several parts; A bare number; Under the least; Neither a text nor a number | the five `cadence-` cases of `c7_each_refusal_of_the_tiers_declaration`, whose answers are those of design 3 |
| An identity with a version; One producer named on two channels; A branch left out | the other cases of the same test |

### `scan-report`

| scenario | where it is met |
|---|---|
| A cadence of a day; No cadence given | `TierReport::cadence_seconds`, with `cadence` left out of the JSON; `a_tiers_cadence_in_json_is_seconds`, on the report that `scan --json` prints and not through the command line |
| The same tier as text | `a_tiers_line_gives_its_cadence_as_written` |

### `timber-lookup`

| scenario | where it is met |
|---|---|
| A whole answer that is absent | `one_form_error_whole_answer_is_unreached` |
| One channel refused | `one_form_error_for_a_channel` |
| Notes that are absent | `one_form_error_for_notes_absent` |
| A version that says nothing of a break | `one_form_error_for_breaking_absent` |
| A break that could not be read | `one_form_error_for_breaking_unreadable` |
| The form of before | the older arm of `ok`; `dependency_channel_timber_a_refused_answer_is_unreached` |
| A kind of a later timber | `one_form_error_of_no_known_kind` |
| An error with no message | `one_form_error_with_no_message` |
| An error that is no object, beside an answer | `one_form_error_that_is_no_object` |
| A kind that is not known, for notes | `one_form_error_for_notes_of_no_known_kind` |
| A head as text and a move as a number | `moment`; `moment_in_both_forms_is_one_moment` |
| A text that is no moment | `moment_that_is_none_is_as_a_missing_one` |

timber's new forms are held by answers written from the accepted rules, and
not by one recorded from a timber that prints them.

### `drive-store`

| scenario | where it is met |
|---|---|
| An event its check refuses | `c6_an_event_its_check_refuses_is_refused_whole` |
| The spoken versions | `SPEAKS`; `c6_each_spoken_event_is_generated` |
| A property that the version lacks; The same property in a read | `input_of`; `c6_a_write_with_a_property_its_version_lacks_is_refused` |

### `release-bumps`

| scenario | where it is met |
|---|---|
| A cadence under the least | `bump::read`; `unread_binary_a_refused_binding_moves_nothing` |
| A link to nothing | `link_to_nothing`; `unread_binary_a_binding_linked_to_nothing_moves_nothing`, for the file and for `.config` |
| No binding | `link_to_nothing`; `bump_binary_names_a_dependency_with_no_move`, whose checkout holds no binding and whose bump goes on; and by hand, below |
| A file that does not parse; A Python name in another spelling; A package of another scope | `may_declare`; the cases of `unread_run_only_its_own_declaration_keeps_a_dependency` |
| One dependency of a bump; An entry of another name | `unread_binary_only_the_dependency_it_may_declare_is_not_moved` |
| A file of another ecosystem | the same test; by hand, below |
| A file that no longer parses; One entry broken and another mended | `newly_unread`; `unread_run_a_move_that_breaks_a_file_is_not_moved`, for a file, an entry, a line and the binding |
| An entry unread all along | `unread_run_what_was_unread_all_along_undoes_no_move` |

The program built from this tree was run by hand in four scratch checkouts.
Each holds no binding, zod at 3.0.0 in `mise.toml`, `react` at `catalog:`
under `dependencies` and at 18.2.0 under `devDependencies` of a
`package.json`, and a `Dockerfile` with one `FROM $BASE`. A stand-in for
`mise` moves zod to 3.1.0 and changes one thing more:

| the move also | end |
|---|---|
| changes nothing | moved, exit 0, with the line `unread package.json#/dependencies/react (npm): …` and none about the `Dockerfile` |
| swaps the two `react` entries | not moved, exit 1, naming `package.json#/devDependencies/react`; no commit, and the tracked files as before |
| makes the second line `FROM $BASE` too | not moved, exit 1, naming `Dockerfile:2`; no commit, and the tracked files as before |
| swaps the two lines of the `Dockerfile` | moved, exit 0, since the count of that reason in the file is the same, as the spec says of a line |

That the binding is read after the base's revision is taken in was read in
`crates/headwater-command/src/command.rs`, where `take_in` comes before
`bump::read`. No test holds that order with a refused file.

## A limit of the bump

React in `mise.toml` at 18.2.0, and in `package.json` at
`https://registry.npmjs.org/react/-/react-18.0.0.tgz`: the bump moves the
first, leaves the second behind and exits 0, so it could land with no agent.
It prints `unread package.json#/dependencies/react (npm): …`.

This is within the specs. `pin-check`, "An address names the repositories of
its path", takes each two segments of a path that stand one after the other
for a repository, so that address names `react/-` and not React's, and its
entry's name is not looked at. Design 8 says that such an address cannot be
told, and gives the printed line for it. A tarball with one segment in its
path is matched by its name, and keeps React from its move.

An unread entry that holds a dependency under another name, and a line of a
`requirements.txt`, have the same end. What the reading passes over with
nothing said, such as a `mise.toml` with no rights, is named nowhere; the
design leaves it out of this change.

## Beside the change

- Records 0030 and 0031 are `proposed`, until the person has seen them.
- Two matters under "Left for the planner" in the design stay open:
  headwater's own errors with `--json`, which are still text, and that
  `cadence_seconds` goes past the unit's words.
