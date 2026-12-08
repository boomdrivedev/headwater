## Context

`headwater_core::moves::describe_move(identity, declaration, version,
inside)` is describe-move (66): it routes each declaration by the
description that read it, and answers none for the Nix flake, GitHub
Actions, container images and the watch list. The plugin's `moves`
(`plugins/boomdrive/src/lib.rs`) calls it for each declaration of a
release's dependency and puts the moves, joined by `; `, in the
capture's facts as `move`. Each move spelled today is one shell command
run from the checkout's root.

The Nix flake description (`crates/headwater-core/src/flake.rs`) reads
each root input of `flake.lock` on GitHub. Its declaration `says`
`github:<owner>/<repo>/<ref>` as the lock's original reference records
it, its pin is the version the ref spells as a tag, with the tag scheme
the text before the ref's first digit (`TagScheme::of_ref`), and its
claims are the lines of `flake.nix` that name `github:<owner>/<repo>`.
A pin is known only where `of_ref` reads the ref, so a known pin's ref
holds only letters, digits and `-`, `_`, `.`, `@` and `+`.

Each release in a report carries `attested`, the tag each lookup
attests it at (`report::Attested`), in the report's order.

See proposal.md for why; the requirements are this change's specs.

## Goals / Non-Goals

**Goals:**

- A flake input pinned at a tag gets one shell command as its move, so
  the bump's one script runs a flake's move as it runs npm's.
- The move names a tag that upstream published, and changes only the
  input's own lines of `flake.nix` and its node of `flake.lock`.

**Non-Goals:**

- Running the move, or checking that it ran: headwater changes no
  repository, and the bump that runs the move is another change's.
- Changing how any other ecosystem spells its move. npm's move for a
  dependency on GitHub keeps spelling its tag from the tag scheme.

## Decisions

### D1. The move is a sed edit of the claims, then `nix flake lock`

```sh
sed -i.orig -E -e '42s#([/=])v0\.97\.2([^A-Za-z0-9._@+-]|$)#\1v0.97.5\2#' flake.nix && rm flake.nix.orig && nix flake lock
```

Nix has no command that points an input at another ref in `flake.nix`.
The edit does that, on the claims' lines alone, and `nix flake lock`
then locks each input whose reference in `flake.nix` no longer matches
the lock's, which is this input alone, and leaves every other input as
it is locked. That is "the input points at the new tag and the lock
follows" of the brief.

`-i.orig` followed by `rm` is the one in-place spelling that GNU sed and
BSD sed both accept, so the move runs on a Linux host and on macOS. `-E`
is accepted by both.

Other options:

- `nix flake lock --override-input <input> github:<owner>/<repo>/<tag>`:
  the lock moves, but `flake.nix` still names the old tag, so the next
  `nix flake lock` moves the input back.
- `nix flake update <input>`: it locks the input again at the ref
  `flake.nix` names, which the edit already changed, so after the edit
  it does what `nix flake lock` does; and before Nix 2.19 it is spelled
  `nix flake lock --update-input <input>`. `nix flake lock` is spelled
  the same by every Nix that has flakes.
- The edit as structured facts (a file, lines, the old and new text)
  that the bump's script interprets: the script would then carry one
  ecosystem's case of its own, where every other move is a command it
  runs as given.
- A command of headwater's own that edits `flake.nix`: headwater's core
  changes no repository, and the bump runs a move as text, so the edit
  is spelled in the text.

### D2. The pattern matches the ref by its own boundaries

The pattern is `([/=])<ref>([^A-Za-z0-9._@+-]|$)` on each claim's line,
and the replacement `\1<tag>\2`:

- `[/=]` before the ref covers the path form `github:o/r/v1.2.3` and
  the query form `github:o/r?ref=v1.2.3&dir=nix`.
- The class after it is any character that cannot be in a ref, or the
  line's end, so a quoted URL (`"`), a query (`?`, `&`) and a bare URL
  literal (`;`) all end it, and `v0.97.2` never matches inside
  `v0.97.20`.
- A repository whose name holds the ref's text, as `o/v1-tools` pinned
  at `v1`, is left alone: `/v1-` is followed by `-`, a ref's character.
- The ref's `.` and `+` are escaped with `\`. Its other characters are
  no ERE metacharacter, and neither the ref nor the tag (D3) holds `#`,
  `\`, `&` or `'`, so the delimiter, the replacement and the shell's
  single quotes need nothing more.
- One `-e '<line>s#…#…#'` for each claim, in the claims' order, so no
  other line of `flake.nix` changes.

The ref is read from the declaration's `says`, the text after its last
`/`: a known pin's ref holds no `/`. Spelling the ref again from the pin
and the scheme was the other way, and it fails where the ref is not in
the pin's normal spelling.

### D3. The tag is one that a lookup attests

The tag is `tag_scheme.tag_of(version)` where a lookup attests that
tag for the release, and otherwise the first attested tag that
`TagScheme::of_ref` reads; none where no attested tag is read. Taking
`tag_of(version)` alone, as npm's move for a dependency on GitHub does,
was the other way: the GitHub releases lookup reads a tag with or
without the `v` under the scheme `v`, so a release tagged `0.98.0`
stands under an input pinned at `v0.97.2`, and `v0.98.0` would name a
tag that does not exist. Requiring `of_ref` keeps out a tag a flake's
URL cannot hold as a ref, as `cli/v1.3.0`, and keeps the replacement
free of the characters D2 rules out.

### D4. describe-move takes the release's attested tags

`describe_move(identity, declaration, version, tags, inside)`, where
`tags: &[String]` are the tags the release's lookups attest, in the
report's order. The Nix flake arm passes them to a new
`flake::describe_move(declaration, version, tags)`; every other arm
ignores them, and each test that asks another ecosystem's move passes
`&[]`. The plugin's `moves` passes `release.attested`'s tags.

Other options:

- Passing the whole `ReleaseReport`: describe-move would depend on the
  report's shape, and each description's tests would build one.
- The plugin choosing the flake's tag and passing it as the version:
  the flake's move would then be spelled in two crates.

### D5. The record and the pages

`docs/adr/0005-a-flake-input-moves-by-a-sed-edit-of-its-claims-and-nix-flake-lock.md`
records D1 to D3 as proposed, in the form of 0003, and cites the
decision `headwaters-plugin-carries-the-whole-update-path-as-one-package`
by name. The site's how-it-works page and the README name the flake's
move beside `npm update` and the others: an edit of the input's ref in
`flake.nix` and `nix flake lock`.

### D6. The tests

Each scenario of `nix-flake-description` is a unit test in `flake.rs`'s
tests, named for the clause as the crate's tests are
(`sixty_six_…`), spelling the move from a declaration and tags and
running no process. `moves.rs`'s `sixty_six_a_flake_input_has_no_move`
becomes `sixty_six_a_flake_input_moves_by_its_claims_and_its_lock`, and
the plugin's `sixty_six_a_flake_input_carries_no_move` becomes
`sixty_six_a_flake_input_carries_its_move`, on the capture test's own
fixture (`flake.nix:42`, attested at `v0.97.5`). No test runs `sed` or
`nix`: a unit test starts no process.

## Risks / Trade-offs

- [The edit matches nothing on a claim's line, as where the line spells
  the ref in a form D2 does not cover] → sed succeeds, the lock does
  not move, and the bump finds no change to land. The claims are the
  lines that name the URL, and D2 covers every form Nix accepts for a
  `github` URL's ref.
- [A claim's line that is a comment naming the old ref] → it moves to
  the new tag with the input's own line, which changes no build.
- [A host whose Nix has flakes turned off] → `nix flake lock` fails and
  the bump's first stage fails with it, never silently. Every host and
  CI runner of the drive runs flakes, and adding
  `--extra-experimental-features` to every move was not taken, to keep
  the move short.
- [Two inputs of one identity at different refs] → each gives its own
  move, joined by `; ` in the capture; the second's `nix flake lock`
  changes nothing more.
- [An input that other inputs follow] → `nix flake lock` locks them
  again with it, which is the lock following the input.
- [A capture's facts gain `move` for a flake input] → a millpond rule
  that matched a flake's capture by the absence of `move` would stop
  matching. No rule of the drive does: the default rules match the
  level and the advisories.

## Migration Plan

None. The next run of the adapter prints the move in each flake
input's capture; millpond lands a capture once by its key, so a capture
landed before this change keeps no move. Rolling back is reverting the
change.
