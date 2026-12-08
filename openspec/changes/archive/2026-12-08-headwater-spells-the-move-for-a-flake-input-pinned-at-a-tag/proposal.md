## Why

A capture of a new release of a flake input carries no move, so the kind
`headwater/bump` has nothing to run for the pins that carry a release
from one repository to the next: the set pins each tool at a release
tag, crew's flake pins the set, and a fleet pins crew's flake
(`a-host-takes-a-release-only-through-each-pin-that-gated-it`). The
decision `headwaters-plugin-carries-the-whole-update-path-as-one-package`
has the bump run the move each capture names, and an edit of the
declaration where the ecosystem has no command of its own, as for a
flake input pinned at a tag. This change makes the capture of such a
release carry that move, as an npm capture carries `npm install`: the
input points at the new tag and the lock follows (66, section 9).

## What Changes

- **The flake's move (66).** The Nix flake description spells the move
  of an input pinned at a tag to a release: a `sed` edit of each line of
  `flake.nix` that names the input's URL (its claims), from the ref the
  lock records to the release's tag, then `nix flake lock`, which locks
  the changed input alone. It is one shell command, as every other
  ecosystem's move is, so one script runs any capture's move.
- **The release's tag.** The tag is one that the release's lookups
  attest, the one the input's tag scheme spells where a lookup attests
  it. describe-move takes the release's attested tags beside its
  version; every other ecosystem's move ignores them.
- **No move where none can be spelled.** An input whose pin is not a
  tag, an input that `flake.nix` names on no line, and a release that no
  lookup attests a tag for carry no move.
- **The capture carries it.** The capture of a newer release of a flake
  input carries the move among its facts as `move`, as every other
  ecosystem's capture does. The "A flake input" scenario of
  `release-captures` changes from no move to that move.
- **The record and the pages.** A record in `docs/adr/` says why the
  move is spelled as a `sed` edit and `nix flake lock`. The site's
  how-it-works page and the README name the flake's move beside the
  other ecosystems' commands.

Out of scope, each waiting on another change:

- The kind `headwater/bump` and its one script, which runs the move a
  capture names in a place of its own, come with the change
  `headwaters-plugin-carries-the-bump-kind`. headwater's core and its
  adapter still run no move and change no repository.
- Naming each step that a host takes by hand between the pin and the
  release (`an-update-lands-with-no-agent-only-where-no-release-asks-a-step-by-hand`)
  comes with the change `headwater-names-each-step-by-hand-since-the-pin`.
- A brief that names the move (26, 27) waits on briefs, plan step H4.
- An input pinned at a branch or a revision has an unknown pin and no
  newer release (3), and an input of another type than `github` is
  unread (C.2). Neither has a move, and no change is planned for them.
- An input whose URL `flake.nix` writes as an attribute set, with
  `owner`, `repo` and `ref` on lines of their own, has no claim and so
  no move. Reading those lines as claims waits on a later change to the
  Nix flake description, none planned yet.
- The statement's table of moves still says the Nix flake spells none.
  It is not amended, since new design lands in Boom
  (`new-design-goes-into-boom-not-blueprints`), and the accepted
  decision `headwaters-plugin-carries-the-whole-update-path-as-one-package`
  holds this move.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `nix-flake-description`: gains the move of an input pinned at a tag to
  a release's tag, and when there is none.
- `release-captures`: the capture of a flake input's newer release
  carries its move, where it carried none.

## Impact

- `crates/headwater-core`: `flake.rs` spells the move; `moves.rs` routes
  the Nix flake profile to it, and `describe_move` takes the release's
  attested tags, so each caller passes them (`npm.rs`, `cargo.rs` and
  `actions.rs` tests among them).
- `plugins/boomdrive`: `moves` passes each release's attested tags, and
  its test of a flake input's capture expects the move.
- `docs/adr/`: a record of the move's spelling, the next number after
  0004.
- `site/src/content/docs/how-it-works.mdx` and `README.md`: the flake's
  move named beside the other ecosystems'.
- A host that runs a flake input's move needs `sed` and `nix` with
  flakes enabled. headwater itself runs neither, reaches no new network
  and takes no new dependency.
