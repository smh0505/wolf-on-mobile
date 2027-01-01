# Changelog

All notable changes to this project are documented here.
Format: [Keep a Changelog](https://keepachangelog.com/en/1.1.0/).
Versioning: [Semantic Versioning](https://semver.org/) — see
[docs/COMMITS_AND_VERSIONING.md](docs/COMMITS_AND_VERSIONING.md).

## [Unreleased]

### Added
- Developer tool `wolf-cli`: `dump` prints a map, database, common event, map tree or tileset
  file as JSON, `commands` lists how often each event command is used in a game's maps and common
  events.
- Text decoding for games made with the Korean and English editors (not yet verified).

## [0.1.0] - 2026-12-28

Milestone M0 (skeleton). Not released.

### Added
- Project requirements, milestones, and contribution rules.
- Android app skeleton: launcher screen and engine host screen (no games playable yet).
- GPU rendering on desktop and Android (currently a solid test color).
- Back button leaves the engine screen.
