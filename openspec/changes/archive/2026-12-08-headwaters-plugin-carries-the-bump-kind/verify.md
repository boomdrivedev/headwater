# Verify: headwaters-plugin-carries-the-bump-kind

The report on this change as the branch
`change/headwaters-plugin-carries-the-bump-kind` holds it at b332960, cut
from `bolt/headwaters-plugin-carries-the-update-path`. The whole checks
pass, every task is done, the change validates strictly, and every
requirement and scenario of its three specs is met by the work.

## The whole checks

`devenv shell -- moon run ':#check-static' ':#check-fast'`, the layer
`.config/sluice.toml` requires of `main` and every bolt and the fast
layer beside it, run once at b332960 on 2026-12-08: exit 0, 27 tasks
completed (2 cached: `nix:lint`, `nix:typecheck`), none failed.

| project | tasks |
|---|---|
| `core` | format, lint, typecheck, test |
| `lookups` | format, lint, typecheck, test |
| `cli` | format, lint, typecheck, test |
| `plugin-boomdrive` | format, lint, typecheck, test |
| `nix` | lint, typecheck |
| `site` | install, format, lint, typecheck, build |
| `root` | format, toolchain, versions, release |

Every test of every suite passed: 155 in `core`, 44 in `lookups`, 16 in
`cli` and 25 in `plugin-boomdrive`. The suites this change adds:

| project | suite | passed |
|---|---|---|
| `plugin-boomdrive` | `tests/bump.rs` | 9 |
| `plugin-boomdrive` | `tests/bump_run.rs` | 4 |
| `plugin-boomdrive` | `tests/kind.rs` | 1 |
| `plugin-boomdrive` | `tests/rules.rs` | 3 |
| `cli` | `tests/bump.rs` | 2 |

Each test a task names ran by its name and passed:
`bump_params_read_two_releases`, `bump_params_read_one_step_as_its_text`,
`bump_params_refused_each_kind`,
`bump_plan_moves_each_dependency_once_to_its_newest`,
`bump_plan_spells_the_move_from_the_checkout`,
`bump_plan_met_where_the_checkout_pins_the_release`,
`bump_plan_cannot_move_names_why`,
`bump_end_lines_name_each_dependency_and_step`,
`bump_end_exit_follows_each_end`,
`bump_run_commits_a_move_that_reaches_its_release`,
`bump_run_a_failed_move_leaves_no_change_behind`,
`bump_run_a_move_short_of_its_release_is_not_moved`,
`bump_run_refuses_a_checkout_with_changes`,
`bump_kind_reads_as_flume_reads_it`, `default_rules_read_as_a_policy`,
`default_rules_pass_another_sources_capture_by` and
`default_rules_send_every_capture` in `plugin-boomdrive`; and
`bump_binary_refuses_parameters_out_of_form` and
`bump_binary_names_a_dependency_with_no_move` in `cli`.

## OpenSpec

- `devenv shell -- openspec instructions apply --change headwaters-plugin-carries-the-bump-kind --json`:
  state `all_done`, 14 of 14 tasks complete, none remaining.
- `devenv shell -- openspec validate headwaters-plugin-carries-the-bump-kind --strict`:
  `Change 'headwaters-plugin-carries-the-bump-kind' is valid`, exit 0.

## Each spec against the work

### `release-bumps` (added)

- **The command reads a parameters file and a checkout.**
  `crates/headwater/src/main.rs` adds `headwater bump [--repo <dir>]
  <params>`, `--repo` defaulting to `.`. It reads the file, refuses an
  unreadable one as `params: <path> cannot be read`, reads the checkout
  with `read_repository`, plans and runs. No lookup is built or asked;
  every process it starts runs in the checkout. *A bump in the place*:
  met.
- **The parameters are one fact object per release.** `Params::read`
  reads a JSON list of at least one object, each `identity` through
  `Identity::parse` and each `version` of the alphabet D2 names, and
  `host-steps` as `none`, `unread`, one step as its text, or a list;
  absent is `Unread`, and every other fact, `move` among them, is read as
  nothing. Both scenarios are `bump_params_read_two_releases` and
  `bump_params_read_one_step_as_its_text`: met.
- **Parameters out of their form are refused whole.** One table test,
  `bump_params_refused_each_kind`, holds a case for each refusal the
  scenario lists (not JSON, an object, an empty list, a number, no
  `identity`, `identity` `react`, no `version`, `1.0.0;rm -rf ~`,
  `host-steps` `3`) and five more kinds, each answer compared whole. A
  refusal is `Ended::Refused`, which exits 2 before any plan or run;
  `bump_binary_refuses_parameters_out_of_form` shows exit 2, the output
  naming `params`, and no commit. *Each kind of refusal*: met.
- **A checkout that holds changes is refused.** `run` reads
  `git status --porcelain --untracked-files=no` first and refuses, naming
  each path, before any move; exit 2.
  `bump_run_refuses_a_checkout_with_changes` shows it naming
  `.config/headwater-watch.toml` with no move and no commit. *An edited
  manifest*: met.
- **Each dependency moves once, to the newest release the item names.**
  `plan` lists each identity once in the order of its first release and
  keeps the newest by `Dependency::rules().order`, the later where two
  are undecided, with that release's `Steps`.
  `bump_plan_moves_each_dependency_once_to_its_newest` is the scenario
  *Two releases of sluice in one item*: met.
- **The bump spells each move from the checkout.** Each `Move` is the
  checkout's declarations through `describe_move`, each once, with the
  range mark from `Rules::inside`; the parameters' `move` is never read.
  `bump_plan_spells_the_move_from_the_checkout` is the scenario *A move
  spelled from the checkout*, its one move `npm install react@19.0.0`:
  met.
- **A release the checkout already pins is met.** `Order::Older` or
  `Order::Same` against the pin is `Verdict::Met`, and the line reads
  `met <identity>: the checkout pins <pin>`.
  `bump_plan_met_where_the_checkout_pins_the_release` is *sluice moved
  already*: met.
- **A dependency the bump cannot move is named.** Declared nowhere, a pin
  unknown, a release `Undecided` against the pin, and a declaration that
  spells no move are each `Verdict::Cannot` with its why, and the run
  goes on. `bump_plan_cannot_move_names_why` covers both scenarios, *A
  dependency gone, and one with no move* and *A release the rules cannot
  order*, with react still moved:
  met.
- **Each move runs in the checkout and must reach its release.** Each
  move runs through `/bin/sh -c` in the checkout, inheriting the bump's
  environment, its stdout and stderr written to the bump's output. A
  non-zero exit, no tracked change, or a pin read again that is older or
  undecided leaves the dependency not moved.
  `bump_run_a_move_short_of_its_release_is_not_moved` is *A move that
  stops short of its release*. *A move that fails* is
  `bump_run_a_failed_move_leaves_no_change_behind`'s exit 1, named
  `<move> exited 1`; that the move's own output stands in the bump's is
  read from `carry`, which writes it before it reads the exit. Met.
- **Each moved dependency is one commit.** `git add --update` and a
  commit whose subject is `chore(deps): bump <name> from <pin> to
  <version>` and whose body is the moves; a dependency not moved has its
  tracked files restored by `git checkout HEAD -- .`, and where a restore
  fails no later dependency is moved.
  `bump_run_commits_a_move_that_reaches_its_release` (the watch list
  alone, untracked `cache/acme` left out) and
  `bump_run_a_failed_move_leaves_no_change_behind` (zod's commit holds
  zod's line alone) are the two scenarios: met.
- **The steps by hand of each moved dependency are named.** `lines()`
  gives `step by hand for <identity> <version>: <step>` for each named
  step and `notes unread for <identity> <version>: ...` for each moved
  dependency whose steps are `Unread`, as design D5 shows.
  `bump_end_lines_name_each_dependency_and_step` compares D5's lines
  whole, covering *A step named since the pin* and *A capture with no
  host-steps*: met.
- **The exit says how the bump ended.** `exit()` gives 2, then 1, then 3,
  then 4, then 0 in the spec's order, and the last line counts moved,
  met, not moved and with a step by hand.
  `bump_end_exit_follows_each_end` holds a case for each of the four
  scenarios and for exit 2; `bump_binary_names_a_dependency_with_no_move`
  shows exit 1 from the binary. Met.

### `bump-kind` (added)

- **The plugin holds one package of the kind.**
  `plugins/boomdrive/kinds/bump@1/kind.toml` declares the statechart kind
  `bump`, version 1, `lands = true`, its prompts under `prompts/`.
  `bump_kind_reads_as_flume_reads_it` reads it with
  `weir_kinds::read_package_dir` as `headwater/bump@1` and finds each
  prompt inside the package. *The package read as Flume reads it*: met.
- **The kind's first stage runs the bump.** `main` starts at `move`, of
  the machine `command`, its command `["headwater", "bump",
  "{{params}}"]`, `max_send_backs = 1`. *The move stage's command*: met,
  by the same test.
- **The place lands with no agent only where the bump passes.** `move`'s
  `passed` goes to `landing`, a final state, and its `failed` to `carry`.
  Both scenarios: met.
- **The carry stage settles each step and each dependency not moved.**
  `carry` is a `stage` of one agent, prompt `prompts/carry.md`,
  deliverable `report:{{state}}/carry.md`, `passed` to `landing`. The
  prompt, read by hand, says what each exit means, to read the output,
  to find each step met, carry it or stop short, to move each dependency
  not moved or stop short, and that its one way to ask is `flume needs
  --to ops`. *The carry stage's form*: met.
- **A failed submission goes to the fix stage.** `landing` takes
  `place.submission` `failed` to `fix`, a `stage` of one agent with the
  deliverable `commits` and the prompt `prompts/fix.md`, `passed` to
  `landing`. The prompt, read by hand, asks it to mend the change so the
  checks pass, or stop short with `flume needs --to ops`. *The merge
  queue fails the bump*: met.

### `default-rules` (added)

- **The plugin holds its rules as a policy weir reads.**
  `plugins/boomdrive/rules.toml` holds four `[[rules]]`, which
  `default_rules_read_as_a_policy` reads with `weir_policy::Policy::read`
  by name in order, each launching rule naming `<repository>`. *The rules
  read whole*: met.
- **Each rule matches headwater's captures alone.** Each rule's `when`
  holds `source` is `release`. `default_rules_pass_another_sources_capture_by`
  is *A capture of another source*: met.
- **A release an advisory names comes first.** `release-advisory-bump`
  (a patch or a minor, `headwater/bump`) and `release-advisory` (a
  person) each require `advisories` present and neither `none` nor
  `unread`, at `high`, with no window. Both scenarios are cases of
  `default_rules_send_every_capture`, and the priorities and windows of
  `default_rules_read_as_a_policy`: met.
- **A patch or a minor goes to the bump, gathered once a day.**
  `release-bump` launches `headwater/bump` at `low` with the window
  `0 6 * * *`. *A minor with no advisory* and *Advisories that could not
  be read* are cases of `default_rules_send_every_capture`: met.
- **Every other release goes to a person.** `release-to-a-person`
  matches every remaining release capture at `normal`; `rules.toml`'s
  header says a drive's policy changes its `person` to a `kind` and a
  `repository`. *A major with no advisory*: met.
- **Every capture of headwater's matches one rule.**
  `default_rules_send_every_capture` runs every level by every
  advisories form and holds the first rule each one matches. *Every
  level and every advisories form*: met.

## The rest of the work

- `Cargo.toml` pins every weir crate at `c499c74a`, with `weir-kinds` and
  `weir-policy` as the plugin's dev-dependencies (task 1.1).
- `docs/adr/0007-the-bump-spells-and-runs-its-own-move.md`, MADR, status
  proposed; 0007 is one past the highest number on `main` (0004) and on
  each `origin/bolt/*` branch (0006) (task 4.3).
- The site's how-it-fits page shows the bump's output from D5, the kind's
  statechart and the rule `release-bump`; `README.md`'s status names the
  kind and the default rules (tasks 5.2, 6.3, 7.2, 7.3). `site:typecheck`
  and `site:build` pass.
