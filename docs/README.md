# Documentation

Project documents. The project overview, build steps and license are in the root
[README.md](../README.md); working rules for AI assistants are in
[.claude/CLAUDE.md](../.claude/CLAUDE.md).

| Document | What it is | Read it when |
|---|---|---|
| [REQUIREMENTS.md](REQUIREMENTS.md) | What the player must do: features (F-, R-, …), priorities (P0–P2), constraints, decisions | deciding whether something is in scope |
| [MILESTONES.md](MILESTONES.md) | Roadmap M0–M10 to 1.0, exit criteria, post-1.0 backlog | planning work or a release |
| [M1_BACKLOG.md](M1_BACKLOG.md) | Current milestone: tasks, open format questions with status and sources, resolved questions, fixtures needed, the real-game check | picking the next task or fixture |
| [COMMITS_AND_VERSIONING.md](COMMITS_AND_VERSIONING.md) | Conventional Commits, scopes, SemVer per milestone, Android `versionCode`, signing and release steps | committing, tagging or releasing |
| [formats/](formats/README.md) | Reverse-engineered file formats and event commands, with verification status; vetted community references | reading or writing a parser |

Related elsewhere:

- [tests/fixtures/README.md](../tests/fixtures/README.md): the test games, their tiers and how to
  make a new one.
- [crates/README.md](../crates/README.md): the Rust crates and their dependency rules.
- [android/README.md](../android/README.md): the Android project.
- [CHANGELOG.md](../CHANGELOG.md): user-visible changes.

The backlog is per milestone: when M1 is done, what remains moves into the next milestone's
backlog or `MILESTONES.md`.
