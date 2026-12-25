//! The name of the program's build: the tree id of its checkout, its
//! compiler and its target. The paths are all that a build by cargo reads of
//! the tree. The component `rollway` in `.config/timber.toml` also holds
//! `flake.nix`, `flake.lock` and `nix/`, which the Nix package alone is built
//! from.

fn main() {
    weir_git_tree::stamp(
        "ROLLWAY",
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
