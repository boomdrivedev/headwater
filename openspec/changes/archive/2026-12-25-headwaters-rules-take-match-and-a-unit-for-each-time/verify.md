# Verify: headwaters-rules-take-match-and-a-unit-for-each-time

The change holds at 1475059e. The checks pass, every task is done, the
change validates strictly, and each requirement and scenario of its six
specs is met. A second reading, of what changed since 290bc35d, found
nothing open. The commits after 1475059e hold this report and the archive,
and no code.

## The checks

The whole gate, run at 1475059e on 2026-12-25 with no command after it:
exit 0, `passed: 32 tasks (31 replayed)`. The run before it at the same
commit passed the same 32 tasks with 16 replayed. A replayed task gives the
result of an earlier run over the same content. The gate left out
`site:release`, which runs only in the pool `forge`, so the site's archive
is not checked here.

## The second reading

**What an unread declaration is known by.** `known_by` knows a line, and a
node of `flake.lock` or `devenv.lock`, by the count of its reason in its
file, and every other place by its name:

| file | the place of an unread declaration | known by |
|---|---|---|
| `flake.lock`, `devenv.lock` | `#/nodes/<node>`, which a new lock can name anew | count |
| `go.mod`, `requirements*.txt`, `.tool-versions`, a workflow, a `Dockerfile` | a line | count |
| `package.json`, `Cargo.toml`, `pyproject.toml`, `mise.toml` | the table and the key or name | name |
| the watch list | the entry's name, or its number where it has none | name |
| any file that does not parse | the file | name |

- `is_a_node` asks for `#/nodes/`, which only those two locks' places hold.
- No other lock gives a place of its own. `package-lock.json`,
  `npm-shrinkwrap.json`, `bun.lock`, `pnpm-lock.yaml`, `yarn.lock`,
  `Cargo.lock`, `uv.lock` and `poetry.lock` are read for the version of an
  entry of a manifest, and what is unread of them is given at that entry. Its
  name stands over a move, whatever the lock's own order. One of these that a
  move leaves broken makes each such entry newly unread, so the move is
  undone.
- An entry of the watch list with no name is known by its number, which an
  entry put in above it would change. No move that headwater spells edits
  the watch list.

**The swap.** `unread_run_a_move_that_breaks_a_file_is_not_moved` runs the
swap of `react` in a `package.json` through `bump::run`, and finds no commit
and no changed tracked file.
`unread_run_what_was_unread_all_along_undoes_no_move` commits a move beside
an entry, two shifted lines and a renamed node that were unread before it.

**`carry.md`.** `headwater bump` prints the `unread` lines before its report,
as the prompt says. They follow a `took in` line and the output of the moves.

- The package `bump@2` is published with the older words in v0.8.0, v0.9.0
  and v0.10.0, the same content in each. Boomdrive's set pins v0.6.1, whose
  plugin holds `bump@1`, and so does the host of this reading.
- The new words change the package's hash, and Flume refuses a launch whose
  lock records another one. No lock that this reading could see records
  `headwater/bump`: not the host's, nor a `.config/flume.lock` on any branch
  of the host's clones, as each was last fetched. So the kind keeps its
  version. A lock on another host was not read. One that records `bump@2` as
  published has to record it again before its next launch.
- A place keeps the prompts of its launch, and runs the program that its host
  has. One that began under the older words, on a host that then takes the
  new program, can meet an `unread` line that its prompt does not explain.
  The line gives the place and the reason, and changes no exit, and the older
  words ask for nothing on it, so at worst the report leaves it out. A
  dependency kept back has its reason in its own line, and a refused binding
  is exit 2, which the older words send to the drive's ops.

**The texts.** The requirement "A move that leaves a file unread is no move",
design 8, record 0031's D4 and the site's page say this comparison as the
code makes it.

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
