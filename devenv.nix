{
  pkgs,
  lib,
  inputs,
  ...
}:

let
  # nixpkgs trails proto by minor versions or more, so this takes its release
  # build: the static musl one on Linux, which needs no patched loader.
  proto =
    let
      version = "0.63.1";
      target =
        {
          aarch64-darwin = "aarch64-apple-darwin";
          x86_64-darwin = "x86_64-apple-darwin";
          aarch64-linux = "aarch64-unknown-linux-musl";
          x86_64-linux = "x86_64-unknown-linux-musl";
        }
        .${pkgs.stdenv.hostPlatform.system}
          or (throw "proto ${version}: no release build for ${pkgs.stdenv.hostPlatform.system}");
      hashes = {
        aarch64-apple-darwin = "8bfde4c862381eeb6e82d0858bb6215732cbd1e384e4eae45da8fa08095e0ffd";
        x86_64-apple-darwin = "aaaff78c7125de1b765f00177f35da75ee16fb1363e07632ace27213ff5d893b";
        aarch64-unknown-linux-musl = "111f5b6a38d3979ebafbc095c8d91ef69c99d1f018addb3582179d4ab91b3441";
        x86_64-unknown-linux-musl = "8596b98ccd833d1203e71931ba25e866d3239f9d3859c922a035a7b830f29d17";
      };
    in
    pkgs.stdenvNoCC.mkDerivation {
      pname = "proto_cli";
      inherit version;
      src = pkgs.fetchurl {
        url = "https://github.com/moonrepo/proto/releases/download/v${version}/proto_cli-${target}.tar.xz";
        sha256 = hashes.${target};
      };
      sourceRoot = "proto_cli-${target}";
      installPhase = ''
        runHook preInstall
        install -Dm755 -t $out/bin proto proto-shim
        runHook postInstall
      '';
    };

  pins = lib.importTOML ./.prototools;

  # In the git common dir, so every worktree shares one proto home.
  protoHome = ''
    PROTO_HOME="$(${lib.getExe pkgs.git} rev-parse --path-format=absolute --git-common-dir)/proto"
    export PROTO_HOME
  '';
  # proto's bun puts ~/.bun/bin on PATH, whose global packages would shadow the
  # pinned tools, so it is dropped again.
  activateTools = ''
    eval "$(${proto}/bin/proto activate bash --export --no-bin --config-mode upwards 2>/dev/null)"
    PATH="$(printf '%s' "$PATH" | ${pkgs.gawk}/bin/awk -v RS=: -v ORS=: -v off="$HOME/.bun/bin" '$0 != off' | ${pkgs.gnused}/bin/sed 's/:$//')"
    export PATH
  '';
  activate = protoHome + activateTools;

  # nixpkgs' builds, each asserted, so a devenv.lock that moves one fails here.
  cargoDeny =
    assert pkgs.cargo-deny.version == "0.20.2";
    pkgs.cargo-deny;

  bun =
    assert pkgs.bun.version == pins.bun;
    pkgs.bun;
  biome =
    assert pkgs.biome.version == "2.5.13";
    pkgs.biome;

  # nixpkgs trails OpenSpec. To bump: the version, then each hash from the
  # mismatch the build reports.
  openspecVersion = "1.14.3";
  openspec = pkgs.openspec.overrideAttrs (
    finalAttrs: _: {
      version = openspecVersion;
      src = pkgs.fetchFromGitHub {
        owner = "Fission-AI";
        repo = "OpenSpec";
        tag = "v${finalAttrs.version}";
        hash = "sha256-tdTX0nkDe/aNZgLckh6/B6BtoSb40w0Y5qzg+d1LjHU=";
      };
      pnpmDeps = pkgs.fetchPnpmDeps {
        inherit (finalAttrs) pname version src;
        pnpm = pkgs.pnpm_10;
        fetcherVersion = 3;
        hash = "sha256-fKm4sBdTDeQfIiE0k301jtRbiuJrBE7YIEBu8RZxuXI=";
      };
    }
  );

  # The pinned toolchain's, which rustup reads from rust-toolchain.toml. It
  # takes PROTO_HOME where that is set: root:format runs it in a copy of the
  # tree, which is no git repository.
  rustfmt =
    assert (lib.importTOML ./rust-toolchain.toml).toolchain.channel == pins.rust;
    pkgs.writeShellApplication {
      name = "rustfmt";
      text = ''
        if [ -z "''${PROTO_HOME:-}" ]; then
          ${protoHome}
        fi
        ${activateTools}
        exec rustfmt "$@"
      '';
    };
in
{
  imports = [ "${inputs.boomdrive}/nix/devenv/structure.nix" ];

  packages = [
    pkgs.git
    pkgs.jq
    # cli:dist-cases reads its cases with it.
    pkgs.taplo
    proto
    pkgs.git-cliff
    cargoDeny
    pkgs.statix
    openspec
    inputs.plugin-openspec.packages.${pkgs.stdenv.hostPlatform.system}.check-openspec
    pkgs.nix
    bun
    biome
    pkgs.playwright-test
    # LiveStore's crates run bindgen at each build, which without this finds the
    # host's libclang.
    pkgs.rustPlatform.bindgenHook
  ];

  env.PLAYWRIGHT_BROWSERS_PATH = "${pkgs.playwright-driver.browsers-chromium}";

  # The registry namespace that moon and proto take their built-in plugins from,
  # as in sluice's and weir's shells.
  env.MOON_BUILTIN_REGISTRY_NAMESPACE = "titon";
  env.PROTO_BUILTIN_REGISTRY_NAMESPACE = "titon";

  # Every worktree shares moon's task archives; the rest of .moon/cache records
  # the checkout's absolute paths and stays its own. MOON_HOME is the
  # repository's, so no moon of the user's runs in a task.
  enterShell = ''
    if _moon_root="$(git rev-parse --show-toplevel 2>/dev/null)" &&
      _moon_common="$(git rev-parse --path-format=absolute --git-common-dir 2>/dev/null)"; then
      _moon_cache="$_moon_root/.moon/cache"
      [ -L "$_moon_cache" ] && rm -f "$_moon_cache"
      mkdir -p "$_moon_common/moon-outputs" "$_moon_cache"
      if [ ! -L "$_moon_cache/outputs" ]; then
        rm -rf "$_moon_cache/outputs"
        ln -s "$_moon_common/moon-outputs" "$_moon_cache/outputs"
      fi
      MOON_HOME="$_moon_common/moon-home"
      export MOON_HOME
    fi
    unset _moon_root _moon_common _moon_cache
    ${activate}
  '';

  # rustup goes first: proto makes the toolchain's directory before its Rust
  # plugin asks rustup for its list, and would find an empty toolchain there.
  # A task, so a script that only sources the shell's environment installs nothing.
  tasks."headwater:proto:install" = {
    exec = ''
      cd "$(${lib.getExe pkgs.git} rev-parse --show-toplevel)"
      ${pkgs.rustup}/bin/rustup toolchain install
      ${protoHome}
      ${proto}/bin/proto install --config-mode upwards
    '';
    before = [
      "devenv:enterShell"
      "devenv:treefmt:run"
    ];
  };

  treefmt.enable = true;
  treefmt.config = {
    imports = [ ./treefmt.nix ];
    projectRootFile = "devenv.nix";
    programs.rustfmt.package = rustfmt;
  };

  scripts.release-preview = {
    description = "What timber's publish would name from here, the next version and its notes: git cliff --unreleased --bump";
    exec = ''
      set -euo pipefail
      cd "$(git rev-parse --show-toplevel)"
      git cliff --unreleased --bump --strip all "$@"
    '';
  };

  scripts.site-dev = {
    description = "The site, served with live reload: astro dev";
    exec = ''
      set -euo pipefail
      cd "$(git rev-parse --show-toplevel)/site"
      bun install --frozen-lockfile
      exec bun run dev "$@"
    '';
  };
}
