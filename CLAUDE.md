# Project instructions

## Commit and PR messages

Do not add Claude/Anthropic attribution to commits or pull requests in this repo:
- No `Co-Authored-By: Claude ...` trailers on commits.
- No "🤖 Generated with Claude Code" (or similar) lines in commit messages or PR descriptions.

This overrides the default git/PR workflow behavior that appends this attribution.

## Repository Rules, Build Automation & Skill

Follow [`AGENTS.md`](./AGENTS.md) for strict vault-safety, backward-compatibility, non-destructive `.enc` import, migration, `--locked`, and UniFFI rules, [`Makefile`](./Makefile) for local Linux/macOS build & install targets, and [`.agents/skills/sekrets-dev/SKILL.md`](./.agents/skills/sekrets-dev/SKILL.md) for architecture and task playbooks.
