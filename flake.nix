# headwater as a nix package, for `nix profile install github:boomdrivedev/headwater`
# and for a host's or Boomdrive's flake to pin by its tag, as timber's and
# sluice's are. The development shell is devenv's (devenv.nix). Rust is the
# version .prototools names, so the package is built by the compiler the
# checks ran with. The package names no version: the program names the tree
# of the flake's source, which this gives it, and the build that made it,
# and timber names the version.
{
  description = "headwater: every release newer than what a repository pins, with upstream's notes";

  inputs = {
    nixpkgs.url = "github:NixOS/nixpkgs/nixos-unstable";
    rust-overlay = {
      url = "github:oxalica/rust-overlay";
      inputs.nixpkgs.follows = "nixpkgs";
    };
  };

  outputs =
    {
      self,
      nixpkgs,
      rust-overlay,
    }:
    let
      # nixpkgs refuses x86_64-darwin since 26.11, and no release builds it.
      systems = [
        "aarch64-darwin"
        "aarch64-linux"
        "x86_64-linux"
      ];
      forAll =
        f:
        nixpkgs.lib.genAttrs systems (
          system:
          f (
            import nixpkgs {
              inherit system;
              overlays = [ rust-overlay.overlays.default ];
            }
          )
        );
      rustVersion = (builtins.fromTOML (builtins.readFile ./.prototools)).rust;
    in
    {
      packages = forAll (
        pkgs:
        let
          rust = pkgs.rust-bin.stable.${rustVersion}.minimal;
          platform = pkgs.makeRustPlatform {
            cargo = rust;
            rustc = rust;
          };
        in
        rec {
          headwater = platform.buildRustPackage {
            name = "headwater";
            src = self;
            # The family's shared crates come from weir by the revision
            # Cargo.lock pins, fetched by that revision.
            cargoLock = {
              lockFile = ./Cargo.lock;
              allowBuiltinFetchGit = true;
            };
            # LiveStore's crates, which the drive's store takes, turn on
            # rusqlite's `session` feature, which turns on libsqlite3-sys's
            # `buildtime_bindgen`, so bindgen builds SQLite's bindings at
            # each build. They read `sqlite3.h`, which pkg-config finds in
            # nixpkgs' SQLite on every platform, and the binary links the
            # library beside it. In the sandbox on Linux bindgen finds no
            # libclang without the hook; on macOS it builds without it, as
            # timber's and sluice's flakes build their own.
            nativeBuildInputs = [
              pkgs.gitMinimal
              pkgs.pkg-config
            ]
            ++ pkgs.lib.optionals pkgs.stdenv.hostPlatform.isLinux [
              platform.bindgenHook
            ];
            buildInputs = [ pkgs.sqlite ];
            # The sandbox has no checkout to ask for the tree, so weir's
            # script gives the id that git gives the files of the flake's
            # source, which are the commit's
            # (a-build-names-its-revision-and-takes-nothing-from-outside-its-tree).
            preBuild = ''
              HEADWATER_TREE=$(sh "$cargoDeps/weir-git-tree-0.0.0/source-tree.sh" ${self})
              export HEADWATER_TREE
            '';
            cargoBuildFlags = [
              "-p"
              "headwater"
            ];
            # The tests run in the devenv shell, through moon, by layer.
            doCheck = false;
            meta = {
              description = "Every release newer than what a repository pins, with upstream's notes and how big a step it is";
              homepage = "https://github.com/boomdrivedev/headwater";
              license = [
                pkgs.lib.licenses.mit
                pkgs.lib.licenses.asl20
              ];
              mainProgram = "headwater";
            };
          };
          default = headwater;
        }
      );
    };
}
