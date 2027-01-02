# Verify

Head read: 6f429ddc, against bolt/headwater-is-on-prototype. The work holds by
reading. No compiler, lint or test has run on it: the merge queue is the first
to run them.

## Checks

| Check | Outcome |
|---|---|
| `sluice exec bolt/headwater-is-on-prototype`, the gate | not run |
| clippy, each test, the site's type check | not run, here or in the apply stage, as its commits say |
| `root:format`, `plugin-boomdrive:format`, `command:format`, `site:format` | pass |
| `root:openspec` | pass: 36 specs, 1 open change, which archives to specs that pass |

The gate runs clippy, which compiles. The person's word of 2 January 2027 is
that an agent here runs no build, check, clippy or test, and that it stands
over the stage's words, so the stage's order to run the gate was left out. The
merge queue compiles and lints on the bolt, and the tests run once before main.

## OpenSpec

- `openspec instructions apply --change a-bump-takes-a-folder --json`: 9 of 9
  tasks complete, state `all_done`. The "Done when" of 1.1 to 3.1 and of 4.2
  names test, lint or type-check runs that nobody has made. Those ticks say
  that the work is written, not that it passed.
- `openspec validate a-bump-takes-a-folder --strict`: valid.
- `openspec validate --specs --strict`: 36 passed, 0 failed.
- Each requirement of the delta has at most 500 signs; the longest has 487.

## Requirements, read against the code

| Requirement | Where it is met | Its test, not run |
|---|---|---|
| The parameters are one fact object per release | `Params::read` | `bump_params_read_two_releases`, `bump_params_read_one_step_as_its_text` |
| The parameters can name one folder | `Params::read`, `folder_named` | `folder_params_read_one_folder`, `folder_params_never_leave_the_checkout`, the table `bump_params_refused_each_kind` |
| A folder that the checkout does not track is refused | `bump::folder`, called after `take_in` in `command.rs` | `folder_run_refuses_what_git_tracks_no_file_under` |
| A bump for a folder goes by the folder alone | `command.rs` hands the folder to `read`, `planned` and `run`; `take_in` gets the whole checkout | `folder_binary_moves_one_of_two`, `folder_run_made_again_moves_its_folder_alone` |
| A bump in a folder changes no tracked file outside it | `carry`, and the restore by `:/` in `run` | `folder_run_a_move_that_reaches_outside_is_not_moved`, `folder_run_a_failed_move_is_undone_outside_too` |
| The bump says which folder it moved | the line in `command.rs`, the body in `carry` | `folder_binary_moves_one_of_two`, `folder_run_commit_names_its_folder` |
| A launch of the kind can be for one folder | the command in `kind.toml` is unchanged, and the folder is in the parameters | `folder_binary_moves_one_of_two` |
| Each agent is told of the bump's folder | `prompts/carry.md`, `prompts/fix.md` | none: read by hand, since no test reads Markdown |

The scenario "Settings at the root" has no test of its own. `bump::read` joins
`.config/headwater.toml` to the folder and looks no higher, so it holds by
reading.

`kind.toml` changes in comment lines alone. Record 0037 has the front matter
keys of record 0036 and is the one record of its number. The site's example
output has the form that `folder_binary_moves_one_of_two` holds.

## Rules

No demand of a rule was found that no task carried. Three points for a reader:

- `wrong-input-is-one-table-of-cases-for-each-input`: the folder's rows are in
  the one table, as the rule asks. Seven of the eleven show one kind of
  refusal, a path that is no folder inside the checkout, where the rule asks
  one case for each kind. The expected words are in the test's code, as that
  table had them before this change, where the rule asks a snapshot.
- `a-bumps-commit-names-each-version-it-took-and-the-tree-it-made`: the bump
  wrote no trailer before this change and writes none now. The proposal names
  it out of scope.
- `a-change-that-leaves-a-part-of-a-design-out-plans-that-part`: no capture
  names a folder, so no rule launches a bump for one yet. The design asks
  headwater for "one parameter", which is built, and no accepted claim holds
  the rest, so the rule asks for no unit. No unit for it is beside this one in
  its bolt.

## Artifacts

The design `boomdrive-examples`, draft 4, opened. It asks headwater for a bump
for a folder by one parameter of the kind, with the folder's own settings and
lock. The work gives that. Its picture of an update, in which Headwater moves
the line in `playgrounds/next` by itself, needs the capture named above.
