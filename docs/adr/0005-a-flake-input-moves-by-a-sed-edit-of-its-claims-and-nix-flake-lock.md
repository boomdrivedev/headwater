---
number: 5
title: A flake input pinned at a tag moves by a sed edit of its claims and nix flake lock
status: proposed
date: 2026-12-08
decision-makers:
- the design of the change headwater-spells-the-move-for-a-flake-input-pinned-at-a-tag, its decisions D1 to D3
- that change's code stage
---

# A flake input pinned at a tag moves by a sed edit of its claims and nix flake lock

Status: proposed, until the user has seen it as a record. The choice is
the design's (D1 to D3); its words here are the code stage's.

Deciders: the design of the OpenSpec change
`headwater-spells-the-move-for-a-flake-input-pinned-at-a-tag`, decisions
D1, D2 and D3. The change's code stage, which writes it as a record.

Sources: boomdrivedev/blueprints `design/headwater/requirements.md`, its
clauses 3 and 66, its section 9 and its profiles C.2 and C.3; the
decision `headwaters-plugin-carries-the-whole-update-path-as-one-package`
in Boom, whose kind `headwater/bump` runs the move each capture names,
and an edit of the declaration where the ecosystem has no command of its
own, as for a flake input pinned at a tag.

## Context and problem statement

describe-move (66) spells the move of a declaration to a release as one
shell command, which the bump's one script runs as given: `npm install
react@19.0.0`, `cargo update -p serde`, `go get …@v1.9.0`. The Nix flake
description (C.2) reads each root input of `flake.lock` on GitHub: its
pin is the version its ref spells as a tag, and its claims are the lines
of `flake.nix` that name `github:<owner>/<repo>`. Nix has no command
that points an input at another ref in `flake.nix`. The move must edit
the input's ref there and leave the lock to follow, name a tag that
upstream published, and change no other input.

## Considered options

1. A `sed` edit of each claim's line, from the ref the lock records to
   the release's tag, then `nix flake lock`.
2. `nix flake lock --override-input <input> github:<owner>/<repo>/<tag>`.
3. `nix flake update <input>` after the edit, in place of `nix flake
   lock`.
4. The edit as structured facts, a file, its lines and the old and new
   text, that the bump's script interprets.
5. A command of headwater's own that edits `flake.nix`.

For the tag:

- A. The scheme's tag where a lookup attests it, and otherwise the first
  attested tag that `TagScheme::of_ref` reads.
- B. The scheme's tag alone, `tag_scheme.tag_of(version)`, as npm's move
  for a dependency on GitHub spells it.

## Decision outcome

Option 1, with the tag chosen by A:

```sh
sed -i.orig -E -e '42s#([/=])v0\.97\.2([^A-Za-z0-9._@+-]|$)#\1v0.97.5\2#' flake.nix && rm flake.nix.orig && nix flake lock
```

- **The edit and the lock (D1).** One `-e '<line>s#…#…#'` for each
  claim, in the claims' order, so no other line of `flake.nix` changes.
  `nix flake lock` then locks each input whose reference in `flake.nix`
  no longer matches the lock's, which is this input alone, and leaves
  every other input as it is locked. `-i.orig` followed by `rm` is the
  one in-place spelling that GNU sed and BSD sed both accept, and both
  accept `-E`, so the move runs on Linux and on macOS.
- **The pattern (D2).** `([/=])<ref>([^A-Za-z0-9._@+-]|$)`, replaced by
  `\1<tag>\2`. `[/=]` before the ref covers the path form
  `github:o/r/v1.2.3` and the query form `github:o/r?ref=v1.2.3`. The
  class after it is any character a ref cannot hold, or the line's end,
  so `v0.97.2` never matches inside `v0.97.20`, and a repository named
  `o/v1-tools` is left alone by a move from `v1`. The ref is the text of
  the declaration's `says` after its last `/`; its `.` and `+` are
  escaped. A known pin's ref holds only letters, digits and `-`, `_`,
  `.`, `@` and `+`, so the delimiter `#`, the replacement and the
  shell's single quotes need nothing more.
- **The tag (D3).** The GitHub releases lookup reads a tag with or
  without the `v` under the scheme `v`, so a release tagged `0.98.0`
  stands under an input pinned at `v0.97.2`. The tag is the scheme's
  where a lookup attests it, and otherwise the first attested tag that
  `of_ref` reads, which keeps out a tag a flake's URL cannot hold as a
  ref, as `cli/v1.3.0`. The move is none where the pin is unknown, where
  the input has no claim, or where no attested tag is read.

Option 2 is not taken: the lock moves, but `flake.nix` still names the
old tag, so the next `nix flake lock` moves the input back. Option 3 is
not taken: after the edit it does what `nix flake lock` does, and before
Nix 2.19 it is spelled `nix flake lock --update-input <input>`, where
`nix flake lock` is spelled the same by every Nix that has flakes.
Option 4 is not taken: the bump's script would carry one ecosystem's
case of its own, where it runs every other move as given. Option 5 is
not taken: headwater's core changes no repository, and the bump runs a
move as text, so the edit is spelled in the text.

B is not taken: under an input pinned at `v0.97.2`, a release tagged
`0.98.0` would be moved to `v0.98.0`, a tag that does not exist.

### Consequences

- A host that runs a flake input's move needs `sed` and `nix` with
  flakes enabled; where flakes are off, `nix flake lock` fails and the
  bump fails with it, never silently. headwater itself runs neither.
- A claim's line that spells the ref in a form the pattern does not
  cover is left as it is: sed succeeds, the lock does not move, and the
  bump finds no change to land.
- A comment line that names the input's URL is a claim, and moves with
  the input, which changes no build.
- An input whose URL `flake.nix` writes as an attribute set, with
  `owner`, `repo` and `ref` on lines of their own, has no claim and no
  move.
- headwater's rules are not written yet. When plan step H2 writes
  `docs/architecture/core.md`, its rule for describe-move cites this
  record.
