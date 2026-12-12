# Verify: each-pin-is-held-to-its-dependency-channel

Branch `change/each-pin-is-held-to-its-dependency-channel` at `915bd5f`,
22 commits on `bolt/headwater-holds-each-pin-to-its-channel`.

**Verdict: the whole checks pass and the work holds, so the change is
archived.**

## The whole checks

Both layers ran once, as CLAUDE.md names them, on the branch as it
stands.

| run | outcome |
|---|---|
| `devenv shell -- moon run ':#check-static' ':#check-fast'` | exit 0; 32 tasks completed (2 cached), each `check-static` task among them; 371 tests passed, 0 failed, 0 ignored (core 212, lookups 56, cli 57, plugin-boomdrive 34, store 12) |

Each of the 42 tests the tasks name (the 41 `dependency_channel_` and
`check_binary_` tests, and `c7_each_refusal_of_the_tiers_declaration`)
ran in `check-fast` and passed, among them task 5.4's
`dependency_channel_a_calendar_release_spelled_otherwise_than_its_head_stands`.

## OpenSpec

| run | outcome |
|---|---|
| `openspec instructions apply --change each-pin-is-held-to-its-dependency-channel --json` | `state: all_done`; 19 of 19 tasks done |
| `openspec validate each-pin-is-held-to-its-dependency-channel --strict` | `Change 'each-pin-is-held-to-its-dependency-channel' is valid` |

The five records the tasks name, `docs/adr/0009` to `0013`, are written,
and each of their decisions is proposed in Boom.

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
| pin-check | each of its ten requirements | `headwater_core::check` (a timber pin held by the dependency's rules, refused naming the head, a pin unknown or a commit not recorded refused, an unreached channel failing the pin), `headwater::check`, `Command::Check`; the nine core and six cli check tests |
| release-bumps | The command reads a parameters file and a checkout | `bump::asks` asks only the channel of a planned move; `held_to_heads` in `main.rs` asks nothing where no planned move has a channel; `dependency_channel_a_move_to_the_head_stands`, `dependency_channel_bump_binary_names_a_move_off_its_channels_head` |
| release-bumps | A dependency moves only to its dependency channel's head | `bump::hold_to_heads`, whose `off_head` reads a timber head by `Planned::rules`, the dependency's own version rules that `bump::plan` orders it by, and a branch's head by its commit; the five `dependency_channel_` bump tests |

## Findings

None. The bump and the check now read a timber head by one set of
version rules, the dependency's own: a dependency whose declaration
states a calendar version moves to `2026.12.5` where its channel's head
is `2026.12.05` or `2026.12.5.0`, as the check holds such a pin.
