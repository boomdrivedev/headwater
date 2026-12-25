# Verify: headwaters-rules-take-match-and-a-unit-for-each-time

The report on this change as the branch
`change/headwaters-rules-take-match-and-a-unit-for-each-time` holds it at
71f53373, cut from `bolt/headwaters-rules-have-their-lasting-form`. The
checks pass, every task is done and the change validates strictly, and every
scenario of its five specs has a test that passes. A second reading, against
main at bb8544dc, found three points open, so the change does not hold yet
and is not archived.

## What is open

1. **A write drops what the schema lacks, and says nothing.** `input`
   (`crates/headwater-store/src/drive_store.rs`) gives an event's JSON to
   `Event::read`. At the older pin of weir that refused a property that the
   version lacks. At 36a474cb it leaves the property out, and the generated
   doc says that a writer holds its JSON to `check` first. `input` does not,
   and the store's own check then sees only what is left. The same
   `v1.Scanned` with one property more is refused at bb8544dc
   (`additionalProperties`) and taken at 71f53373 with the property gone. No
   event that headwater writes today holds such a property, so nothing is
   lost yet: the guard is.
2. **A bump on a refused file says nothing of it, and passes its channel
   by.** With `cadence = "30m"` and a `[[timber]]` entry for the tool,
   `headwater bump` ran `mise use ubi:acme/cli@1.3.0` and never asked the
   channel. With `1d` it asked, and did not move a tool whose channel was not
   reached. No line of the output names `.config/headwater.toml`. main does
   the same. `bump` reads the checkout by `read_repository`, whose
   `unread_declarations` it does not look at; `check` refuses the file at
   exit 2.
3. **An `error` that is no object is passed over beside `answer`.** `ok`
   (`crates/headwater-lookups/src/timber.rs`) reads
   `{"error": "lost", "answer": "ok", "value": false}`, and the same with a
   list, as the value `false`. For a version's `breaking` that is "no
   breaking change". The requirement "An error of timber that is not known is
   still an error" and design 5 make it an answer of no form. No timber is
   known to write it.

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

## The second reading

Each was run at bb8544dc and at 71f53373, from copies outside the place, and
no test of it is kept.

| what was asked | what was found |
|---|---|
| Each default rule matches the same captures | 36,288 captures, over four sources and a level, advisories and a lookup that are missing, empty, of another type, a list or a word in another case: the same first rule, priority, window and repositories, or the same refusal of the facts, for each. 15,120 of them stop at one refusal, of an empty list that the test itself added |
| Each cadence that main read is the same length | main took a number with no leading zero and `h`, `d` or `w`, up to `i64::MAX` seconds, and weir's reader takes each as the same length. What is newly taken is in `s` or `m` and an hour or more |
| A refused file is said each time | `scan`, its JSON and `capture` name it at each run, twice in a row, and `check` refuses it. `bump` does not: point 2 |
| An error in either form ends alike | `absent`, `refused` and `unreadable` end alike in both forms for a whole answer, a head, notes, `breaking` and the end of a run's questions. `Other` and `Unknown` end as a failure everywhere, and never as an answer. An `error` object beside `answer` is an error, and a value with a member `error` of its own is a value. An `error` of another type is point 3 |
| The events are those of before | eight events give the same input, and four, written to a store, the same bytes in its event log. The state read back is the same, also where this change reads main's store. An unknown property is point 1 |
| No child and no record is left | after a write stopped by `KILL`, `TERM` or `INT` its child and record stand until the next write, which ends both. Two processes that write at once, to one drive and to two, leave none |
| Who reads `cadence` in a scan's JSON | none, on main in the 22 clones |

## Beside the change

- weir's generator at the new pin writes a reader that leaves out a
  property that an event's version lacks, where the older one refused the
  event. For a read that is what the family asks. For a write it is point 1
  above.
- timber's own change of its errors, being built, also gives `moved_at` as
  text in place of a number, under protocol 10, and its plan has headwater
  read both before it lands. `head_of` and `held` read a number alone, and
  `spoken` takes any protocol from 8 on, so each lookup of a timber channel
  would then fail with "no version or moment". This change's design takes the
  value of an answer as unchanged. Which change reads the text is for the
  design to say.
- Record 0030 is `proposed`, until the person has seen it as a record.
- Two matters under "Left for the planner" in the design stay open:
  headwater's own errors with `--json`, which are still text, and that
  `cadence_seconds` goes past the unit's words.
