# Verify: a-rollway-proposal-takes-a-yes-for-each-owners-part

Verified at `8f11acb` on `change/a-rollway-proposal-takes-a-yes-for-each-owners-part`, against `bolt/rollways-work-has-one-owner`.

## Verdict

Not archived. The gate fails on `rollway:lint`, so the change goes back to its apply stage.

## The gate's checks

`sluice exec bolt/rollways-work-has-one-owner`, run once: 8 tasks passed and 1 failed.

| task | outcome |
|---|---|
| `claude-code:typecheck` | passed |
| `nix:typecheck` | passed |
| `root:format` | passed |
| `rollway:format` | passed |
| `rollway:typecheck` | passed |
| `rollway:lint` | **failed** |
| `rules:format` | passed |
| `rules:lint` | passed |
| `rules:typecheck` | passed |

`rollway:lint` fails under clippy's `-D warnings`:

```
error: very complex type used. Consider factoring parts into `type` definitions
   --> crates/rollway/src/planning/acts.rs:185:23
    |
185 |     let mut by_owner: BTreeMap<Option<String>, (Vec<String>, BTreeSet<String>, BTreeSet<String>)> =
    |                       ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
    |
    = note: `-D clippy::type-complexity` implied by `-D warnings`
error: could not compile `rollway` (lib) due to 1 previous error
error: could not compile `rollway` (lib test) due to 1 previous error
```

The run also says that sluice's sandbox refused moon a name lookup and a network connection. This did not fail any task.

## OpenSpec

- `openspec validate a-rollway-proposal-takes-a-yes-for-each-owners-part --strict`: `Change 'a-rollway-proposal-takes-a-yes-for-each-owners-part' is valid`.
- `openspec instructions apply --change a-rollway-proposal-takes-a-yes-for-each-owners-part --json`: `state` is `all_done`, and each of the 20 tasks is marked done.

## The work against the specs

Each test, fixture and schema file that the tasks name as proof of a scenario exists in the tree:

- `schema/v5/` holds `BoltUnowned`, `PartAnswered`, `ProposalPartsSet` and `shared`, and `crates/rollway/src/events/mod.rs` gives `VERSIONS` as `[1, 2, 4, 5]` (task 1.1).
- `crates/rollway/tests/answers/` holds `units-of-two-owners-in-one-bolt.json`, `a-unit-of-two-owners-intents.json`, `a-unit-of-no-owner.json`, `earlier-units-keep-their-parts.json` and `a-sent-back-part-placed-again.json` (tasks 4.1 and 5.2).
- Each test function that tasks 3.1, 4.2, 4.3, 5.1, 5.2, 6.1, 7.1, 7.2 and 7.3 name is defined in `crates/`.

The proof of each scenario is a test, and no gate runs a test. Since the gate failed, this stage ran no test. Whether the scenarios hold must be checked again after the lint is fixed.
