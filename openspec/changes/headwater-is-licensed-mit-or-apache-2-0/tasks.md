# Tasks

Every command runs inside `devenv shell`, as written. A task is done once
the check it names passes, run as it names it.

## 1. The licenses and the manifests

- [x] 1.1 `LICENSE` moves to `LICENSE-MIT`, whose copyright line reads `Copyright (c) 2026 MadSwan LLC`, and `LICENSE-APACHE` holds the Apache License, Version 2.0, each byte for byte boom's; `treefmt.nix` excludes both by name in place of `LICENSE`. Verify with `devenv shell -- moon run root:format`.
- [x] 1.2 The Cargo workspace's `license` is `MIT OR Apache-2.0`, which each crate takes with `license.workspace = true`; the `meta.license` of the flake's `headwater` lists `pkgs.lib.licenses.mit` and `pkgs.lib.licenses.asl20`; `site/package.json` states `MIT OR Apache-2.0`. Verify with `devenv shell -- moon run cli:typecheck nix:lint nix:typecheck site:format root:format`.

## 2. The licenses of headwater's crates

- [x] 2.1 devenv.nix puts cargo-deny 0.20.2 in the shell, asserted of nixpkgs' build, and `check-toolchain.sh` holds it to that version. Verify with `devenv shell -- moon run root:toolchain`.
- [x] 2.2 `deny.toml` lists boom's licenses, reads every target and every feature, clarifies each of LiveStore's crates to Apache-2.0 by its repository's `LICENSE`, and allows MPL-2.0 for `version-ranges` alone; `root:licenses` runs `cargo deny --locked --workspace check licenses` with `deny.toml`, `Cargo.toml`, `Cargo.lock` and each crate's `Cargo.toml` among its inputs, tagged `check-fast` and `check-static`. Verify with `devenv shell -- moon run root:licenses`, which passes, and with `cargo deny --locked --workspace --config <copy> check licenses` from the shell, which fails naming `version-ranges` with a copy of `deny.toml` that has no exception, and naming `unicode-ident` with a copy whose list has no `Unicode-3.0`.
- [x] 2.3 Record 0009 holds the choice to allow MPL-2.0 for `version-ranges` alone, proposed, with the paths not taken. Read by hand: no task reads a Markdown file for its words (`no-task-reads-markdown`).

## 3. The words

- [x] 3.1 The README's license section names the two licenses and MadSwan LLC; `CONTRIBUTING.md` states the Developer Certificate of Origin 1.1 and `git commit -s`; `CLAUDE.md` and `.moon/workspace.yml` name `root:licenses` among the static tasks. Verify with `devenv shell -- moon run root:format`; the Markdown is read by hand, as 2.3 says.

## 4. The gate

- [ ] 4.1 Run `root:format`, `root:licenses`, each crate's `format`, `lint` and `typecheck`, `nix:lint`, `nix:typecheck`, `site:format`, `site:lint` and `site:typecheck` through `sluice exec main`, and `root:toolchain`, `root:versions` and `root:release` with `devenv shell -- moon run`.
