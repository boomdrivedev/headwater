# Verify: headwaters-rules-take-match-and-a-unit-for-each-time

The report on this change as the branch
`change/headwaters-rules-take-match-and-a-unit-for-each-time` holds it at
3abc7b38, cut from `bolt/headwaters-rules-have-their-lasting-form`. The
checks pass, every task is done and the change validates strictly. A second
reading, of what changed since 34ba65d7, found one point open, which is
mended since.

## The point that was open

That reading found that a move that breaks one declaration and mends another
of the same reason, in one file, was committed. 8ed8b6dc mends it, by tasks 4.9 to
4.11, after 3abc7b38, so the checks below do not cover it:

- `newly_unread` knows an entry with a name by that name alone. `react`
  swapped between `dependencies` and `devDependencies` of a `package.json` is
  undone, with the files as the last commit holds them.
- A line, and a lock's node, is compared by the count of its reason in its
  file. A swap in a `Dockerfile` keeps the count, so it undoes no move, and
  the spec, record 0031's D4 and the site say so. A second line of one reason
  is undone.
- `unread_run_a_move_that_breaks_a_file_is_not_moved` holds the first and the
  last through `bump::run`, and
  `unread_run_what_was_unread_all_along_undoes_no_move` still passes.
- `carry.md` names the `unread` line, and what the agent does about it.

The copies of the 22 repositories, bumped again by the program with this
mend and the same stand-ins, give the same: of 638 dependencies, 366 moved
and 31 kept back, and each bump's output is the same as before.

## What that reading found to hold

- **A second unread entry beside an old one** is undone: `react` at
  `catalog:` in both tables where one was, and a second `FROM $BASE`. So is a
  swap of two entries of different names, whose reasons differ.
- **Main's bumps.** The program of main at bb8544dc and this one each bumped
  every dependency of a copy of 22 repositories, 638 in all, with stand-ins
  for `npm`, `cargo` and `uv` that write the version asked for. No real
  package manager ran. Main moved 397. This one moved 366 of them and kept 31
  back, all in one repository, each for an unread entry of that very
  dependency at `catalog:`. Two more there, which main did not move either,
  have other words. No other end, and no exit, differs.
- **The binding.** A link to a file or a folder outside the checkout that
  stands is read: its channel is asked, and a file there that does not parse
  refuses the bump. `.config` as a file, or as a link to one, refuses the
  bump at exit 2.
- **Who reads the lines.** The kind's statechart reads the exit alone, and
  Flume hands an agent the exit and the output's path. `carry` reads the
  output, at exits 1, 2 and 3; `fix` reads it at exit 5, where no `unread`
  line is printed. A line `took in` still comes first, as `carry` expects.
  One thing breaks nothing and is worth knowing: a package's name that holds a
  line break splits its line, and the rest can read as a line of the report's
  own.
- **The texts** say what the code does.

## The checks

`sluice exec bolt/headwaters-rules-have-their-lasting-form`, run once at
3abc7b38 on 2026-12-25 with no command after it: exit 0, `passed: 32 tasks
(31 replayed)`, `recorded already under their keys for 3abc7b3`. A replayed
task gives the result of an earlier run over the same content. It left out
`site:release`, which runs only in the pool `forge`, so the site's archive is
not checked here.

## OpenSpec

- `devenv shell -- openspec instructions apply --change headwaters-rules-take-match-and-a-unit-for-each-time --json`:
  22 of 22 tasks complete, none remaining.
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
| No binding | run by hand, below |
| A file that does not parse; A Python name in another spelling; A package of another scope | `may_declare`; the cases of `unread_run_only_its_own_declaration_keeps_a_dependency` |
| One dependency of a bump; An entry of another name | `unread_binary_only_the_dependency_it_may_declare_is_not_moved` |
| A file of another ecosystem | the same test, and by hand, below |
| A file that no longer parses; One entry broken and another mended | `newly_unread`; `unread_run_a_move_that_breaks_a_file_is_not_moved`, for a file, an entry, a line and the binding |
| An entry unread all along | `unread_run_what_was_unread_all_along_undoes_no_move` |

The program that the checks had built was also run by hand in checkouts of
its own, with a `mise` that moves React from 18.2.0 to 19.0.0:

| checkout | end |
|---|---|
| no `.config/headwater.toml` | moved, exit 0 |
| a binding that links to a real file | moved, exit 0 |
| `.config` a link that loops; a folder at the binding's path | refused, exit 2 |
| a `Dockerfile` with `FROM $BASE` | moved, exit 0, with no line about it |
| React at 19.0.0 already, and at `catalog:` in a second `package.json` | not moved, exit 1 |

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
