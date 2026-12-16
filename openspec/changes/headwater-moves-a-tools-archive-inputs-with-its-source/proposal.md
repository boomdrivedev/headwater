## Why

Boomdrive's flake is to take each family tool's command line as the
archives that the tool's merge checks built, one for each system, from
timber's registry, and its modules and plugins from its source at the
same tag (`the-flakes-set-is-each-tool-at-a-release-tag@a631c6c0bcf3`,
`each-file-is-built-once-and-taken-everywhere-by-its-digest@fd268a23300f`).
Such an input is a `flake = false` input whose address names the
tool's version:

```nix
inputs.flume-aarch64-darwin = {
  url = "https://registry.timber.dev/boomdrive/boomdrive/boomdrivedev/flume/v0.56.0/flume-aarch64-darwin.tar.gz";
  flake = false;
};
```

headwater reads it today as an unread input of type `tarball`, so no
scan offers its next version, `headwater check` holds no pin of it, and
`headwater bump` cannot move it. And the bump moves no flake input
pinned at a tag at all: its parameters carry no tag, it asks no
release lookup, so the input spells no move (record 0005, its D3). The
accepted decision
`dependency-channels-are-named-in-headwater-and-checked-in-the-merge-gate@2d744bb7200c`
says the bump moves each pin to its channel's head, and the check
refuses a pin the channel never held. This change makes both hold for
a tool's archive inputs and its source input, which move together to
one version.

## What Changes

- **An archive input is a pin of its tool.** A flake input that the
  lock records as `flake: false`, of type `tarball` or `file`, at an
  `https` address whose path ends
  `/<owner>/<repo>/<tag>/<repo>-<rest>`, where the tag spells a
  version, is a declaration of `pkg:github/<owner>/<repo>`. Its pin is
  the version the tag spells, and its tag scheme is the tag's prefix,
  as for an input on GitHub. Its claims are the lines of `flake.nix`
  that give its address. Any other `tarball` or `file` input stays
  unread, naming its type.
- **A tool's archives and its source are one dependency.** They share
  the tool's identity, so a scan reports them as one dependency with
  one declaration each, and each takes the tool's dependency channel.
- **An archive input moves as an input at a tag moves.** Its move edits
  each claim's line from the address's tag to the release's tag, then
  runs `nix flake lock`, which locks the changed input alone.
- **The bump attests the tag of a timber channel's head.** For a
  dependency held to a timber channel, the bump takes as attested the
  tag that the dependency's tag scheme spells for the release, the tag
  the timber lookup attests for the channel's head. So the bump moves
  a tool's source input at its tag and each archive input together, in
  one commit, and only once the channel's head is the release.
- **The check holds each archive input to the tool's channel.** Each
  archive input is a pin of its own, held to the tool's timber channel
  by its version, as an input at a tag is.

Out of scope, each waiting on a later change:

- An input of `devenv.lock` of the same form stays unread. A later
  headwater change reads it, where a repository's `devenv.yaml` takes
  a tool's archive.
- The registry's address of a version's file is timber's to serve, and
  timber serves none yet. headwater reads the form that the accepted
  claim shows. Once timber's code serves it, a later headwater change
  takes the reading of the address from timber's code
  (`a-rule-two-tools-apply-has-one-owner@9141538ac2c2`).
- A flake input pinned at a tag on no timber channel still spells no
  move in the bump, since nothing attests its tag there.
- boomdrive's flake takes the archives in its own change, once this
  one lands. Holding a tool's archives at the tag of its modules and
  plugins is boomdrive's rule, for boomdrive's gate.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `nix-flake-description`: an archive input on timber's registry is a
  declaration of its tool, pinned at the version its address names,
  with its claims in `flake.nix`, and moves by them and
  `nix flake lock`. Any other input not on GitHub stays unread.
- `release-bumps`: the bump attests the tag a timber channel's head
  spells, so a tool's source input and its archive inputs move
  together to the head, in one commit.
- `pin-check`: each archive input is a pin held to its tool's
  dependency channel.

## Impact

- `crates/headwater-core`: `flake.rs` reads an archive input, gives its
  claims, and spells its move from the address's tag.
- `plugins/boomdrive`: `bump.rs` gives a dependency on a timber channel
  the tag its scheme spells for the release as attested, when it spells
  its moves.
- The report's JSON and a capture's facts: a tool's dependency holds a
  declaration for each archive input, and the capture's `move` the
  move of each.
- Docs: records 0022 and 0023 in `docs/adr/`, each proposed to Boom as
  a decision; the site's how-it-works page; the README and CLAUDE.md
  where they say what the flake description reads and what the bump
  moves.
