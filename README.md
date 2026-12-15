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

A version of Rollway is the name that git-cliff gives a landing of main
in timber's publish, and timber tags the commit that main landed. No
file of the tree carries a version: the manifests name none, and
`cliff.toml` is only the template of the notes. `rollway --version`
names the revision the binary was built from and the build that made
it, never a version.

A landing makes a version of Rollway where it changes what Rollway's
flake builds, or the plugins that a host takes at the tag, as
`.config/timber.toml` declares to timber; a landing of the specs, the
store's schema, the docs or the shell's tools alone makes none.

At each push to `main`, the workflow `release` runs timber's publish
and then its follow by the one step of timber's own action,
`boomdrivedev/timber-action@v1`, signed as `main`, the signer that
`.config/timber.toml` lists. `v0.2.2`'s GitHub release holds its
binaries for x86_64 and aarch64 Linux and aarch64 macOS. A version after
`v0.2.2` carries no binary. A machine installs each version from the
flake at its tag:

```sh
nix profile install github:boomdrivedev/rollway/v0.2.2
rollway --version   # rollway revision <commit>, built by <rustc> for <target>
```

The flake gives `rollway-claude-plugin` beside `rollway`, from one
revision: Rollway's Claude Code plugin, whose skill
`rollway:using-rollway` teaches an agent to read a drive's plan, to
propose, and to leave each answer to a member. The Boomdrive set takes
both from Rollway's flake at a release tag, and carries both to each
host.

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
