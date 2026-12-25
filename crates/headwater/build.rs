//! The name of the program's build: the tree id of its checkout, its
//! compiler and its target. The paths are all that a build by cargo reads of
//! the tree. The component `headwater` in `.config/timber.toml` also holds
//! `flake.nix` and `flake.lock`, which the Nix package alone is built from,
//! and leaves out `rust-toolchain.toml`, which that package does not read:
//! it takes its Rust from `.prototools`.

fn main() {
    weir_git_tree::stamp(
        "HEADWATER",
        &[
            "Cargo.lock",
            "Cargo.toml",
            "crates",
            "plugins",
            "rust-toolchain.toml",
            ".prototools",
        ],
    );
}
