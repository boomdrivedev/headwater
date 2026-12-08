# Verify: headwater-spells-the-move-for-a-flake-input-pinned-at-a-tag

This report covers the change as
`change/headwater-spells-the-move-for-a-flake-input-pinned-at-a-tag` held
it at d97d861 on 2026-12-08. The branch was cut from
`bolt/headwater-moves-a-flake-input-to-a-new-tag`. The whole checks pass
and OpenSpec passes. The work meets every requirement and scenario of
the change's two delta specs. The change is archived.

## The whole checks

`devenv shell -- moon run ':#check-static' ':#check-fast'` ran once at
d97d861 and **passed**: 27 tasks, 2 of them cached, exit 0.

| project | format | lint | typecheck | test |
|---|---|---|---|---|
| `core` | passed | passed | passed | 164 passed (135 unit, 7 `tests/reading.rs`, 22 `tests/report.rs`) |
| `lookups` | passed | passed | passed | 44 passed (8 unit, 36 `tests/lookups.rs`) |
| `cli` | passed | passed | passed | 14 passed (`tests/scan.rs`) |
| `plugin-boomdrive` | passed | passed | passed | 8 passed (`tests/capture.rs`) |
| `nix` | | passed | passed | |
| `site` | passed | passed | passed | build passed |
| `root` | passed (treefmt) | | | toolchain, versions and release passed |

Each test that `tasks.md` names ran and passed in that run:
`flake::tests::sixty_six_a_flake_input_moves_a_tag_ref_on_one_line`,
`..._moves_a_prefixed_tag_on_two_lines`,
`..._moves_a_ref_with_build_metadata`,
`..._moves_to_a_tag_of_another_spelling`,
`..._moves_to_the_schemes_tag_among_others`,
`..._has_no_move_at_a_branch`, `..._has_no_move_named_on_no_line`,
`..._has_no_move_with_no_tag_attested`,
`..._has_no_move_to_a_tag_a_ref_cannot_spell`,
`moves::tests::sixty_six_a_flake_input_moves_by_its_claims_and_its_lock`
and, in `plugins/boomdrive/tests/capture.rs`,
`sixty_six_a_flake_input_carries_its_move`.

## OpenSpec

- `openspec instructions apply --change headwater-spells-the-move-for-a-flake-input-pinned-at-a-tag --json`:
  state `all_done`, with each of the 8 tasks of `tasks.md` done.
- `openspec validate headwater-spells-the-move-for-a-flake-input-pinned-at-a-tag --strict`:
  `Change 'headwater-spells-the-move-for-a-flake-input-pinned-at-a-tag' is valid`.
- `openspec archive headwater-spells-the-move-for-a-flake-input-pinned-at-a-tag --yes`
  ran first in a scratch copy of `openspec/`. It applied 3 added
  requirements to `nix-flake-description` and 1 modified requirement to
  `release-captures`. `openspec validate --specs --strict` then passed
  each of the 22 specs.

## The requirements and their scenarios

### nix-flake-description

- **An input pinned at a tag moves by its claims and its lock.**
  `flake::describe_move` answers `sed -i.orig -E` with one
  `-e '<line>s#([/=])<ref>([^A-Za-z0-9._@+-]|$)#\1<tag>\2#'` for each
  claim of `flake.nix` in its order, then `flake.nix && rm flake.nix.orig
  && nix flake lock`. It reads the ref from the declaration's `says` after
  its last `/`, and `escape` puts a `\` before each `.` and `+`.
  `moves::describe_move` routes `flake::PROFILE` to it. Scenario "A tag
  ref on one line" is `..._moves_a_tag_ref_on_one_line`, "A prefixed tag
  on two lines" is `..._moves_a_prefixed_tag_on_two_lines`, and "A ref
  with build metadata" is `..._moves_a_ref_with_build_metadata`. Each
  asserts the scenario's command exactly.
- **The tag is one that the release's lookups attest.** `flake::tag`
  takes the scheme's `tag_of(version)` where `tags` holds it, and
  otherwise the first of `tags` that `TagScheme::of_ref` reads.
  `plugins/boomdrive/src/lib.rs` `moves` passes each release's
  `attested` tags in the report's order. Scenario "A tag of another
  spelling" is `..._moves_to_a_tag_of_another_spelling`, which asserts
  `\10.98.0\2` exactly. Scenario "The scheme's tag among others" is
  `..._moves_to_the_schemes_tag_among_others`, which asserts the
  replacement `\1v0.97.5\2` with `0.97.5` attested first.
- **An input moves by no edit it cannot spell.** `describe_move`
  answers none for a pin other than `Pin::Known`, where the scheme is
  none, where `tag` finds no tag, and where no claim is on a line of
  `flake.nix`. Scenario "A branch" is `..._has_no_move_at_a_branch`
  (`nixos-unstable`). "An input named on no line" is
  `..._has_no_move_named_on_no_line`, which reads an attribute set of
  `owner`, `repo` and `ref`, and asserts that the claims are empty and
  the move is none. "No tag attested" is
  `..._has_no_move_with_no_tag_attested`. "A tag a ref cannot spell" is
  `..._has_no_move_to_a_tag_a_ref_cannot_spell`. In it `of_ref` refuses
  `cli/v1.3.0`, because its prefix holds a `/`.

### release-captures

- **The move travels in the offer.** The modified requirement keeps the
  scenario "An npm release outside its range" as the spec holds it. The
  scenario "A flake input" changes from no move to the move.
  `sixty_six_a_flake_input_carries_its_move` builds the report through
  the core from a declaration that claims `flake.nix:42` at the ref
  `v0.97.2`, and from a release that the lookup lists at the tag
  `v0.97.5`. It asserts that the capture
  `release/github/boomdrivedev/sluice/0.97.5` carries the scenario's
  `move` exactly. `sixty_six_the_move_travels_in_the_offer` still
  asserts the npm scenario.

## The record and the pages

- `docs/adr/0005-a-flake-input-moves-by-a-sed-edit-of-its-claims-and-nix-flake-lock.md`
  is in the form of record 0003, with status `proposed`. It holds
  design D1 to D3 under "Considered options" and "Decision outcome", and
  names the decision
  `headwaters-plugin-carries-the-whole-update-path-as-one-package`.
- `site/src/content/docs/how-it-works.mdx` and `README.md` name the
  move beside the other ecosystems' commands in the same words: "for a
  flake input pinned at a tag, an edit of the input's ref in
  `flake.nix`, then `nix flake lock`". The site builds.

## Findings

None. No check failed, and no requirement or scenario goes without a
test that asserts it.
