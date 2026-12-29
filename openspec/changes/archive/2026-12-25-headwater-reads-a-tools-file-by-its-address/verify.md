# Verify: headwater-reads-a-tools-file-by-its-address

The report on this change as the branch
`change/headwater-reads-a-tools-file-by-its-address` holds it at b5306b55,
cut from `bolt/headwater-moves-a-pin-to-a-file-of-a-release`. The checks
pass, every task is done, the change validates strictly, and each of the 25
requirements and 66 scenarios of its nine specs is met by the work.

## The checks

`sluice exec bolt/headwater-moves-a-pin-to-a-file-of-a-release`, run once at
b5306b55 on 2026-12-25 with no command after it: exit 0, `passed: 32 tasks
(29 replayed)`, `recorded 3 results under their keys for b5306b5`. So 29
results are those of earlier runs over the same content, which sluice gave
again, and three ran anew. It took the checks that the branch affects since
09d07ba:

| project | tasks |
|---|---|
| `core`, `lookups`, `store`, `command`, `cli`, `plugin-boomdrive` | format, lint, test |
| `store` | schema-generated |
| `cli` | dist-cases |
| `nix` | lint, typecheck |
| `site` | format, lint, typecheck, build |
| `root` | format, licenses, commits, openspec, release, release-cases |

It left out `site:release`, which runs only in the pool `forge`, so the
site's archive is not checked here.

Every test that the tasks name to add or change is in the output, each `ok`.
The two that task 1.1 replaces are gone from the tree.

## OpenSpec

- `devenv shell -- openspec instructions apply --change headwater-reads-a-tools-file-by-its-address --json`:
  state `all_done`, 26 of 26 tasks complete, none remaining.
- `devenv shell -- openspec validate headwater-reads-a-tools-file-by-its-address --strict`:
  `Change 'headwater-reads-a-tools-file-by-its-address' is valid`.

## Each spec against the work

Each requirement was read against the code and its tests.

### `nix-flake-description`

| requirement | where it is met |
|---|---|
| A GitHub release's file names its repository and its tag | `Archive::of` and `Archive::is_of` in `flake.rs`; the tests `release_file_has_any_name`, `_of_a_component_reads_under_its_binding`, `_of_an_unnamed_component_is_unread`, `_at_another_github_address_is_unread` |
| A file named for its version moves with its tag | `Archive::at`, `with_version`, `in_a_command`; the three tests `file_name_` |
| The inputs of one dependency at a tag move in one command | `NixLock::describe_tag_moves` and `moves::describe_moves`; `one_lock_for_a_source_and_three_files`, `_edits_two_inputs_on_one_line`, which runs the `sed`, `_names_an_input_that_no_line_gives` |
| An archive input is a declaration of its tool | `NixLock::archive`; `release_file_is_a_pin_of_its_repository` and the tests `archive_input_` |
| An archive input's claims are the lines that give its address | `archive_claims`; `release_file_claims_are_the_lines_of_its_address` |
| An archive input moves by its claims and its lock | `tag_edits`; `release_file_moves_at_its_tag` |
| An archive's file is named for its repository or its component | `Archive::is_of`; the tests `component_archive_`, and `release_file_has_any_name` for a GitHub file under a binding that names another component |

### `devenv-description`

| requirement | where it is met |
|---|---|
| An archive input of devenv.lock is read as a flake's is | `devenv::read` takes the binding, and `reading.rs` gives it; `devenv_file_is_a_pin_of_its_repository`, `devenv_file_reads_under_its_binding` |
| An archive input of devenv.lock moves alone | `devenv_file_moves_by_devenv_update`, `one_lock_leaves_devenvs_inputs_apart` |
| An input on GitHub has a Package URL identity | the one reason that both locks give; the tests `repository_scope_` of the core and the command line |

### `release-files`

| requirement | where it is met |
|---|---|
| A file's new address is the one its move writes | `flake::archive_at`, which the edit shares through `Archive::at`; `files_at_the_new_version` |
| A file is asked for by GET, and its body is not read | `HostHttp::status` and `release_files::ask`; the three tests `status_`, against a server on `127.0.0.1`, and `files_there_and_not_there`, `files_not_known_say_why`. The thirty seconds are the limit that the agent of every other request has |
| A file is asked for in the first hour alone | `release_files::to_ask`; `files_within_the_hour_alone`, `files_of_no_timber_channel_are_none`, `files_named_once` |

### `scan-report`, `command-line` and `pin-check`

| requirement | where it is met |
|---|---|
| A newer release names each file that is not there yet | `scan::missing_files` and `ReleaseReport::missing_files`; the tests `missing_files_scan_`, `missing_files_stand_on_the_release`, `missing_files_are_an_empty_list_where_none_was_asked_for` |
| The text gives each file that is not there yet | `render.rs`; `missing_files_text_gives_a_line_each` |
| An archive input is a pin held to its tool's channel | `release_file_never_held_is_refused`, `release_file_with_no_channel_is_not_asked_about`, and the tests `archive_input_check_` |

### `release-captures`

| requirement | where it is met |
|---|---|
| A release is offered once its files are there | `DriveRelease::waiting` and the plugin's `run`; the four tests `missing_files_capture_`, and `missing_files_run_offers_it_once_the_file_is_there` over two runs. After the hour no file is asked for, so nothing waits: `missing_files_scan_asks_for_none_after_the_hour` |
| The move travels in the offer | `moves` in the plugin's `lib.rs`; `one_lock_capture_carries_one_move` |

### `release-bumps`

| requirement | where it is met |
|---|---|
| A version whose file is not there yet moves nothing | `Plan::with_files` and `Verdict::NotYet`, before any move runs; `not_yet_plan_moves_none_of_four`, `not_yet_lines_name_the_file`, `not_yet_exit_beside_a_dependency_that_moves`, and `not_yet_run_leaves_every_line_and_the_next_try_moves_it` for the next try |
| A file that is not known to be missing holds back no move | `not_yet_plan_moves_where_a_file_is_not_known`, `not_yet_plan_asks_for_none_after_the_hour`; a lock that then fails is any move that fails, `bump_run_a_failed_move_leaves_no_change_behind` |
| The command reads a parameters file and a checkout | `planned` in the command's `bump.rs`; the three tests `bump_` there |
| The bump spells each move from the checkout | `spelled` over `describe_moves`; `bump_plan_spells_the_move_from_the_checkout` |
| A tool's source and its archives move together | `archive_input_plan_moves_flumes_source_and_archives_in_the_locks_order` |
| A bump with nothing left to do says why | `Planned::nothing_left` and `Ended::lines`; `nothing_left_end_lines_of_each_case`, `not_yet_lines_name_the_file` |

### `bump-kind`

| requirement | where it is met |
|---|---|
| No agent moves a dependency with nothing left to do | `prompts/carry.md`, read by hand, since no task reads a Markdown file for its words: it tells the agent to leave alone each dependency whose line says that nothing is left to do, or that a file is not there yet, to carry no step for it, and to ask no one about it |

## The rest of the tasks

Record 0030 is there, `proposed`, and names what it replaces of record 0022
and adds to record 0026. The site, the README, CLAUDE.md and the comment of
`kind.toml` say what is built. They were read by hand.

## What was not run

No test runs `nix flake lock` or asks GitHub or timber's registry: the
change's tasks leave both out. The lock is a prepared file in the bump's run,
and each server's answer is one written in the test.
