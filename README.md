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

## Working here

```sh
devenv shell -- moon run :#check-static   # what the gate requires
devenv shell -- moon run :#check-fast     # the fast layer, tests among them
```

## License

MIT, see `LICENSE`.
