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

timber's publish does not run for Rollway yet, so `v0.2.2` stays the
newest release. Its GitHub release holds its binaries for x86_64 and
aarch64 Linux and aarch64 macOS, and a machine installs it from the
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

## License

MIT, see `LICENSE`.
