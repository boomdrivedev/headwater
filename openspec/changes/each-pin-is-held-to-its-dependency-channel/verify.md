# Verify: each-pin-is-held-to-its-dependency-channel

Branch `change/each-pin-is-held-to-its-dependency-channel` at `696418a`,
19 commits on `bolt/headwater-holds-each-pin-to-its-channel`.

**Verdict: the work falls short of one requirement, so the change is not
archived.** The bump decides whether a planned version is a timber
channel's head by the identity's rules under the default tag scheme, and
not by the dependency's own version rules, as release-bumps requires
(finding 1).

## The whole checks

Each layer ran once, as CLAUDE.md names it, on the branch as it stands.

| run | outcome |
|---|---|
| `devenv shell -- moon run ':#check-static'` | exit 0; 22 tasks completed (2 cached) |
| `devenv shell -- moon run ':#check-fast'` | exit 0; 32 tasks completed (2 cached); 370 tests passed, 0 failed, 0 ignored (core 212, lookups 56, cli 57, plugin-boomdrive 33, store 12) |

Each of the 41 tests the tasks name (the 40 `dependency_channel_` and
`check_binary_` tests, and `c7_each_refusal_of_the_tiers_declaration`)
ran in `check-fast` and passed.

## OpenSpec

| run | outcome |
|---|---|
| `openspec instructions apply --change each-pin-is-held-to-its-dependency-channel --json` | `state: all_done`; 18 of 18 tasks done |
| `openspec validate each-pin-is-held-to-its-dependency-channel --strict` | `Change 'each-pin-is-held-to-its-dependency-channel' is valid` |

The five records the tasks name, `docs/adr/0009` to `0013`, are written,
and `boom show` answers each of their decisions as proposed.

## Requirements and scenarios

| capability | requirement | met by |
|---|---|---|
| tiers-declaration | The file is refused where it misnames | `Config::parse`; the cases `named-twice`, `prefix-twice` and `no-branch` |
| tiers-declaration | A git entry names a branch | `GitBinding`, `Config::dependency_channel` |
| tiers-declaration | Each identity's dependency channel is its closest entry | `Config::closest`; `dependency_channel_a_branch_outright_beats_a_timber_prefix`, `dependency_channel_the_longer_prefix_wins` |
| lookup-binding | A dependency on a branch is asked of no release lookup | `scan::lookups_for`; `dependency_channel_a_dependency_on_a_branch_is_asked_of_no_release_lookup` |
| timber-lookup | Timber alone answers what the binding names for it | `scan::lookups_for`, `Config::timber_for`; `dependency_channel_a_branch_outright_is_never_asked_of_timber` and the earlier timber scan tests |
| timber-lookup | The versions a channel held | `timber::read_chain`; the three `dependency_channel_timber_` tests |
| branch-lookup | each of its four requirements | `git::Branches`; the eight `dependency_channel_branch_` tests |
| nix-flake-description | The revision the lock records | `flake.rs`; its two `dependency_channel_` tests |
| cargo-description | A git dependency's revision is the commit Cargo.lock resolves | `Lock::git_revision`; its two `dependency_channel_` tests |
| pin-check | each of its ten requirements | `headwater_core::check`, `headwater::check`, `Command::Check`; the nine core and six cli check tests |
| release-bumps | The command reads a parameters file and a checkout | `held_to_heads` in `main.rs` asks nothing where no planned move has a channel; `bump::asks`; `dependency_channel_a_move_to_the_head_stands` |
| release-bumps | A dependency moves only to its dependency channel's head | **not met in full**: finding 1. Its four scenarios pass |

## Findings

### 1. The bump holds a move to a timber head by the wrong version rules

release-bumps, *A dependency moves only to its dependency channel's
head*, says the bump moves a dependency only where the release the
parameters name is "a timber channel's head version, by the dependency's
version rules". Task 5.1, design D5 and record 0013 say the same.

`off_head` in `plugins/boomdrive/src/bump.rs` compares with
`Rules::of(&planned.identity, &TagScheme::default())`. The dependency's
own rules are `Dependency::rules`, `Rules::of(identity, tag_scheme())`,
which `bump::plan` and the check (`headwater_core::check::verdict`) both
use. The two differ for a dependency whose declaration states a calendar
version (`calendar = true`): its rules are `Rules::Calendar`, while
`off_head` reads it under `Rules::Semver`. The doc comment on
`hold_to_heads` says it uses the dependency's version rules, which is not
what it does.

What fails: a dependency on a timber channel whose declaration states a
calendar version, with the channel's head `2026.12.05` and parameters
naming `2026.12.5`. Calendar rules order the two `Same`, so the check
holds such a pin. `off_head`'s semver rules cannot read `2026.12.05`, so
the order is `Undecided` and the bump names the dependency not moved
although the release is the head. A head of `2026.10` and parameters of
`2026.10.0` fail the same way. The check and the bump then disagree about
one version.

Where the fix lies: `hold_to_heads` needs the dependency's rules, for
example carried on `Planned` from `bump::plan`, which already computes
them. A test should add a calendar-scheme dependency on a timber channel
whose head is spelled differently from the parameters, so that the move
stands.
