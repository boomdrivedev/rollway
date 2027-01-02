# milestone-changes Specification

## Purpose
How a person makes, changes, orders and drops a drive's milestones and ends a target in words: from one file or by a command's arguments, with one signature, shown in plain words before the key signs.

## Requirements

### Requirement: One file makes several milestones with one signature

`rollway milestone make <file>` SHALL read a TOML file whose `[[milestones]]` each have a `name`, a sentence `says` and one target or more in `targets`. It SHALL write all that the file asks for as one `v1.MilestonesChanged`, signed once by the member's key, or write nothing (`a-milestone-lists-claims-and-where-each-must-run-and-is-reached-once@800fce569cd8`).

#### Scenario: Two milestones by one touch

- **WHEN** a file holds `sign-in-by-code` and then `codes-by-message`, and `rollway milestone make` is run with it on a drive with no milestone
- **THEN** the key signs once, the store holds one `v1.MilestonesChanged`, and the drive's order is `sign-in-by-code` and then `codes-by-message`

#### Scenario: One entry that is refused

- **WHEN** the second milestone of a file has the name of one that stands
- **THEN** neither is made, and the store holds the events that it held before

### Requirement: A file says where each milestone stands

A milestone of the file SHALL stand first where it has `first = true`, and after the milestone that `after` names, one of the file or one that stands. With neither, the file's first one SHALL stand last in the drive's order, and each other one after the one before it in the file.

#### Scenario: No place given

- **WHEN** a drive has `the-plan-is-kept`, and a file makes two milestones and gives neither a place
- **THEN** the order is `the-plan-is-kept`, the file's first and the file's second

#### Scenario: A place after one that stands

- **WHEN** a drive has two milestones, and a file makes one with `after` and the name of the first
- **THEN** the new one stands between the two

### Requirement: The same file changes milestones that stand

Each `[[changes]]` of the file SHALL name in `milestone` one that stands, and give what it has from now on: a `name`, a sentence `says`, its whole list of `targets`, or its place, or `drop = true` alone. A target that the list has as it stands SHALL stay, with the word that ended it. One that the list lacks SHALL be taken off, and a new one added.

#### Scenario: A file that makes, describes, moves and drops

- **WHEN** a file makes one milestone, gives a second another sentence, puts a third first and drops a fourth
- **THEN** one signature writes the four changes, and the order and the words are as the file says

#### Scenario: A list with one new target

- **WHEN** a milestone has a target in words that ended and one claim's target, and a change lists both and one more
- **THEN** the signed act holds the new target alone, and the first target has still ended

#### Scenario: A file that changes nothing

- **WHEN** each entry of a file says what stands already
- **THEN** the command is refused, says that nothing changes, and the key is asked nothing

### Requirement: One milestone is changed by arguments

`rollway milestone describe <milestone>` SHALL take `--name`, `--says` and `--targets <file>`, one of them or more. `move <milestone>` SHALL take `--after <milestone>` or `--first`, and `drop <milestone>` no more than its name. Each SHALL do what one `[[changes]]` of a file does, with one signature. A milestone SHALL be named by its name or its id, and a name that two have SHALL be refused with the id of each.

#### Scenario: A move

- **WHEN** a drive's order is `a-first`, `b-second` and `c-third`, and `rollway milestone move c-third --first` is run
- **THEN** the order is `c-third`, `a-first` and `b-second`, by one signature

#### Scenario: Another sentence and other targets

- **WHEN** `rollway milestone describe a-first` is run with `--says` and with a file of `targets`
- **THEN** one act holds the new sentence, each target taken off and each one added, and the name stays

#### Scenario: A milestone that nobody has

- **WHEN** `rollway milestone drop` names a milestone that the drive does not have
- **THEN** it is refused with the name and with `rollway milestones`, and the key is asked nothing

### Requirement: A target names an accepted version of a claim

A target's `claim` SHALL be `<name>@<version>`, its version whole or its first 4 digits or more. Rollway SHALL ask Boom which version of the claim is accepted, and the signed act SHALL hold that version whole. Another version, a claim that has no accepted one, and a claim of which Boom gives no answer SHALL each be refused before the key is asked, with the accepted version where there is one.

#### Scenario: The start of a version

- **WHEN** a file names `a-person-signs-in-with-a-code@1f0c`, and Boom's accepted version is `1f0c2b3a4d5e`
- **THEN** the act and the page before the touch hold `a-person-signs-in-with-a-code@1f0c2b3a4d5e`

#### Scenario: A claim that is not accepted

- **WHEN** a file names a version that is only proposed, or one that a newer version replaced
- **THEN** the command is refused with that claim, and the key is asked nothing

#### Scenario: Boom gives no answer

- **WHEN** Boom does not answer about a claim of the file
- **THEN** the command is refused with Boom's words, and the key is asked nothing

### Requirement: A target names a place that timber knows

A target's `on` SHALL be `<component>/<place>`, a channel or an installation that timber says a repository declares. Rollway SHALL look in the repository that `repository` names, else in each that Boom registers for the drive. Where it finds none or several, the command SHALL be refused before the key is asked. It SHALL say where it found them, which repositories gave no answer and why, and how the file names the place whole.

#### Scenario: A channel and an installation

- **WHEN** `acme/client` declares the channel `stable` of `client`, `acme/api` declares the installation `production` of `api`, and a file has `on = "client/stable"` and `on = "api/production"`
- **THEN** the act holds a channel of `acme/client` and an installation of `acme/api`, with the component of each

#### Scenario: A place that two repositories have

- **WHEN** two registered repositories declare `client/stable`, and the target names no `repository`
- **THEN** the command is refused with both repositories, and the key is asked nothing

#### Scenario: A place that no repository has

- **WHEN** no repository that answered declares `client/stabel`, and one gave no answer
- **THEN** the command is refused with the place, and with the repository that gave no answer and why

### Requirement: A file can name a place whole

In place of `on`, a target SHALL take `repository`, `component` and one of `channel` and `installation`. Rollway SHALL take such a place as it is written, and ask timber nothing about it.

#### Scenario: No timber on the computer

- **WHEN** timber is not on the computer, and a file names `repository`, `component` and `channel` of a target
- **THEN** the milestone is made with that place, and timber was not asked

### Requirement: A target in words names the member who ends it

A target with `words` SHALL have `by`, the id of the member who ends it, or `me` for the member whose key signs the act. The signed act and the page before the touch SHALL hold the member's id.

#### Scenario: A word of one's own

- **WHEN** `mbr-ada` signs a file whose target in words has `by = "me"`
- **THEN** the act's target has `mbr-ada` as its `by`, and the page before the touch names `mbr-ada`

### Requirement: The file is refused where it does not read whole

A file that is no TOML, a key that Rollway does not know, a key that is missing, two keys that exclude each other and an entry with no form of its own SHALL each be refused before anything is asked. The refusal SHALL name the file, the table and the key, with the closest known key where one is close. Text of more than one line, with a character that controls a terminal, or with space at an end or twice in a row SHALL be refused, and a secret SHALL be refused by its field and not repeated.

#### Scenario: A misspelled key

- **WHEN** a milestone of the file has `tragets`
- **THEN** the command is refused with the file, `milestones`, `tragets` and `targets`, and neither Boom, timber nor the key was asked

#### Scenario: A sentence that controls a terminal

- **WHEN** a file's `says` holds an escape character
- **THEN** the command is refused with the field, and prints no such character

### Requirement: The member reads what the key signs

Before the key signs, the terminal SHALL show each change of the act in the act's order, in plain words: each milestone by its name, its sentence, its place, each target with its claim and version or its words, its place with the component and the repository, and its member. The words SHALL be drawn from the act that the key signs, and SHALL hold each text of its changes to the letter, but for ids that Rollway gave. They SHALL name who signs.

#### Scenario: What is shown and what is signed

- **WHEN** any list of changes is put before the key
- **THEN** each name, sentence, claim, repository, component, place, word and member that the signed act holds stands in the words that the member was told

#### Scenario: Ctrl-C before the touch

- **WHEN** the member ends the command while the key waits
- **THEN** the store holds the events that it held before

### Requirement: A taken name and a reached milestone are refused before the touch

A name that the act gives SHALL be refused where another milestone of the drive that is not dropped has it once the act is done. A change of the targets of a reached milestone SHALL be refused. Each refusal SHALL come before the key is asked, name the milestone and give `rollway milestones`. The store's own refusals of the act SHALL come before the touch too.

#### Scenario: A name that stands

- **WHEN** a file makes a milestone under the name of one that stands, open or reached
- **THEN** the command is refused with the name, and the key signs nothing

#### Scenario: A name that the same file sets free

- **WHEN** a file drops `sign-in-by-code` and makes another one of that name
- **THEN** the command is taken

#### Scenario: A reached milestone

- **WHEN** a change gives a reached milestone other targets, and another command gives it another sentence
- **THEN** the first is refused as reached with the key asked nothing, and the second is taken

### Requirement: Milestones that changed since they were read are refused

The act SHALL name the milestones as the command first read them. Once Boom and timber have answered, Rollway SHALL read the store again, and SHALL refuse the act before the touch where the milestones changed meanwhile. Where they change while the key waits, the store SHALL refuse the act. Each refusal SHALL say that nothing changed by the command and to run it again.

#### Scenario: A change while Boom answers

- **WHEN** another member drops a milestone after the command read them and before the key is asked
- **THEN** the command is refused under the rule that the milestones changed since, and the key signs nothing

#### Scenario: A change while the key waits

- **WHEN** another member moves a milestone while the key waits for its touch
- **THEN** the store takes nothing of the command, and the command says so

### Requirement: The member reads what stands after the touch

Once the act is written, the command SHALL say when it was signed and give the milestones as the store then holds them: the open ones in their order, each with how many targets it has, then the reached ones, each as reached, and the command that shows what is left. Where the act waits for the cloud, it SHALL say that and give no such list.

#### Scenario: After a move

- **WHEN** `rollway milestone move c-third --first` was signed
- **THEN** the answer gives the time, `c-third` as the first of the three milestones, and `rollway milestones`

#### Scenario: As JSON

- **WHEN** the same command is run with `--json`
- **THEN** it gives the event's arguments, the key's fingerprint and `milestones`, each with its id, its name, its state and its count of targets, in that order

### Requirement: The named member ends a target in words

`rollway milestone end <milestone> [<words>]` SHALL end one target in words of an open milestone by one signed `v1.MilestoneTargetEnded`. The words SHALL be the target's sentence or its start, and can be left out where one such target is open. `--says` SHALL give what the member adds. A key of any other member SHALL be refused before the touch, with the member that the target names (`a-target-in-words-ends-by-the-word-of-the-member-it-names@896111c2d6d0`).

#### Scenario: The member ends it

- **WHEN** a target in words names `mbr-ada`, and `mbr-ada` runs `rollway milestone end sign-in-by-code`
- **THEN** the page before the touch gives the whole sentence, the key signs once, and the target has ended

#### Scenario: Another member

- **WHEN** `mbr-sam` runs the same command
- **THEN** it is refused with `mbr-ada`, the key signs nothing, and the target has not ended

#### Scenario: Several targets in words

- **WHEN** a milestone has two open targets in words, and the command gives no words
- **THEN** it is refused with the sentence of each, and the key is asked nothing

#### Scenario: A target that no word ends

- **WHEN** the words name a target that has ended already, or the claim of a target
- **THEN** it is refused before the touch, and says that it has ended, or that what runs meets it

### Requirement: An agent's session signs no change of the milestones

Where `FLUME_PLACE_ID` or `FLUME_PLACE` gives the session a place, each part of `rollway milestone` SHALL be refused before it reads the file or the store. It SHALL say that a person makes the change, and give the command for the person to run.

#### Scenario: An agent makes a milestone

- **WHEN** `rollway milestone make next.toml` runs with `FLUME_PLACE` set
- **THEN** it is refused, says that a person runs `rollway milestone make next.toml`, and no store is read and no key asked
