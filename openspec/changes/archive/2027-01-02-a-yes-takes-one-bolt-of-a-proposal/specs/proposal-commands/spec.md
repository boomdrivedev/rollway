# Spec Delta

## ADDED Requirements

### Requirement: The sheet lists the bolts that wait by name

The sheet of `rollway show` of a waiting proposal SHALL give, under its question and for each repository, how many bolts wait, as `shop: 4 bolts wait`, and a row for each: its name, how many units of it the proposal adds, changes or moves, `after` with the name of each waiting bolt that a unit of it waits for, and each owner whose part it is in, by their id. In several parts it SHALL give the units of each, as `1 + 1`.

#### Scenario: Four bolts of two owners

- **WHEN** a proposal waits with a bolt of three units, one of two units that waits for the first, one of four units of member A, and one with a unit of member A and a unit of member B
- **THEN** the list says that 4 bolts wait, with `3 units`, then `2 units` and `after` the first's name, then `4 units` and A, then `1 + 1` and both owners

#### Scenario: Two repositories

- **WHEN** a proposal over two repositories is shown
- **THEN** the list counts the bolts of each repository by itself

### Requirement: The list says what a yes for one bolt cannot take

The list SHALL say of a bolt with no unit that a yes names, and of a repository's units with no bolt, which it counts, that a yes to the whole takes them. Of a bolt that has the yes of one of its parts, it SHALL say whose yes it still waits for.

#### Scenario: A bolt with one yes of two

- **WHEN** a bolt is in the parts of members A and B, A's part has a yes, and the proposal is shown
- **THEN** the bolt's row says that it waits for B's yes

#### Scenario: Units with no bolt

- **WHEN** a proposal of one bolt and two units with no bolt is shown
- **THEN** a row says that 2 units have no bolt and that a yes to the whole takes them

### Requirement: A bolt's name stands whole beside its title

A sheet SHALL give under the title of each bolt its name, whole and on one line at any width, as `--only` takes it. Where two bolts or more wait, the end of a sheet that is only shown SHALL give `rollway approve --only <bolt>` beside `rollway approve`.

#### Scenario: A name to copy

- **WHEN** a proposal of two bolts is shown in a terminal of 60 columns, and the name under the first title is given to `rollway approve --only`
- **THEN** the command takes that bolt

### Requirement: A sheet of a proposal in part approved gives what still waits

Where some bolts of a waiting proposal are work, its sheet, its JSON and `rollway proposals` SHALL give only the bolts and units that still wait, and the sheet SHALL say how many bolts are work already. Once the proposal ended, its sheet SHALL give all that it held, each bolt and unit as its own answer found it.

#### Scenario: After one yes of three bolts

- **WHEN** a member approved one of three bolts and the proposal is shown, then approves the others and it is shown again
- **THEN** the first sheet gives two bolts, numbers their units from 1 and says that 1 bolt is work already, and the second gives the three, approved

### Requirement: The sheet's JSON gives the bolts that wait

The JSON of a sheet SHALL hold `bolts_waiting`, a list with the `bolt`, `repository`, `name` and number of `units` of each, the names that it comes `after`, its `owners`, each with their units and whether they approved, and `takes_only`, whether `--only` takes it. It SHALL hold `no_bolt_waiting`, how many units with no bolt wait, and `bolts_work`, each bolt of the proposal that is work.

#### Scenario: A program that reads the list

- **WHEN** `rollway show --json` gives the proposal of four bolts of two owners
- **THEN** `bolts_waiting` has four entries in the order of the text, and `bolts_work` is empty

## MODIFIED Requirements

### Requirement: A sheet says of the answered part what it closes

Where a member answers one part of several, or some bolts, the sheet SHALL name the open bolts that this answer closes: those that a bolt which becomes work with it takes the last unit out of, where nothing that waits in the proposal goes into them. An answer that makes no work closes none.

#### Scenario: One of two parts takes a bolt's last unit

- **WHEN** a proposal has two parts, of which one drops the only unit of an open bolt, and a member approves that part first
- **THEN** its sheet says that the yes closes the bolt

#### Scenario: A bolt that another waiting bolt fills

- **WHEN** a proposal moves the only unit of open bolt X to bolt Y and adds a unit to X, and a member approves Y alone
- **THEN** its sheet does not say that the yes closes X
