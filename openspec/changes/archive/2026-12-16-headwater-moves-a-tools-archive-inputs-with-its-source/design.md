## Context

See proposal.md for why. What the design rests on:

- **The Nix lock's reading.** `crates/headwater-core/src/flake.rs`
  reads each root input of a lock of `flake.lock`'s form through
  `NixLock`, which both `nix-flake` (`FLAKE`) and `devenv` (`DEVENV`)
  are. `NixLock::declaration` gives an identity only to an input whose
  original is of type `github`, and reports every other input unread,
  naming its type. A declaration's `says` is `github:<owner>/<repo>`
  with `/<ref>` or `/<rev>`; its claims are the lines of the claims file
  that name `github:<owner>/<repo>`.
- **The lock's form of an archive input.** Nix records a `flake = false`
  input at an archive's address as
  `{"flake": false, "locked": {"narHash": "…", "type": "tarball", "url": "…"}, "original": {"type": "tarball", "url": "…"}}`,
  as crew's lock records its `pendingyou` input. A URL that is no
  archive's, or one written `file+https://`, is of type `file`.
- **The move of an input at a tag.** `NixLock::describe_move` takes the
  ref to replace as the text of `says` after its last `/`, chooses the
  tag from the attested ones by `tag` (record 0005, D3), and spells
  `sed … && rm … && nix flake lock` through `edit_and_relock`.
- **The bump.** `bump::plan` spells each dependency's moves from the
  checkout through `describe_move`, passing no tag: its parameters
  carry none and it asks no release lookup. So a flake input at a tag
  spells no move there, and the bump names its dependency not moved.
  `bump::asks` and `bump::hold_to_heads` then hold each move of a
  dependency on a channel to the channel's head, and `bump::run`
  commits a dependency once its pin, the oldest of its declarations',
  is the release.
- **The timber lookup.** For its channel's head, it lists one release
  whose tag is `query.tag_scheme.tag_of(version)`, the dependency's tag
  scheme's spelling of the version (`timber.rs`, `read_head`).
- **The check.** `check::asks` and `check::judge` hold each declaration
  with a known pin of a dependency on a timber channel by its version.

## Goals / Non-Goals

**Goals:**

- One reading gives a tool's archive inputs and its source input the
  tool's identity, so the binding, the check and the bump treat them as
  the tool's, with no rule of their own for an archive.
- The archive input's move is the move of an input at a tag, from
  another place in the declaration, so the two never spell an edit two
  ways.
- The reading and the move are tested as units against lock and
  `flake.nix` texts written in the tests. The bump's plan is tested
  with no process, and its run in a scratch checkout whose moves copy
  in prepared files, so no test runs Nix or reaches the network
  (`logic-is-tested-as-units-and-few-tests-run-the-binary`).

**Non-Goals:**

- No new dependency description, seam or lookup.
- No change to the check's code: an archive input is a declaration
  with a known pin, which it holds already.
- No reading of `devenv.lock`'s archive inputs.

## Decisions

### D1. An archive input is known by its address's form and its node

`NixLock::declaration` reads as an archive input each input whose node
records `"flake": false`, whose original is of type `tarball` or
`file`, and whose `url` is `https://<host>/<root…>/<owner>/<repo>/<tag>/<file>`
with no query or fragment: `<tag>` is read by `TagScheme::of_ref`, and
`<file>` begins with `<repo>-`. The last four parts of the path are
read; the parts before them are the registry's host and root, which
timber names `<host>/<root>`. Every other input not on GitHub is
unread as now, its reason naming its type. `NixLock` gains a field that
says whether it reads archive inputs: `FLAKE` does, `DEVENV` does not.

The form is the one the accepted claim
`the-flakes-set-is-each-tool-at-a-release-tag@a631c6c0bcf3` shows, and
each family tool's policy names its archives `<tool>-<system>.tar.gz`
(sluice's `.config/timber.toml`), so the file named for the repository
holds for each.

Alternatives:

- A `[[timber]]` entry names the registry's host and root. Not taken:
  a dependency description reads the files alone
  (`reading::Description` is `fn(&Files)`), so the binding would reach
  every description's signature, and a registry that moves would need
  every consumer's binding changed.
- The host `registry.timber.dev` alone. Not taken: a timber registry is
  any `<host>/<root>` (timber's `[store] registry`), so another drive's
  registry would go unread.
- Any `tarball` or `file` input whose address holds a version. Not
  taken: a GitHub release's file,
  `https://github.com/acme/cli/releases/download/v1.2.3/cli-x86_64-linux.tar.gz`,
  would be read as `pkg:github/releases/download`. The file named for
  the repository keeps it out.
- An archive input only where the lock also holds the tool's source on
  GitHub. Not taken: a tool with no modules or plugins in the flake
  would have no source input, and its archives would go unread.

### D2. An archive input is a declaration of its tool, pinned at its tag

Its identity is `Identity::github(owner, repo)`, its `upstream` the
same, its pin the version `<tag>` spells and its tag scheme the tag's
prefix, as an input on GitHub has. Its `says` is the address, its
label the input's name, its location `flake.lock#/nodes/<node>`, and
its `revision` none, since an archive is no commit. So the binding's
`[[timber]]` prefix `pkg:github/boomdrivedev/` names its channel,
`Deps::merge` makes it one dependency with the tool's source input,
and the dependency's pin is the oldest of theirs.

Alternative: an identity of the archive's own, as
`pkg:generic/flume-aarch64-darwin`. Not taken: it would take no channel
from the binding, and the bump would move it apart from the source.

### D3. Its claims are the lines that hold its address's last four parts

`NixLock::claims` for an archive input gives each line of `flake.nix`
that holds `/<owner>/<repo>/<tag>/<file>` as the lock records it, read
with regard to case.

Alternatives: the whole address. Not taken: `flake.nix` may write
`tarball+https://…` where the lock records `https://…`, and the last
four parts are the same in both. Read without regard to case, as a
GitHub URL is. Not taken: a registry's path may tell case apart, and
the lock records the path as `flake.nix` gives it.

### D4. The move of an archive input is the move of an input at a tag

`describe_move` takes the ref to replace from the declaration's kind:
for an input on GitHub, the text of `says` after its last `/`, as now;
for an archive input, its address's `<tag>`. The tag it moves to, the
edit and the lock are the existing `tag` and `edit_and_relock`. The
pattern `([/=])<tag>([^A-Za-z0-9._@+-]|$)` meets the address's tag
first, as `/v0.56.0/`, before any later part of the line.

Each archive input spells its own move, and the bump runs each, so
`nix flake lock` runs once for each input, locking the one input it
changed.

Alternative: one move for each dependency, joining the edits of all of
its inputs before one `nix flake lock`. Not taken: describe-move spells
one declaration's move (66), the capture and the bump list a
dependency's moves as its declarations spell them, and each lock
fetches only the one input its edit changed.

### D5. The bump attests the tag a timber channel's head spells

`bump::plan` reads the dependency's channel from
`reading.config.dependency_channel`. Where it is a timber channel, the
tags it passes to `describe_move` are
`[dependency.tag_scheme().tag_of(version)]`; otherwise none, as now.
The timber lookup attests that same tag for the channel's head, and
`hold_to_heads` stands a move only once the head is the release, so
the bump runs only a tag that the release's lookup would attest. A
devenv input at a tag on a timber channel moves too, by the same rule.

Alternatives:

- A tag fact in the parameters, from the capture. Not taken: the bump
  reads `identity`, `version` and `host-steps` alone and runs no text
  the parameters carry
  (`headwaters-plugin-carries-the-whole-update-path-as-one-package`).
- The scheme's tag for every dependency. Not taken: record 0005's B. On
  GitHub, a release tagged `0.98.0` under an input pinned at `v0.97.2`
  would move to `v0.98.0`, a tag that does not exist.
- Ask the GitHub releases lookup in the bump. Not taken: the bump
  reaches no lookup but the channel of a dependency it is about to move
  (release-bumps: the command reads a parameters file and a checkout).

### D6. The records

D1 to D4 are record 0022,
`docs/adr/0022-a-tools-archive-input-is-a-pin-of-the-tool-at-the-tag-its-address-names.md`.
D5 is record 0023,
`docs/adr/0023-the-bump-attests-the-tag-a-timber-channels-head-spells.md`.
Each is proposed until the user has seen it, and proposed to Boom as a
decision binding headwater, resting on
`dependency-channels-are-named-in-headwater-and-checked-in-the-merge-gate@2d744bb7200c`
and `the-flakes-set-is-each-tool-at-a-release-tag@a631c6c0bcf3`. The
statement's C.2 row, which gives an identity to an input on GitHub
alone, is not amended: new design goes into Boom
(`new-design-goes-into-boom-not-blueprints`).

## Risks / Trade-offs

- [The registry's address is not built in timber yet, and timber may
  serve a version's file at another form] → headwater reads one form,
  in one function of `flake.rs`. Once timber's code serves the address,
  a later change takes its reading from timber's code
  (`a-rule-two-tools-apply-has-one-owner@9141538ac2c2`).
- [A tool's archive named otherwise than `<repo>-…`, as Boomdrive's
  closed `boomdrive` binary from boomdrive-cloud's release] → it stays
  unread, naming its type, and no pin of it is checked or moved.
- [An archive input of a dependency on a `[[git]]` branch] → it
  carries no revision, so the dependency's commit is unknown: the
  check refuses it and the bump names it not moved, each saying it
  records no commit. An archive is a version's file, never a branch's.
- [Four `nix flake lock` runs for one tool] → each is short and fetches
  one input; a failed one stops the tool's moves, and the bump restores
  its files.
- [A tool's archives at another version than its source after a hand
  edit] → the dependency's pin is the oldest, the check holds each to
  the channel, and the next bump moves every one to one version.
