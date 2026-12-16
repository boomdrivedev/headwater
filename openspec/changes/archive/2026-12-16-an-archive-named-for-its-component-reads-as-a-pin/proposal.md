## Why

Boomdrive's flake takes Boomdrive's closed `boomdrive` binary as an
archive that boomdrive-cloud's release builds for each system
(`the-flakes-set-is-each-tool-at-a-release-tag@a631c6c0bcf3`). The
archive is a file of boomdrive-cloud's component `boomdrive`, so its
file is named for the component, not for the repository:

```nix
inputs.boomdrive-aarch64-darwin = {
  url = "https://registry.timber.dev/boomdrive/boomdrive/boomdrivedev/boomdrive-cloud/boomdrive-v1.4.0/boomdrive-aarch64-darwin.tar.gz";
  flake = false;
};
```

The flake description reads an archive input only where its file is
named `<repo>-…`, so it reports this input unread: no scan offers its
next version, `headwater check` holds no pin of it, and `headwater bump`
does not move it. boomdrive-design ruled, on Boom's batch 266, that the
reading also takes a file named for its component, so that the closed
binary reads as boomdrive-cloud's pin at the tag that its address names,
where the binding names that repository. A GitHub release's file, which
names no repository or component, stays unread.

## What Changes

- **A file named for its component.** An archive input's file begins
  with `<repo>-`, or with `<component>-` where the entry of the binding
  that names `pkg:github/<owner>/<repo>` closest is a `[[timber]]` entry
  whose `component` is `<component>`. The timber lookup reads that
  same `component` to find the channel of the repository's component.
- **The flake description reads under the binding.** A dependency
  description reads the files that the checkout tracks and the
  repository's binding, so the flake description knows the component
  that the binding names for each repository.
- **A GitHub release's file stays unread.** Its address's last four
  parts name the repository `download` of the owner `releases`, which
  no entry names, so its file is named for no repository and no
  component.
- **The bump moves no third party's input.** The bump attests a tag
  only for a dependency on a `[[timber]]` entry's channel, as built. A
  third party's input at a tag, beside a tool that the bump moves,
  spells no move, and its lines stay as they are.

Out of scope, each waiting on a later change:

- An input of `devenv.lock` of the archive's form stays unread, as now.
- The reading of the registry's address stays headwater's own until
  timber's code serves the address
  (`a-rule-two-tools-apply-has-one-owner@9141538ac2c2`).
- boomdrive's flake takes the closed binary, and its binding names
  boomdrive-cloud's component, in boomdrive's own change.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `nix-flake-description`: an archive input's file is named for its
  repository, or for the component that the binding's `[[timber]]`
  entry names for the repository.
- `release-bumps`: the bump moves a tool's archive named for its
  component to its channel's head, and moves no third party's input at
  a tag.

## Impact

- `crates/headwater-core`: `reading::Description` takes the binding;
  `flake.rs` reads a file named for the component that the binding
  names.
- Tests: `flake.rs` for the reading, `plugins/boomdrive/tests/bump.rs`
  for the bump of the closed binary and of a third party beside a tool.
- Docs: record 0022 and its Boom claim
  `a-tools-archive-input-is-a-pin-of-the-tool-at-the-tag-its-address-names`,
  a new version through `boom propose`; the site's how-it-works page;
  the README and CLAUDE.md where they say what the flake description
  reads.
