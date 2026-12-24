# Spec Delta

## ADDED Requirements

### Requirement: Clashes with --json are an error of kind conflict

Where the answers of a run clash, `rollway planning propose` with `--json` SHALL print an `error` of kind `conflict` on standard output, with why as `message`, an empty `next`, and the members `clashes`, `written` and `committed`: each clash, what the run wrote before it, and the commit of `clashes.json`. It SHALL still exit 3, and the file `clashes.json` SHALL keep its form.

#### Scenario: One bolt with two goals

- **WHEN** `rollway planning propose` runs with `--json` on answers that give one new bolt two goals
- **THEN** it exits 3, `error` holds the kind `conflict`, one clash `bolt-differs` in `clashes` and the commit in `committed`, and the committed `clashes.json` holds `clashes` and `written` at its top
