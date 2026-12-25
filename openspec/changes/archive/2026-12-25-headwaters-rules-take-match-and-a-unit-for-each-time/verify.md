# Verify: headwaters-rules-take-match-and-a-unit-for-each-time

The report on this change as the branch
`change/headwaters-rules-take-match-and-a-unit-for-each-time` holds it at
71f53373, cut from `bolt/headwaters-rules-have-their-lasting-form`. The
checks pass, every task is done, the change validates strictly, and every
requirement and scenario of its five specs is met.

## The checks

`sluice exec bolt/headwaters-rules-have-their-lasting-form`, at 71f53373 on
2026-12-25 with no command after it: exit 0, `passed: 32 tasks (31
replayed)`, `recorded already under their keys for 71f5337`. So all but one
of the results are those of earlier runs over the same content, which
sluice gave again; `root:commits` ran anew. It took the checks that the
branch affects since 53b6721:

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

A first call was made from the change's own folder. sluice refused it at
exit 3, since the folder is not the root of a repository, before any check
began. The run above is the only one that ran checks.

## OpenSpec

- `devenv shell -- openspec instructions apply --change headwaters-rules-take-match-and-a-unit-for-each-time --json`:
  11 of 11 tasks complete, none remaining.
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

`ok` alone tells the forms apart. The new form is held by answers written
from the accepted rule, and not by one recorded from a timber that prints it.

### `drive-store`

| scenario | where it is met |
|---|---|
| An event its check refuses | `c6_an_event_its_check_refuses_is_refused_whole` |
| The spoken versions | `SPEAKS`; `c6_each_spoken_event_is_generated` |

## Beside the change

- weir's generator at the new pin writes a reader that leaves out a
  property that an event's version lacks, where the older one refused the
  event. A commit is still held to the whole check.
- Record 0030 is `proposed`, until the person has seen it as a record.
- Two matters under "Left for the planner" in the design stay open:
  headwater's own errors with `--json`, which are still text, and that
  `cadence_seconds` goes past the unit's words.
