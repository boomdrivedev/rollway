# Rollway

Rollway is the Boomdrive family's planning tool. It turns the claims
that a member accepts in Boom into bolts and units, and keeps the plan
alone, in its own store for each drive: a planning run puts each
proposed change to the plan to a member, the member approves it, sends
it back or drops it, and Rollway records the yes, signed by the
member's key, linking each unit to the claims that it makes hold. It
runs on each host as a command line, and in the cloud as its store's
copy and the page's rules, with one library of rules for both, and
never in a repository's CI. Boom's narrative
`rollway-the-familys-planning-tool` explains the design, with the
claims that it includes.

**Status: designed, not built.** This repository holds the scaffold:
the command line's crate and the rules' crate, with no behaviour yet.
The code follows Rollway's claims in Boom.

## Installing

Each release is a tag, `v<x.y.z>`, with binaries for x86_64 and aarch64
Linux and aarch64 macOS on its GitHub release, and Rollway's flake at
the tag:

```sh
nix profile install github:boomdrivedev/rollway/v0.1.0
rollway --version   # rollway revision <commit>, built by <rustc> for <target>
```

The binary names the revision that it was built from, never its
version. The Boomdrive set takes Rollway from its flake at a release
tag.

## Working here

```sh
devenv shell -- moon run :#check-static   # what the gate requires
devenv shell -- moon run :#check-fast     # the fast layer, tests among them
```

The gate requires `check-static` alone, and `root:licenses` is among
it: it reads the license of each crate that the workspace's build
resolves with cargo-deny against `deny.toml`, and fails a crate with
none or with one off the list.

## License

Rollway is licensed under either of

- the Apache License, Version 2.0 ([LICENSE-APACHE](LICENSE-APACHE)), or
- the MIT license ([LICENSE-MIT](LICENSE-MIT)),

at your option. Copyright (c) 2026 MadSwan LLC.

A contribution comes in under the same two licenses, with a Developer
Certificate of Origin sign-off on each of its commits
([CONTRIBUTING.md](CONTRIBUTING.md)).
