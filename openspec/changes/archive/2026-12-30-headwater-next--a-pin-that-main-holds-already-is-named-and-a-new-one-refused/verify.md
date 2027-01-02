# Verify: headwater-next--a-pin-that-main-holds-already-is-named-and-a-new-one-refused

This report covers the change as `change/headwater-next--a-pin-that-main-holds-already-is-named-and-a-new-one-refused` held it at 24af63e6 on
2026-12-30, cut from `bolt/headwater-next` at 4d0d7faa. By reading, the work
meets every requirement and scenario of the delta spec, and OpenSpec passes.
**No check or test of the code ran in this stage.** They are owed (below).

## The checks

`sluice exec bolt/headwater-next` was started once and never got past
`waiting: the host is full`. It was then ended by its process ID, on the word
passed on by boomdrive-ops that no whole gate and no test runs on this
computer, and that a verify stage judges by reading. It gave no verdict, and
the merge queue has no run of it.

Owed, on the Mac Studio at the bolt's newest head:

- The gate, `sluice exec bolt/headwater-next`: format, lint, types, specs.
- The tests, whole, of `core` and `command`, whose sources change, and of
  `lookups`, `store`, `cli` and `plugin-boomdrive` beside them. The tests
  that this change adds are named `revision_*`, `fallback_*`,
  `base_reading_*`, `base_*` and `settings_*` in `core`, and
  `base_check_*`, `base_json_*` and `base_text_*` in `command`.

The branch's commits do not say whether the apply stage ran any of them.

## OpenSpec

- `openspec instructions apply --change headwater-next--a-pin-that-main-holds-already-is-named-and-a-new-one-refused --json`: 12 of 12 tasks done. The
  tasks' own test runs are ticked as written, and are among the runs owed.
- `openspec validate headwater-next--a-pin-that-main-holds-already-is-named-and-a-new-one-refused --strict`: valid.

## The requirements and their scenarios

Each test named by `tasks.md` is in the tree. Tests are in
`crates/headwater-core/tests/check.rs` unless another place is given;
"command" is `crates/headwater-command/tests/check.rs`.

| requirement | where it is met | tests of its scenarios |
|---|---|---|
| A pin that the base holds fails nothing | `check.rs` `stand`, `pin_base`, `Check::passed` | `base_same_refused_pin_passes_and_is_named`, `base_pin_moved_to_another_refused_version_fails`, `base_new_refused_pin_fails_beside_a_standing_one`, `base_unreached_pin_on_both_sides_passes`; command `base_json_has_no_field_without_a_base` |
| The same version is what the channel is asked about | `same_version` | `base_commit_moved_behind_the_same_ref_fails`, `base_unknown_pin_stands_by_its_commit` (stands and moved) |
| Each pin of the base stands for one pin | `stand`, which takes each pin of the base once: own location first, then anywhere | `base_line_that_shifts_makes_no_pin_new`, `base_second_declaration_is_new` |
| The base is read from git alone | `Files::at`, `objects` (`--no-optional-locks`, `GIT_NO_LAZY_FETCH=1`) | `files.rs` `revision_files_are_the_commits_and_not_the_checkouts`, `revision_files_of_a_folder_have_its_paths`; command `base_check_writes_nothing` |
| A base that git cannot read refuses the check | `Files::failed`, `read_with_base`, `check_with_base`, before any ask | command `base_check_asks_nothing_where_the_base_cannot_be_read` (both scenarios, and the binary's exit 2) |
| What the base does not let be read makes a pin new | `BaseSettings::Refused`, `BaseCheck.unread` | command `base_check_lock_of_the_base_that_does_not_parse_makes_pins_new`; `settings_refused_in_the_base_make_every_pin_new`; `tests/reading.rs` `base_reading_with_a_link_for_the_settings_folder_refuses_them` |
| A pin whose channel the change moves is new | `settings_change`, `pin_base` | `settings_channel_moved_makes_a_standing_pin_new`, `settings_closer_entry_taken_out_moves_the_channel`, `settings_first_file_leaves_standing_pins` |
| A producer taken out is held to the base's channel | `Config::with_fallback`, `effective`; `scope` under it | `settings_producer_taken_out_is_held_to_the_bases_channel`, `settings_producer_taken_out_with_a_held_pin_passes`, `settings_unread_of_a_producer_taken_out_fails`; command `base_check_component_taken_out_still_refuses_its_archive` |
| A dependency description taken out is still read | the union in `with_fallback`, `descriptions_out` | command `base_check_description_taken_out_is_still_read`; `settings_description_taken_out_is_named` |
| The answer names each change of the settings | `BaseCheck.channels`, `base_lines` | `settings_channel_moved_to_one_that_holds_the_pin_passes_and_is_named`; command `base_text_names_each_change_of_the_settings` |
| The JSON says how each pin stands to the base | `PinBase`, `Counts.held_by_base`, each left out without a base | command `base_json_gives_one_pin_of_each_kind` |
| The text gives the pins that fail first | `text`, a stable sort by `fails`, then by the verdict | command `base_text_gives_a_refused_pin_first_without_a_base`, `base_text_gives_the_three_parts_in_order` |
| A pin the check cannot show held fails it (modified) | `verdict`, unchanged; `PinCheck::fails` | the tests from before, and those of the first row |
| A dependency that has no dependency channel is not asked about (modified) | `with_channels`, under the fallback | the tests from before; `settings_producer_taken_out_is_held_to_the_bases_channel` counts none |
| The exit says whether every pin is held (modified) | `Check::passed`, `command.rs` | `base_unread_on_both_sides_fails`; command `base_check_binary_exits_*` |

The link scenario is asserted in two halves: the reading gives `.config is not
a folder` as why the settings are refused, and refused settings make every pin
new and a refused one fail. No one test runs it from end to end.

## The record and the pages

Record 0036 is `proposed` and holds D1 to D4 and D7 with the paths not taken.
The README, `CLAUDE.md` and the site's page say what the code does, and name
no computer, person or private repository.

## Findings

None that the apply stage must do again. Four questions stay with design, as
`design.md` lists them under "What design must rule": a bolt's channel named
on main, a producer that leaves in two steps, one that leaves a channel that
cannot be asked, and one that never released on its channel.
