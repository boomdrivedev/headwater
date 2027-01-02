# Proposal

## Why

A repository can hold several folders that each pin a tool for themselves,
such as `playgrounds/next` and `playgrounds/beta` of boomdrive-examples, each
with its own `flake.nix`, `flake.lock` and `.config/headwater.toml`.
`headwater bump --repo <folder>` moves one of them alone, but a launch of the
kind `headwater/bump` can name no folder, so no update place can do it.

## What Changes

- **A launch can name a folder.** Each release in the parameters of a launch
  may hold the fact `folder`, a path inside the repository such as
  `playgrounds/next`. The bump then reads the pins and the settings of that
  folder alone, and runs each move there. A launch with no `folder` works as
  it does today.
- **One bump, one folder.** Parameters whose releases do not all name the same
  folder are refused, and so is a path that leaves the checkout or names no
  folder that git tracks a file in.
- **A bump in a folder changes that folder alone.** A move that changes a
  tracked file outside the folder is undone and named not moved.
- **A failed move in a folder is undone everywhere.** Today
  `headwater bump --repo <folder>` restores only the files under the folder.
- **The bump says its folder**, in a line of its output and in the body of each
  commit, and the prompts of `carry` and `fix` tell their agent to work there.

The kind's command stays `headwater bump {{params}}`, and its version stays 2.

Out of scope:

- **A capture that names a folder.** `headwater capture` names a checkout by
  its repository, fails a second checkout of one repository, and states one
  set of facts for every repository that takes a release. So no rule's launch
  carries `folder` yet: a launch gets it from whoever writes its parameters.
  The design asks headwater for the kind's parameter alone, and no accepted
  claim says how a capture offers a release to a folder. That needs a claim
  and a change of its own, in headwater and in the tool that launches.
- **The two trailers of a bump's commit**
  (`a-bumps-commit-names-each-version-it-took-and-the-tree-it-made@89cc8de5654f`).
  The bump writes none today, and this change neither adds nor hinders them.

## Rules this change keeps

- `headwaters-plugin-carries-the-whole-update-path-as-one-package@b9608965aa55`:
  one kind and one script; the folder is a fact that the script reads, and no
  text of the parameters is run.
- `a-bump-holds-one-version-and-its-script-makes-it-again-on-a-conflict@1318b128211e`:
  a bump made again takes the base in for the whole repository, and then moves
  the same folder to the same version.
- `an-update-lands-with-no-agent-only-where-no-release-asks-a-step-by-hand@8acdfc136259`:
  the exits and the steps by hand are those of any bump.
- `a-repository-says-which-packages-it-takes-and-the-drives-rules-say-when@29d2f928e465` and
  `dependency-channels-are-named-in-headwater-and-checked-in-the-merge-gate@7f8630acee01`:
  a folder's own `.config/headwater.toml` names its channels.
- `until-an-outside-account-holds-data-each-tool-reads-only-the-newest-format@bae00c4d4aa8`:
  the kind keeps one version.
- `wrong-input-is-one-table-of-cases-for-each-input@6bd7d05b989d`,
  `a-rule-over-every-input-is-one-property-test@e907c4f925b9`,
  `logic-is-tested-as-units-and-few-tests-run-the-binary@9ba7a748b86b`,
  `a-test-reads-no-file-of-its-hosts-home@ca9854ac7889` and
  `no-task-reads-markdown@a25dda6425d7`: the tests, as the tasks say.
- `names-use-the-domains-terms@16a574f08fa9`: the fact is `folder`, the word of
  the design and of headwater's own pages.
- `a-change-that-leaves-a-part-of-a-design-out-plans-that-part@202a00f68a45`:
  what stays out is named above; no accepted claim holds it.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `release-bumps`: the fact `folder`, its refusals, what a bump in a folder
  reads, changes and says.
- `bump-kind`: a launch for one folder, and what its agents are told of it.

## Impact

- `plugins/boomdrive`: `src/bump.rs`, `tests/bump.rs`, `tests/bump_run.rs`, the
  comment of `kinds/bump@2/kind.toml` and both prompts.
- `crates/headwater-command`: `src/command.rs` and `tests/bump.rs`.
- One record in `docs/adr/`, the site's how-it-works and how-it-fits pages,
  the README and CLAUDE.md.
- No new dependency, no event, no schema, no change of what a capture prints.
