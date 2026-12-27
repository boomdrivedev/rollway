# Spec Delta

## MODIFIED Requirements

### Requirement: An asked claim is due because a member asked

The brief of an ask SHALL give the repository the reason `asked` with no link, and each claim `held` false and no intent. It SHALL give no member for the repository's new bolts, and no due intent. It SHALL give as the kinds that a unit may name each kind that `--kind` names, else each kind that flume says can run in the repository.

#### Scenario: The brief of an ask

- **WHEN** an ask with no `--kind` names one claim, and flume says that `flume/change@13` and `flume/chore@2` can run there
- **THEN** the brief gives the reason `asked` with a null link, the claim with `held` false and no intent, a null owner, no due intent, and the kinds `change` and `chore`

#### Scenario: The kinds named

- **WHEN** an ask is given `--kind change --kind fix`, and flume refuses neither
- **THEN** the brief gives the kinds `change` and `fix`

### Requirement: An ask waits for its proposal

Without `--json` and `--no-wait`, an ask SHALL say each stage of its run in a line, and what the run asks of the person with the command that answers it, until the run's proposal stands. It SHALL then print the proposal's sheet and the command that approves it, and exit 0. Where the run ends with no proposal, or waits for a retry of a stage that failed, it SHALL exit 1 with what the run printed.

#### Scenario: A run that proposes

- **WHEN** a run goes through its stages and makes a proposal
- **THEN** the ask gives a line for each stage, the sheet, and `rollway approve`

#### Scenario: A run that clashes

- **WHEN** a run ends on answers that clash
- **THEN** the ask exits 1 with the words of the clash

#### Scenario: The person stops the waiting

- **WHEN** the person presses Ctrl-C while the ask waits
- **THEN** the ask says that the planning run goes on, and ends nothing of it

## ADDED Requirements

### Requirement: The sheet of an ask says why

Where the run left its reasons, the sheet that an ask prints SHALL say where each piece goes and why in a line, what changes in each bolt that was there, each rule that needs no work with its reason, each stop of work that runs which the person decides, and under `Not said in Boom yet` each rule that lacks what a builder needs, with what is missing.

#### Scenario: A run that left its reasons

- **WHEN** a run's place holds a `planned.json`
- **THEN** the sheet gives each of its reasons by the piece, the bolt or the rule that it is of

### Requirement: An ask plans with the kinds that can run

Before it reads Boom or launches, an ask SHALL ask flume once, with `flume status --binding --json --repository <folder>`, which kinds can run in the repository's folder. A kind can run where flume gives its newest version there with no refusal and says that it lands. Where no kind can run, or `--kind` names one that flume refuses or does not give, the ask SHALL be refused with flume's words for each and the file to change, and SHALL launch nothing.

#### Scenario: A kind that can't run

- **WHEN** an ask names `--kind change`, and flume refuses `flume/change@13` there with words of its own
- **THEN** the ask exits 1 with those words, and neither `boom` nor `flume launch` runs

#### Scenario: No kind that fits

- **WHEN** flume refuses each kind of the repository
- **THEN** the ask exits 1 with the words for each kind and names `.config/flume.toml`
