# Verify: headwaters-pin-check-fails-a-declaration-it-cannot-read

The work on `change/headwaters-pin-check-fails-a-declaration-it-cannot-read`
at `9062874`, against `bolt/headwaters-pin-check-fails-what-it-cannot-read`.
The work holds: the checks pass, every task is done, the change is valid,
and each requirement and scenario of its spec is met.

## Checks

`sluice exec bolt/headwaters-pin-check-fails-what-it-cannot-read`, run
once with no command after it, ran the checks the head affects, the
layer `check-static` that `.config/sluice.toml` requires: 20 tasks
completed, 19 checks passed and recorded under their keys for `9062874`,
none failed.

| project | tasks passed |
|---|---|
| `core` | format, lint, typecheck |
| `lookups` | format, lint, typecheck |
| `store` | format, lint, typecheck |
| `cli` | format, lint, typecheck |
| `plugin-boomdrive` | format, lint, typecheck |
| `site` | format, lint, typecheck (and `install`, which it depends on) |
| `root` | format |

No test runs in the gate (record 0004), and this stage ran no other
suite: the tests named below were read, not run, here.

## OpenSpec

- `openspec instructions apply --change headwaters-pin-check-fails-a-declaration-it-cannot-read --json`:
  state `all_done`, 6 of 6 tasks complete.
- `openspec validate headwaters-pin-check-fails-a-declaration-it-cannot-read --strict`:
  `Change 'headwaters-pin-check-fails-a-declaration-it-cannot-read' is valid`.

## Tasks

| task | where it is done |
|---|---|
| 1.1 `Types`, each description's `TYPES`, the third column, `types_of` | `reading.rs` (`Types`, `DESCRIPTIONS`, `types_of`); `TYPES` in each of the ten description modules, matching design D1's table; `config.rs` reads the names from the new column; `tests/reading.rs` `unread_scope_each_identity_is_of_its_descriptions_types` |
| 1.2 whether an entry names a dependency of the given types | `Config::names_dependency_of` and `Entry::names_type` in `config.rs`, with the six `unread_scope_` unit tests the task names |
| 2.1 `UnreadCheck.fails`, `Counts.unread`, `passed` | `check.rs` (`UnreadCheck`, `fails`, `judge`, `Check::passed`, head comment); `tests/check.rs` takes the binding as an argument, the lodash test carries no unread declaration, and the eight `unread_scope_` tests the task names |
| 2.2 the text's unread lines and count | `crates/headwater/src/check.rs` `text` and head comment; `tests/check.rs` expects `0 unread` and `"unread": 0` in the earlier tests, and adds the four `unread_scope_` tests the task names |
| 2.3 record 0012 amended | `git diff --stat -- docs/adr` names record 0012 alone; its head cites `a-gate-check-fails-what-it-cannot-read@8591711fbf84` and says the Boom decision was withdrawn into it; its D2 gives the scope and design D1's options not taken; no claim proposed |
| 2.4 the site and the README | `how-it-works.mdx` gives the scope, design D5's lines and `0 unread`; the README's "Holds each pin to its dependency channel" says so |

## Requirements and scenarios

**An unread declaration in the check's scope fails it.** `judge` marks an
unread declaration `fails` where `types_of` its description gives types
the binding names, counts it in `Counts.unread`, and `passed` requires
none; the binary exits 1 on a failed check.

- A Cargo.lock that does not parse: `unread_scope_check_binary_exits_1_on_an_unread_declaration_in_its_scope`
  (a real `Cargo.lock` that does not parse, under timber's `stable` for
  the prefix, the parser's words after `does not parse: `, exit 1), and
  `unread_scope_a_cargo_declaration_fails_where_the_binding_names_github`.
- A flake input of another type: `unread_scope_a_flake_input_of_another_type_fails`,
  with `flake.rs`'s own reason, which names the input's type.
- Every pin held and one declaration unread: `unread_scope_every_pin_held_and_one_unread_fails`.

**An unread declaration outside the check's scope fails nothing.** The
text gives `unread, and can declare no dependency the binding names`
with why; `Counts.unread` leaves it out.

- A go.mod that does not parse: `unread_scope_check_binary_exits_0_on_one_outside_it`
  and `unread_scope_a_go_declaration_fails_nothing_where_the_binding_names_github`.
- A flake input of another type where the binding names crates alone:
  `unread_scope_a_flake_input_fails_nothing_where_the_binding_names_crates_alone`.

**A description's scope is the types of identity it can declare.**

- The types each description can declare: each module's `TYPES` is
  the scenario's table, as `DESCRIPTIONS`' third column.
- A prefix of a type reaches every description of that type:
  `unread_scope_a_github_prefix_reaches_each_description_of_github`
  (eight fail; `go` and `container-images` do not).
- A prefix shorter than a type: `unread_scope_a_prefix_shorter_than_a_type_fails_every_unread`
  and `config::tests::unread_scope_a_prefix_shorter_than_a_type_names_every_type`.
- Every identity each description reads is of its types:
  `unread_scope_each_identity_is_of_its_descriptions_types`, which also
  holds that each description but `watch-list` read a dependency of
  each of its types.

**A dependency that has no dependency channel is not asked about**
(modified). The sentence that an unread declaration fails nothing is
gone from the requirement; `dependency_channel_a_dependency_with_no_channel_is_counted_and_not_asked`
holds lodash alone.

**The text gives each pin and the counts** (modified). Each unread
declaration's line follows the pins' lines, `<location> (<description>): unread: <why>`
or the line outside the scope, and the last line counts `<n> unread`.

- One pin refused: `dependency_channel_check_text_gives_each_pin_and_the_counts`, its last line with `0 unread`.
- One declaration unread: `unread_scope_check_text_names_an_unread_cargo_declaration`.

**One JSON document for a program** (modified). `UnreadCheck` serialises
its description, location, reason and `fails`, and `Counts` its `unread`.

- JSON for the gate's record: `dependency_channel_check_json_holds_what_the_text_gives`.
- JSON of an unread declaration: `unread_scope_check_json_marks_whether_each_unread_fails`
  (`Cargo.toml#/dependencies/serde` `fails: true`, `go.mod` `fails: false`, `"unread": 1`).

**The exit says whether every pin is held** (modified).

- Every pin held: `check_binary_passes_a_checkout_with_no_dependency_channel` exits 0.
- One pin refused: the earlier tests, unchanged.
- One declaration in the check's scope unread: `unread_scope_check_binary_exits_1_on_an_unread_declaration_in_its_scope`.

## Coherence

The code follows design D1 to D5: the types are a column of
`DESCRIPTIONS`, the scope reads `[[timber]]` and `[[git]]` entries alone
by spelling, an unread entry of no description fails, `Check.unread`
keeps the reading's order with `fails`, and the text gives D5's lines.
Record 0012 carries D6. No other spec in `openspec/specs/` states the
check's unread declarations.
