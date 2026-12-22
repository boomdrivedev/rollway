## ADDED Requirements

### Requirement: A bolt's owner is set on an open bolt or on a bolt that a waiting proposal makes

The rules SHALL take a bolt's owner set only where its bolt is an open bolt of the plan, or a bolt that a waiting proposal makes, and where the bolt is of the event's repository. The standing SHALL then hold the bolt's owner, which is a member or none, where the owner came from, and its intent, in place of any owner before. The rules SHALL take the owner whatever member it names.

#### Scenario: An owner set on a bolt that a waiting proposal makes

- **WHEN** a proposal that makes a bolt waits, and the bolt's owner is set to a member from `intent`, naming the intent
- **THEN** the rules take it, and the standing holds that member as the bolt's owner, from `intent`, with the intent

#### Scenario: The owner stays once the yes makes the bolt

- **WHEN** a bolt that a waiting proposal makes has an owner, and a member approves the proposal
- **THEN** the rules take the yes, and the standing holds the open bolt's owner as it was set

#### Scenario: A bolt owned again

- **WHEN** an open bolt's owner is a member from `intent`, and its owner is then set to no member from `drive`
- **THEN** the rules take it, and the standing holds no owner for the bolt, from `drive`, with no intent

#### Scenario: An owner set on a closed bolt

- **WHEN** the owner of a bolt that has closed is set
- **THEN** the rules refuse it under the rule that a bolt is not open

#### Scenario: An owner set on a bolt that no waiting proposal makes

- **WHEN** the owner of a bolt is set, and the bolt is neither in the plan nor in a waiting proposal, because its proposal was sent back
- **THEN** the rules refuse it under the rule that a bolt is not open

#### Scenario: An owner set under another repository

- **WHEN** the owner of an open bolt of one repository is set by an event that names another repository
- **THEN** the rules refuse it under the rule that a bolt is of another repository

#### Scenario: Each owner names a bolt

- **WHEN** any sequence of acts is judged from an empty plan, each against what the acts before it left
- **THEN** after each act that the rules take, each owner that the standing holds names a bolt of the plan or a bolt that a proposal makes
