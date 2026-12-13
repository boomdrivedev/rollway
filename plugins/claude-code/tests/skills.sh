#!/usr/bin/env bash
# The plugin's skill, which teaches an agent to use Rollway, at its path
# (rollways-plugin-teaches-an-agent-to-use-rollway-with-one-skill). The
# script lists the file of skills/ and reads none of it: no task reads the
# words of a skill (no-task-reads-markdown). The pinned Claude Code's
# strict validation in claude-code:typecheck reads it. Each case that
# fails prints `claude-code: skills: <what>`.
#
# boom's plugins/claude-code/tests/skills.sh at boomdrivedev/boom
# aeab020f, for Rollway's one skill: one case, so no loop.

set -u
here=$(cd "$(dirname "$0")" && pwd)
plugin=$(cd "$here/.." && pwd)

file=using-rollway/SKILL.md
if [ ! -f "$plugin/skills/$file" ]; then
  echo "claude-code: skills: no skills/$file" >&2
  exit 1
fi
echo "claude-code: skills: each skill is at its path"
