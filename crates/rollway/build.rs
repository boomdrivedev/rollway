//! The name of the program's build: the tree id of its checkout, its
//! compiler and its target. The paths are those of the component `rollway` in
//! `.config/timber.toml`, so each version's program names its own tree.

fn main() {
    weir_git_tree::stamp(
        "ROLLWAY",
        &[
            "Cargo.lock",
            "Cargo.toml",
            "crates",
            "flake.lock",
            "flake.nix",
            "nix",
            "plugins",
            "rust-toolchain.toml",
            ".prototools",
        ],
    );
}
