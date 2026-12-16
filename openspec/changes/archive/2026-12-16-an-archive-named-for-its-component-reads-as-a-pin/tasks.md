# Tasks

Every command runs inside `devenv shell`, as written. A check that names
a test runs it through the project's `test-files` task, which passes what
follows `--` to `cargo test -p <crate>` as its filter. A check passes
only when each test it names ran and passed, never when the filter
matched none. Each test this change adds begins its name with
`component_archive_`, then the part it tests, so each task's filter runs
that task's tests alone. No test runs Nix or reaches the network: each
lock, `flake.nix` and binding is text written in the test. No task reads
a Markdown file for its words (record 0001): a page, a README or a
record is read by hand.

## 1. The flake description reads a file named for its component

- [x] 1.1 Make `reading::Description` in `crates/headwater-core/src/reading.rs` `fn(&Files, &Config) -> Option<Deps>`, and pass `read_repository`'s configuration to each bound description; `DESCRIPTIONS` names the binding's reading of `FLAKE` and `DEVENV`, and each other description's reading ignores the binding. Give `NixLock::read` in `crates/headwater-core/src/flake.rs` the binding, and keep `flake::read` and `devenv::read` the readings under no binding (design D2). Make `Archive::of` read the address's last four parts and its tag alone, and make the flake description take an archive input whose file begins with `<repo>-`, or with `<component>-` where `Config::timber_for(pkg:github/<owner>/<repo>)` names `<component>` (design D1; nix-flake-description spec: an archive input is a declaration of its tool, an archive's file is named for its repository or its component). Add in `flake.rs` the unit tests `component_archive_the_closed_binary_is_a_pin_of_boomdrive_cloud`, `component_archive_a_component_the_binding_does_not_name_is_unread`, one table of the spec's four bindings, `component_archive_a_github_release_file_stays_unread`, the spec's two addresses under its binding, and `component_archive_moves_from_its_tag`, the closed binary claimed at `flake.nix:60` moved to `1.5.0` with `boomdrive-v1.5.0` attested. Update the module comment of `flake.rs` to say which file it reads. Verify with `devenv shell -- moon run core:test-files -- component_archive_`, and that the earlier tests still pass with `devenv shell -- moon run core:test`.
- [x] 1.2 Add to `crates/headwater-core/tests/reading.rs` `component_archive_a_checkouts_reading_takes_its_binding`, a checkout that holds `.config/headwater.toml` and tracks `flake.lock` and `flake.nix` as the spec's scenario, whose reading holds `pkg:github/boomdrivedev/boomdrive-cloud` pinned at `1.4.0` and no unread declaration (nix-flake-description spec: a checkout's reading under its binding). Verify with `devenv shell -- moon run core:test-files -- --test reading component_archive_`.

## 2. The bump moves the closed binary and no third party's input

- [x] 2.1 Make the helper `flake_reading` in `plugins/boomdrive/tests/bump.rs` read the lock under the binding it is given, and add `component_archive_plan_moves_the_closed_binary_on_stable`, whose verdict is the spec's one move and which `asks` asks `stable` of `boomdrive` about; and `component_archive_plan_a_third_partys_input_at_a_tag_is_not_moved`, flume's source and its archive for `aarch64-darwin` beside `pkg:github/acme/cli` at `v1.2.3`, under `pkg:github/boomdrivedev/` for `stable`, whose flume moves edit `flake.nix:40` and `flake.nix:44` alone, whose cli verdict names `flake.lock#/nodes/cli` spelling no move, and which asks `stable` about flume alone (release-bumps spec: the bump attests the tag of a timber channel's head). Verify with `devenv shell -- moon run plugin-boomdrive:test-files -- --test bump component_archive_`, and that the bump's earlier tests still pass with `devenv shell -- moon run plugin-boomdrive:test`.

## 3. The record, the claim and the pages

- [x] 3.1 Amend record 0022, `docs/adr/0022-a-tools-archive-input-is-a-pin-of-the-tool-at-the-tag-its-address-names.md`, by design D1 and D2: its D1 takes the file named for the component that the binding names, with the options not taken, and its consequence that the closed binary stays unread goes. Propose a new version of the decision `a-tools-archive-input-is-a-pin-of-the-tool-at-the-tag-its-address-names` that amends `@2d9158301610` with the same change, as the `boom:proposing-claims` skill says (design D3). Give the site's how-it-works page, beside flume's archive input, the closed binary named for its component and the binding that names it; and say in the README and in CLAUDE.md's account of what is built that the archive's file is named for its repository or for the component that the binding names. Verify with `boom show a-tools-archive-input-is-a-pin-of-the-tool-at-the-tag-its-address-names`, whose newest version is proposed and amends `2d9158301610`, and `devenv shell -- moon run site:build`; the record, the README and CLAUDE.md are read by hand (record 0001).
