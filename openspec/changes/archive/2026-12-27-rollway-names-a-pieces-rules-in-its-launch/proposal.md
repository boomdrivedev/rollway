# Proposal

## Why

The agent of a unit starts with the names of its unit's claims, in its brief, and with the text of none. Flume now puts the full text of a piece's rules in front of the agent, but only of the rules that the launch itself names: it takes none from the brief's words. Rollway knows them, since each unit holds its claims by version, and its launch does not say them.

## What Changes

- The launch that Rollway asks of flume for a unit names each claim of the unit, once, as `--rule <name>@<version>`, in the order that the unit holds them.
- A unit with no claim is launched as today.
- The brief stays as it is, and still names each claim by its version.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `unit-runs`: a unit's launch names the unit's claims to flume as the rules of its work.

## Impact

- `crates/rollway-command/src/flume.rs`: what a launch asks of flume, and its arguments.
- `crates/rollway-command/src/commands/run.rs`: the launch of a unit.
- `README.md`: what `rollway run` gives flume.
- flume: a launch with `--rule` needs the flume whose `flume launch` takes it, which its change `each-rule-of-a-piece-stands-whole-at-its-start` brings.
- No event, no store, no brief and no WebAssembly module changes.
