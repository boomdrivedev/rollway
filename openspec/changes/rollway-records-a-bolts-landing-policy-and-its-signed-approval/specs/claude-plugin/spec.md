# Spec Delta

## MODIFIED Requirements

### Requirement: One skill teaches an agent to read, propose and answer with Rollway

The plugin SHALL hold one skill, `using-rollway`. It SHALL teach an agent to read a drive's plan and its proposals, to propose from a draft that names each bolt and unit by its name, and to set a bolt's policy with its place. It SHALL teach that approving, sending back and dropping a proposal, and approving a bolt, are a member's acts, signed by the member's security key, which an agent never runs.

#### Scenario: The skill at its path

- **WHEN** `claude-code:test` runs
- **THEN** it finds `skills/using-rollway/SKILL.md` in the plugin, and reads none of its words

#### Scenario: The skill read by Claude Code

- **WHEN** `claude-code:typecheck` validates the plugin
- **THEN** the pinned Claude Code reads the skill's name and description with no warning
