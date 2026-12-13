# Verify: a-branch-pin-moves-only-to-its-branchs-head

The verification of `change/a-branch-pin-moves-only-to-its-branchs-head` at
`2813170`, against `bolt/headwater-holds-a-branch-pin-to-its-head`.

**Verdict: the work holds. The change is ready to archive.**

## The gate's checks

`sluice exec bolt/headwater-holds-a-branch-pin-to-its-head` ran one time
with no command. The result: **passed**. moon completed 20 tasks and all
20 passed. sluice recorded 19 check results for `2813170`. The twentieth
task is `site:install`, which is a dependency of the site's checks.

| project | format | lint | typecheck |
|---|---|---|---|
| core | passed | passed | passed |
| lookups | passed | passed | passed |
| store | passed | passed | passed |
| cli | passed | passed | passed |
| plugin-boomdrive | passed | passed | passed |
| site | passed | passed | passed |
| root | passed | n/a | n/a |

The gate runs no test (record 0004), and this stage runs no other suite.
The apply stage's last recorded runs passed:

- `core:test`: the core crate's whole suite.
- `lookups:test`: 53 integration tests and 8 unit tests.
- `cli:test-files -- --test scan`: 47 tests.
- `core:test-files -- branch_pin_move_`: 6 tests.
- `plugin-boomdrive:test-files -- --test bump_run`: 6 tests.
- `site:build`: the build passed, and it found all internal links valid.

## OpenSpec

- `openspec instructions apply --change a-branch-pin-moves-only-to-its-branchs-head --json`:
  the state is `all_done`, with 18 of 18 tasks done.
- `openspec validate a-branch-pin-moves-only-to-its-branchs-head --strict`:
  the change is valid.

## Requirements and scenarios

Each scenario was read against the code and against the test that
proves it.

### branch-lookup

- **The branch's head is its one release.** `git.rs` gives
  `BranchReleases` and `listed`. The version and the tag are the full
  commit, the date is the committer date, and the link is the commit
  page. The release is never a prerelease and never withdrawn. Proof:
  `branch_pin_lookup_lists_the_head_as_its_one_release`. Proof of the
  unreached listing that names `stabel` and GitHub's words:
  `branch_pin_lookup_no_such_branch_is_unreached`.
- **The head's notes are its commit's message.** The notes come from
  the same answer as the head: the message is `Text`, an empty message
  is `WroteNothing`, and a missing message is `Unread`. Proof:
  `branch_pin_lookup_gives_the_message_as_notes`,
  `…_an_empty_message_wrote_nothing` and
  `…_an_answer_with_no_message_is_notes_unread`.

### devenv-description

- **Each root input is a declaration.** The input `followed` is skipped
  (`flake.rs`, `NixLock::read`). Proof:
  `branch_pin_devenv_reads_each_root_input`.
- **Package URL identity.** An input of type `tarball` is unread and
  names its type. Proof:
  `branch_pin_devenv_an_input_of_another_type_is_unread`.
- **Pin from a tag ref.** A revision gives an unknown pin. Proof:
  `branch_pin_devenv_a_tag_moves_by_its_claims_and_devenv_update` and
  `branch_pin_devenv_reads_each_root_input`.
- **The revision that the lock records.** Proof:
  `branch_pin_devenv_carries_the_locked_revision`.
- **Claims are lines of devenv.yaml.** The input `devenv` has no claim.
  Proof: `branch_pin_devenv_claims_are_lines_of_devenv_yaml` and
  `…_an_input_devenv_adds_has_no_claim`.
- **A broken lock is unread.** Proof:
  `branch_pin_devenv_a_broken_lock_is_unread`. This test also covers a
  lock with no nodes and a checkout with no lock.
- **A tag moves by claims and `devenv update`.** Proof: the exact
  `sed … && devenv update sluice` string.
- **An input on a branch moves to a commit.** Proof:
  `branch_pin_move_a_devenv_revision_moves_by_its_claims` and
  `…_branch_moves_by_devenv_update`.
- **No edit it cannot spell.** Proof of a branch moved to a version:
  `branch_pin_move_a_devenv_branch_moves_by_devenv_update`, which ends
  with `25.05`. For a revision on no line, no devenv test exists, but
  `NixLock::edit_and_relock` is the shared code that gives the result.
  `flake.rs` proves that code with
  `branch_pin_move_a_flake_revision_on_no_line_spells_none`.

### lookup-binding

- **The names of the release lookups.** `RELEASE_LOOKUPS` contains
  `branch`. Proof: `branch_pin_release_lookups_left_out_bind_branch`.
- **A dependency on a branch is asked of the branch lookup alone.** The
  code is `scan::lookups_for`. Proof:
  `branch_pin_scan_asks_a_branch_dependency_of_the_branch_lookup_alone`.
  The proof for an unbound branch lookup that leaves the dependency
  known to no lookup:
  `dependency_channel_a_dependency_on_a_branch_is_asked_of_no_release_lookup`,
  with `release_lookups = ["github-releases"]`.

### nix-flake-description

- **An input on a branch moves to a commit.** Proof:
  `branch_pin_move_a_flake_revision_moves_by_its_claims`, which gives
  the exact `sed … && nix flake lock` string, and
  `…_branch_moves_by_nix_flake_update`.
- **No edit it cannot spell.** The existing tests of section 66 apply.
  New proofs: `branch_pin_move_a_flake_branch_moved_to_a_version_spells_none`,
  which also covers a lock with no revision, and
  `…_revision_on_no_line_spells_none`.

### pin-check

- **A branch held a commit on its line.** Proof that a pin in
  `devenv.lock` is refused, with its words, and that the check fails:
  `branch_pin_check_refuses_a_devenv_revision_only_beta_held`.

### release-bumps

- **Met or moved by its commit.** `bump::verdict` meets a pin that is
  the release. In all other cases, it moves the pin with no order asked.
  Proof: `branch_pin_plan_meets_schemas_at_the_release`, which gives the
  "pins" line and asks no channel. Also
  `branch_pin_plan_moves_schemas_by_its_devenv_move`, which gives the
  exact move and asks `stable`. Also
  `branch_pin_plan_an_unknown_commit_is_not_moved`. The commit subject
  `chore(deps): bump schemas from 3713d313… to 1a77e0c4…` is proved by
  `branch_pin_run_a_lock_at_the_release_is_committed`.
- **Each lock records its release.** `carry` reads the pin through the
  reading after the moves. Proof:
  `branch_pin_run_a_lock_at_another_commit_is_not_moved`, which gives
  `its locks record c0ffee…, not 1a77e0c4…` and restores the lock. The
  test uses `devenv.lock`. The scenario uses `flake.lock`, but `carry`
  has one path for both.

### release-captures

- **The move travels in the offer.** Proof:
  `branch_pin_capture_of_the_head_carries_the_move_to_it`. It checks the
  release `pkg:github/boomdrivedev/schemas@1a77e0c4…` and the exact
  devenv move.

### repository-reading and tiers-declaration

- **`devenv` is among the bound descriptions.** It comes after
  `nix-flake` in `reading::DESCRIPTIONS`. Proof:
  `branch_pin_reading_names_devenv_where_the_checkout_tracks_its_lock`,
  which reads `devenv` and `cargo`. Also
  `branch_pin_reading_binds_devenv_alone_where_named`.

### scan-report

- **Pinned at its commit.** The code is `Dependency::commit` and
  `Reading::pin`. Proof: `branch_pin_commit_*` and
  `branch_pin_report_two_commits_give_null`.
- **The head is the one newer release.** `report.rs` orders a release on
  a branch as `Same` or `Newer` against the pin, at level undecided,
  with `host_steps` from the release's own notes. Proof:
  `branch_pin_report_a_pin_behind_the_head_is_offered_the_head`,
  `…_a_pin_at_the_head_has_nothing_newer` and
  `…_a_pin_off_the_branch_is_offered_the_head`. Proof that a held answer
  at another commit does not stand:
  `branch_pin_held_a_kept_answer_at_another_commit_does_not_stand`.

## Records and claims

- Records 0014 to 0017 are in `docs/adr/`, and record 0013 is amended.
- `boom show` gives each decision as proposed:
  - `devenv-lock-is-read-by-a-dependency-description-of-its-own`
  - `a-dependency-on-a-branch-is-pinned-at-its-commit-and-offered-its-head`
  - `a-pin-on-a-branch-moves-to-a-commit-by-its-claims-or-its-lock`
  - `the-bump-meets-or-moves-a-dependency-on-a-branch-by-its-commit`
  - `headwater-offers-and-moves-a-pin-only-to-its-channels-head`, newest
    version `42d9354133ef`, which amends `b1f94cde073e`.
- The README, CLAUDE.md and the how-it-works page of the site name
  `devenv` and the bump to a branch's head.

## Observations

These observations do not block the archive.

- An input whose original names a ref and a revision together, as in
  `?ref=stable&rev=…`, spells `says` from the ref, so its move is
  `nix flake update <input>` or `devenv update <input>`. That move keeps
  the named revision, so `carry` names the dependency not moved and
  restores its files. The bump fails safe, but it cannot move such an
  input. No scenario covers this case.
