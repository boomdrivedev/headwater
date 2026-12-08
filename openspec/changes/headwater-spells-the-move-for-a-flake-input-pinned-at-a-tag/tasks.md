# Tasks

Every command runs inside `devenv shell`, as written. A check that names
tests runs them through the project's `test-files` task, which passes
the name to `cargo test` as its filter; a check passes only when each
test it names ran and passed, never when the filter matched none. Each
test cites the clause it exercises in its name, as the crates' tests do.

## 1. The flake's move in the core

- [x] 1.1 Give `headwater_core::moves::describe_move` the parameter `tags: &[String]` after `version`, the tags the release's lookups attest in the report's order, and say so in its doc comment (design D4). Pass `&[]` from each test in `crates/headwater-core/src/` that asks a move (`npm.rs`, `cargo.rs`, `actions.rs`, `watch.rs`, `mise.rs`, `golang.rs`, `container.rs`, `python.rs`, `moves.rs`), and pass each release's `attested` tags from `moves` in `plugins/boomdrive/src/lib.rs`. The Nix flake arm still answers none. Verify with `devenv shell -- moon run core:typecheck plugin-boomdrive:typecheck`.
- [x] 1.2 Add `flake::describe_move(declaration, version, tags)` to `crates/headwater-core/src/flake.rs` and route `flake::PROFILE` to it in `moves.rs`: for an input whose pin is known and that has claims, the `sed -i.orig -E` edit of each claim's line from the ref, read from the declaration's `says` after its last `/` with each `.` and `+` escaped, to the tag the scheme spells where `tags` holds it, then `&& rm flake.nix.orig && nix flake lock` (design D1, D2; nix-flake-description spec: an input pinned at a tag moves by its claims and its lock). Name the move in the module's doc comment. Add to `flake.rs`'s tests `sixty_six_a_flake_input_moves_a_tag_ref_on_one_line`, `sixty_six_a_flake_input_moves_a_prefixed_tag_on_two_lines` and `sixty_six_a_flake_input_moves_a_ref_with_build_metadata`, one for each of that requirement's scenarios, and replace `moves.rs`'s `sixty_six_a_flake_input_has_no_move` with `sixty_six_a_flake_input_moves_by_its_claims_and_its_lock`, which asks the move through `describe_move`. Verify with `devenv shell -- moon run core:test-files -- sixty_six_a_flake_input_moves_`.
- [x] 1.3 Choose the tag as design D3 gives it: the scheme's `tag_of(version)` where `tags` holds it, and otherwise the first of `tags` that `TagScheme::of_ref` reads (nix-flake-description spec: the tag is one that the release's lookups attest). Add to `flake.rs`'s tests `sixty_six_a_flake_input_moves_to_a_tag_of_another_spelling` and `sixty_six_a_flake_input_moves_to_the_schemes_tag_among_others`. Verify with `devenv shell -- moon run core:test-files -- sixty_six_a_flake_input_moves_to_`.
- [x] 1.4 Answer none where the pin is unknown, where the input has no claim, and where no tag of `tags` is read by `TagScheme::of_ref` (nix-flake-description spec: an input moves by no edit it cannot spell). Add to `flake.rs`'s tests `sixty_six_a_flake_input_has_no_move_at_a_branch`, `sixty_six_a_flake_input_has_no_move_named_on_no_line`, `sixty_six_a_flake_input_has_no_move_with_no_tag_attested` and `sixty_six_a_flake_input_has_no_move_to_a_tag_a_ref_cannot_spell`. Verify with `devenv shell -- moon run core:test-files -- sixty_six_a_flake_input_has_no_move_`.
- [x] 1.5 Write `docs/adr/0005-a-flake-input-moves-by-a-sed-edit-of-its-claims-and-nix-flake-lock.md` in the form of record 0003, status proposed, holding design D1 to D3 with the ways not taken, and citing the decision `headwaters-plugin-carries-the-whole-update-path-as-one-package` by name. Verify with `git status --short docs/adr/`, which lists the one new record, and read it by hand: no task reads a Markdown file (record 0001).
- [x] 1.6 Name the flake's move on the site's how-it-works page, beside `npm update` and the other ecosystems' commands where the page says what the brief names: an edit of the input's ref in `flake.nix`, then `nix flake lock`. Verify with `devenv shell -- moon run site:build`.
- [x] 1.7 Name the flake's move in `README.md` beside the other ecosystems' commands, in the same words as 1.6. Verify with `git diff --stat -- README.md`, which lists the README changed, and read it by hand: no task reads a Markdown file (record 0001).

## 2. The capture carries the flake's move

- [ ] 2.1 Replace `sixty_six_a_flake_input_carries_no_move` in `plugins/boomdrive/tests/capture.rs` with `sixty_six_a_flake_input_carries_its_move`: on the test's own report, the capture `release/github/boomdrivedev/sluice/0.97.5` carries the move `sed -i.orig -E -e '42s#([/=])v0\.97\.2([^A-Za-z0-9._@+-]|$)#\1v0.97.5\2#' flake.nix && rm flake.nix.orig && nix flake lock` (release-captures spec: the move travels in the offer, its scenario "A flake input"). Verify with `devenv shell -- moon run plugin-boomdrive:test-files -- sixty_six_a_flake_input_carries_its_move`.

## Workflow follow-up

- Archive the change with `openspec archive headwater-spells-the-move-for-a-flake-input-pinned-at-a-tag` once its work has landed on main through sluice.
