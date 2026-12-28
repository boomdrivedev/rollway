# Tasks

Each check runs alone, one `sluice exec` at a time.

## 1. The launch names the rules

- [ ] 1.1 `Launch` in `crates/rollway-command/src/flume.rs` gains `rules: Vec<String>`, each a rule as `<name>@<version>`, with a comment that says its point. `launched` gives `--rule` and the rule as two arguments for each, in the list's order, after `--base` and before `--brief`, and gives none for an empty list (design 3). In the test `the_arguments_of_each_call`, `a_launch` holds the two rules `b-rule@0123456789ab` and `a-rule@ba9876543210` and the whole launch gives both in that order, and the plain launch holds none and gives no `--rule`. Each other `Launch { .. }` still compiles. Check: `sluice exec main -- moon run command:test-files -- --lib flume::tests::the_arguments_of_each_call`.
- [ ] 1.2 `launch_of` in `crates/rollway-command/src/commands/run.rs` fills `rules` from the unit's `claims`: all of them, whatever their kind in Boom, each `<name>@<version>` once at its first place, and no claim of the bolt or of another unit (designs 1 and 2). The brief stays as it is (design 4). A new test `the_rules_of_a_units_launch`, beside `the_launch_of_a_bolts_unit`, holds a unit with two claims, in their order and with both in the brief; one that holds a claim twice; and one with no claim. Check: `sluice exec main -- moon run command:test-files -- --lib commands::run::launches::the_rules_of_a_units_launch`.
- [ ] 1.3 The test `the_launch_of_a_bolts_unit` in `run.rs` expects the unit's claim in `rules`. Check: `sluice exec main -- moon run command:test-files -- --lib commands::run::launches::the_launch_of_a_bolts_unit`.

## 2. A whole pass and a follow

- [ ] 2.1 The scripted launch of `run.rs`, `Flume::launch` in its module `scripts`, takes the rules that it expects and puts them in its arguments where `launched` does. Each test of the module `pass` that scripts a launch names the claim of a unit that `support::unit` writes, and none for one that `support::no_bolt` writes. Check: `sluice exec main -- moon run command:test-files -- --lib commands::run::pass`.
- [ ] 2.2 A new test `the_rules_of_each_launch` in `crates/rollway-command/src/commands/follow.rs` follows a bolt of two units, each with a claim, and reads the arguments of each launch: the bolt's holds no `--rule`, and each unit's holds its own claim alone, once. Check: `sluice exec main -- moon run command:test-files -- --lib the_rules_of_each_launch`.
- [ ] 2.3 The row of `rollway run` in `README.md` says that the launch of a unit names each of its claims to flume, which gives their text to the stages that ask for it. In the crate `rollway-command`, nothing that the tasks above changed fails the lint. Check: `sluice exec main -- moon run command:lint`.
