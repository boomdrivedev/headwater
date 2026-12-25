# Verify: headwaters-rules-take-match-and-a-unit-for-each-time

The report on this change as the branch
`change/headwaters-rules-take-match-and-a-unit-for-each-time` holds it at
2364fa8f, cut from `bolt/headwaters-rules-have-their-lasting-form`. The
checks pass, every task is done and the change validates strictly. A later
reading of what changed since 48eb0f70 found two points open, so the change
does not hold yet, though it is archived.

## What is open

1. **A binding that is a link to nothing is read as missing.** `bump::read`
   (`plugins/boomdrive/src/bump.rs`) takes `NotFound` as no binding, and a
   link to nothing gives `NotFound`, for `.config/headwater.toml` and for
   `.config` itself. The bump goes on with no channel. A file with no rights,
   a folder and a link to itself are refused.
2. **A declaration that the new requirement names is passed over, and the
   bump says nothing of it.** Each was run through `bump::read`:
   - A whole file with no rights, a folder in its place or a link to nothing,
     for `mise.toml` and `package.json`. `Files::text` gives none, so the file
     is not even listed as unread.
   - An address that names the repository: `"f": "github:acme/forge#v1"`
     beside a lockfile that does not parse. The unread entry carries no
     address.
   - An entry of the dependency's name: `react` at
     `https://registry.npmjs.org/react/-/react-18.0.0.tgz`, and `requests` at
     `https://example.com/a/requests-2.whl`, since any two segments of a path
     are taken for a repository; `foo__bar` for `pkg:pypi/foo-bar`; and
     `requests[socks]` in a `requirements.txt` beside a lock that does not
     parse, whose place is a line and gives no name.
   - A watch-list entry with a mistyped key, whose `purl` names the dependency
     and whose `name` is another.

## What that reading found beside them

- **Each repository's main.** `bump::read` ran over a copy of 22, with each
  dependency declared. 21 refuse nothing. One refuses 33 of its 56, each for a
  `package.json` of its product that declares the package at `catalog:`, which
  truly pins it. No broken file, template or fixture stops a bump. The script
  moved none of the 33 before either, by the code: their readable pins lie in
  nested folders, and the move runs at the root. But exit 1 let an agent move
  them by hand, and exit 2 sends the whole bump to ops, with every other
  dependency that the day's bump gathers.
- **Other names.** An aliased npm package, a Cargo dependency with `package =`
  and a flake input of another name whose address names no repository are left
  behind in silence where they are unread, as on main. The requirement does
  not name these. The first two are read where their lock parses. A Python
  name with extras in a `pyproject.toml` is refused.
- **`moment`.** It takes a fraction of a second, `z` in lower case and a leap
  second at a month's end, and takes a number with a fraction and a number as
  text for none. A head with a fraction and its move in whole seconds are two
  moves. timber's plan gives whole seconds in both, `YYYY-MM-DDTHH:MM:SSZ`, and
  one form in one answer, so that does not come about.
- **Writes.** The one commit outside the tests takes its event from `input`.
- **The texts.** The requirements on a write and on a moment, and D6 of record
  0025, say what the code does. The two on a bump, and record 0031, say more
  than it does, by the two points above.

## The checks

`sluice exec bolt/headwaters-rules-have-their-lasting-form`, run once at
2364fa8f on 2026-12-25 with no command after it: exit 0, `passed: 32 tasks
(31 replayed)`, `recorded already under their keys for 2364fa8`. All but
`root:commits` are the results of earlier runs over the same content, which
sluice gave again. It took the checks that the branch affects since 53b6721:

| project | tasks |
|---|---|
| `core`, `lookups`, `store`, `command`, `cli`, `plugin-boomdrive` | format, lint, test |
| `store` | schema-generated |
| `cli` | dist-cases |
| `nix` | lint, typecheck |
| `site` | format, lint, typecheck, build |
| `root` | commits, format, licenses, openspec, release, release-cases |

It left out `site:release`, which runs only in the pool `forge`, so the
site's archive is not checked here.

## OpenSpec

- `devenv shell -- openspec instructions apply --change headwaters-rules-take-match-and-a-unit-for-each-time --json`:
  18 of 18 tasks complete, none remaining, `all_done`.
- `devenv shell -- openspec validate headwaters-rules-take-match-and-a-unit-for-each-time --strict`:
  `Change 'headwaters-rules-take-match-and-a-unit-for-each-time' is valid`.

## Each spec against the work

Each requirement was read against the code and its tests. Every test named
here is `ok` in the output of the run.

### `default-rules`

| scenario | where it is met |
|---|---|
| The keys of each rule | `plugins/boomdrive/rules.toml`; `default_rules_hold_their_condition_under_match` |
| Several facts in one table | `default_rules_send_every_capture`, in which a minor of the lookup `npm` goes to `release-bump`. The change left its assertions as they were, so each rule matches what it matched |

### `tiers-declaration`

| scenario | where it is met |
|---|---|
| Three spellings; Minutes and seconds | `Cadence::length` over weir's `parse_duration`; `c7_a_cadence_is_a_whole_number_and_one_unit` |
| A cadence in words; Several parts; A bare number; Under the least; Neither a text nor a number | the cases `cadence-in-words`, `cadence-in-parts`, `cadence-with-no-unit`, `cadence-under-the-least` and `cadence-that-is-no-text` of `c7_each_refusal_of_the_tiers_declaration`. Each answer is the one that design 3 gives |
| An identity with a version; One producer named on two channels; A branch left out | unchanged, and held by the other cases of the same test, 18 in all |

### `scan-report`

| scenario | where it is met |
|---|---|
| A cadence of a day; No cadence given | `TierReport::cadence_seconds`, with `cadence` left out of the JSON; `a_tiers_cadence_in_json_is_seconds` |
| The same tier as text | `a_tiers_line_gives_its_cadence_as_written` |

The two JSON scenarios are held on the report that `scan --json` prints,
and not through the command line.

### `timber-lookup`

| scenario | where it is met |
|---|---|
| A whole answer that is absent | `one_form_error_whole_answer_is_unreached`, for a scan and for a bump |
| One channel refused | `one_form_error_for_a_channel` |
| Notes that are absent | `one_form_error_for_notes_absent` |
| A version that says nothing of a break | `one_form_error_for_breaking_absent` |
| A break that could not be read | `one_form_error_for_breaking_unreadable` |
| The form of before | `dependency_channel_timber_a_refused_answer_is_unreached` and the `judged_version_answer_` tests, unchanged |
| A kind of a later timber | `one_form_error_of_no_known_kind` |
| An error with no message | `one_form_error_with_no_message` |
| A kind that is not known, for notes | `one_form_error_for_notes_of_no_known_kind` |
| An error that is no object, beside an answer | `one_form_error_that_is_no_object`: a text, a list, `false` and `null` |
| A head as text and a move as a number | `moment`, for `head_of` and `held`; `moment_in_both_forms_is_one_moment` |
| A text that is no moment | `moment_that_is_none_is_as_a_missing_one` |

`ok` alone tells the forms apart. The new form is held by answers written
from the accepted rule, and not by one recorded from a timber that prints it.

### `drive-store`

| scenario | where it is met |
|---|---|
| An event its check refuses | `c6_an_event_its_check_refuses_is_refused_whole` |
| The spoken versions | `SPEAKS`; `c6_each_spoken_event_is_generated` |
| A property that the version lacks; The same property in a read | `input_of` gives the JSON to the generated `check` before `Event::read`; `c6_a_write_with_a_property_its_version_lacks_is_refused`, at the top of the event and deeper |

### `release-bumps`

| scenario | where it is met |
|---|---|
| A cadence under the least | `bump::read`; `unread_binary_a_refused_binding_moves_nothing`, which runs the program, finds the line and exit 2, that timber was asked nothing and that each file is as it was |
| No binding | `bump::read` goes on where the file is not found; the `bump_binary_` tests run in a checkout with none |
| A file that does not parse | `unread_binary_a_declaration_of_the_dependency_moves_nothing` |
| An entry of the same name; A file of another ecosystem; A line that says nothing of what it declares | the cases of `unread_run_refuses_what_the_bump_rests_on` |
| A move that leaves a file unread | `unread_run_a_move_that_breaks_a_file_is_not_moved` |

That the binding is read after the base's revision is taken in was read in
`crates/headwater-command/src/command.rs`, where `take_in` comes before
`bump::read`. No test holds that order with a refused file.

## The points that a second reading found

That reading, of 71f53373, found three points and timber's moments as text.
Each is met at 2364fa8f, but for what is open above:

| point | what meets it |
|---|---|
| A write dropped a property that the schema lacks | task 4.1, `input_of` |
| A bump passed over a refused binding | tasks 4.4 and 4.7, `bump::read` |
| An `error` that is no object was passed over beside `answer` | task 4.2, `ok` |
| `moved_at` as text would have failed each timber lookup | task 4.3, `moment` |

Its other comparisons, of the rules' matches, of cadences that main read and
of the store's events, found no difference and were not run again.

## Beside the change

- timber's new forms, of an error and of a moment, are held by answers
  written from the accepted rules, and not by one recorded from a timber
  that prints them.
- Records 0030 and 0031 are `proposed`, until the person has seen them.
- Two matters under "Left for the planner" in the design stay open:
  headwater's own errors with `--json`, which are still text, and that
  `cadence_seconds` goes past the unit's words.
