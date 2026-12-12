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
version. The flake gives `rollway-claude-plugin` beside `rollway`, from
one revision: Rollway's Claude Code plugin, whose skill
`rollway:using-rollway` teaches an agent to read a drive's plan, to
propose, and to leave each answer to a member. The Boomdrive set takes
both from Rollway's flake at a release tag, and carries both to each
host.

## Working here

```sh
devenv shell -- moon run :#check-static   # what the gate requires
devenv shell -- moon run :#check-fast     # the fast layer, tests among them
```

## License

MIT, see `LICENSE`.
