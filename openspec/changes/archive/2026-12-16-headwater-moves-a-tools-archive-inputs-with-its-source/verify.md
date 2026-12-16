# Verify: headwater-moves-a-tools-archive-inputs-with-its-source

Verified on `change/headwater-moves-a-tools-archive-inputs-with-its-source`
at `34438f0`, against `bolt/headwater-moves-a-tools-archives-with-its-source`
(`origin/bolt/headwater-moves-a-tools-archives-with-its-source`), on
2026-12-16.

**Outcome: the checks pass and the work holds; the change is ready to
archive.**

## The gate's checks

`sluice exec bolt/headwater-moves-a-tools-archives-with-its-source`, run
once with no command, ran the checks the repository names for what the
head touched against the bolt: 20 tasks completed, 19 recorded as passed
under their keys for `34438f0`, none failed. Among them each touched
crate's format, lint and type check (`core`, `lookups`, `store`, `cli`,
`plugin-boomdrive`) and the site's type check (`site:typecheck`: 14
files, 0 errors, 0 warnings, 0 hints).

## OpenSpec

- `openspec instructions apply --change headwater-moves-a-tools-archive-inputs-with-its-source --json`:
  `state: all_done`, each of the 9 tasks (1.1 to 1.5, 2.1, 3.1 to 3.3)
  `done: true`.
- `openspec validate headwater-moves-a-tools-archive-inputs-with-its-source --strict`:
  `Change 'headwater-moves-a-tools-archive-inputs-with-its-source' is valid`.

## The tasks' own verifications

No gate runs a test, so each test filter the tasks name was run through
its project's `test-files` task, inside `devenv shell`:

| command | result |
|---|---|
| `moon run core:test-files -- archive_input_` | 12 + 2 passed, each `archive_input_` test of `flake.rs`, `devenv.rs` and `tests/check.rs` |
| `moon run core:test-files -- flake::tests::` | 30 passed (the earlier flake tests, `sixty_six_` among them) |
| `moon run core:test-files -- devenv::tests::` | 10 passed |
| `moon run core:test-files -- --test check archive_input_check_` | 2 passed |
| `moon run plugin-boomdrive:test-files -- --test bump` | 20 passed (the 3 `archive_input_plan_` tests and every earlier plan test) |
| `moon run plugin-boomdrive:test-files -- --test bump_run archive_input_run_` | 2 passed |
| `moon run site:build` | 6 pages built |

`boom show` answers both decisions as proposed:
`a-tools-archive-input-is-a-pin-of-the-tool-at-the-tag-its-address-names`
(`2d9158301610`) and `the-bump-attests-the-tag-a-timber-channels-head-spells`
(`aea98e372284`), each binding headwater and resting on
`dependency-channels-are-named-in-headwater-and-checked-in-the-merge-gate@2d744bb7200c`
and `the-flakes-set-is-each-tool-at-a-release-tag@a631c6c0bcf3`.
Records 0022 and 0023 are in `docs/adr/`, `status: proposed`. The README,
CLAUDE.md and `site/src/content/docs/how-it-works.mdx` say what tasks 1.5
and 3.3 ask, read by hand (record 0001).

## Requirements and scenarios

### nix-flake-description

| requirement / scenario | met by |
|---|---|
| An input on GitHub has a Package URL identity (modified): a tarball input | `NixLock::declaration` reports every input not on GitHub and no archive input unread, its reason naming `type tarball`; the earlier test of `https://example.invalid/rex.tar.gz` (`flake.rs`) still passes |
| An archive input is a declaration of its tool: flume's archive for one system | `Archive::of`, `archive_declaration`; `archive_input_flumes_archive_is_a_declaration_of_flume` |
| — a file of a GitHub release | `Archive::of` refuses a file not named `<repo>-…` (`repo` is `download`); `archive_input_a_github_release_file_is_unread` |
| — an address that names no version | `TagScheme::of_ref("latest")` is none; `archive_input_an_address_naming_no_version_is_unread` |
| — a tarball read as a flake | `archive` requires `flake: false`; `archive_input_a_tarball_read_as_a_flake_is_unread` |
| An archive input is pinned at the version its address names: flume's archive at v0.56.0 | `archive_input_is_pinned_at_its_tag_with_no_revision` (pin `0.56.0`, prefix `v`, no revision) |
| An archive input's claims are the lines that give its address: two systems on two lines | `archive_claims` matches `/<owner>/<repo>/<tag>/<file>` with regard to case; `archive_input_claims_are_the_lines_of_its_address`. The GitHub input's claims match `github:<owner>/<repo>` alone, so an archive's line is never its source's claim |
| A tool's archives and its source are one dependency: flume's source and three archives | `archive_input_one_dependency_of_the_source_and_three_archives` |
| — an archive left behind | `archive_input_one_dependency_pinned_at_an_archive_left_behind` |
| An archive input moves by its claims and its lock: flume's archive to 0.57.0 | `describe_move` takes an archive's reference from its address's tag; `archive_input_move_to_a_tag_attested` compares the spec's command |
| — no tag attested | `archive_input_move_with_no_tag_attested_is_none` |
| — an address named on no line | `archive_input_move_named_on_no_line_is_none` |

The devenv description reads no archive input (`DEVENV.archives` is
`false`): `archive_input_devenv_reads_no_archive_input`.

### pin-check

| requirement / scenario | met by |
|---|---|
| An archive input is a pin held to its tool's channel: flume's source and its archives on stable | `archive_input_check_holds_flumes_four_pins_by_stable`: four pins held by `stable`, one at `flake.lock#/nodes/flume-aarch64-darwin`, the check passes |
| — an archive only beta held | `archive_input_check_refuses_an_archive_only_beta_held`: the pin at `flake.lock#/nodes/flume-aarch64-linux` refused with `flume-aarch64-linux's stable never held 0.57.0; its head is 0.56.0`, the check fails |

The check's code is unchanged, as the design's non-goals say.

### release-bumps

| requirement / scenario | met by |
|---|---|
| The bump attests the tag of a timber channel's head: a flake input at a tag on stable | `verdict` attests `dependency.tag_scheme().tag_of(version)` for a `DependencyChannel::Timber`; `archive_input_plan_moves_a_flake_input_at_a_tag_on_stable` (the spec's move for line 42, and `asks` asks `stable`) |
| — a flake input at a tag on no channel | no tag attested for any other dependency; `archive_input_plan_a_flake_input_on_no_channel_spells_no_move` (`flake.lock#/nodes/cli spells no move`, no channel asked) |
| A tool's source and its archives move together: flume to stable's head | `archive_input_plan_moves_flumes_source_and_archives_in_the_locks_order`: four moves, lines 40, 44, 48, 52, in that order |
| — every input reaches the release | `archive_input_run_every_input_at_the_release_is_one_commit`: one commit `chore(deps): bump flume from 0.56.0 to 0.57.0` of `flake.lock` and `flake.nix` |
| — an archive left behind | `archive_input_run_an_archive_left_behind_is_not_moved`: `its pin 0.56.0 is short of 0.57.0`, no commit, `flake.nix` and `flake.lock` as the last commit holds them |

`verdict` now takes the dependency's channel in place of `on_branch`; it
reads a branch exactly as `Reading::on_branch` did
(`DependencyChannel::Git`), and the earlier branch-pin plan tests pass.

## Findings

None.
