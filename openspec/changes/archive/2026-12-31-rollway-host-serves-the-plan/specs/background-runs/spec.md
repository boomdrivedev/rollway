# Spec Delta

## MODIFIED Requirements

### Requirement: A run's end says whether the store alone takes the plan further

Where a run ends by itself and nothing that is left can go on before Rollway's store holds a new event, the run's file SHALL say so, with how far the run had read that store and Flume's, and whether new work was held back then. Such an end SHALL count only while that is as it was, and Flume's store holds no later launch or end of the plan's work. A unit or a bolt that waits for an answer of flume or of Boom SHALL not count as such. No window SHALL print it, as text or with `--json`.

#### Scenario: A bolt that waits for an approval

- **WHEN** a run ends with a manual bolt that waits for its approval as all that is left, and a window with `--json` watches it
- **THEN** the file says that the store alone takes the plan further, and the window's last object is what a follow prints

#### Scenario: A launch that flume refuses to answer

- **WHEN** a run ends with a unit for which flume holds no launch
- **THEN** the file does not say so

#### Scenario: A run that ended during a join

- **WHEN** a run ends with one unit left, which waits for the drive's join to a cloud, and the join is then given up
- **THEN** the file says that new work was held back, and the resident's next look starts a run

#### Scenario: A launch that ends after the run

- **WHEN** a run ends so, and Flume's store then gains the end of a launch that the plan names
- **THEN** the resident's next look starts one run, and that run's file gives the number of that end as how far it read Flume's store

#### Scenario: A file of an earlier Rollway

- **WHEN** the last value of a drive's file says that the store alone takes the plan further, and gives no number of Flume's store
- **THEN** it reads as an end of a run that had read nothing of Flume's store
