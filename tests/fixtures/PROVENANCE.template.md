# Provenance: `<fixture-name>`

Copy this file to `tests/fixtures/<fixture-name>/PROVENANCE.md` and fill it in. Every file in the
fixture must be covered, by its own row or by a folder row. A file without an entry must not be
committed.

## Fixture

| Field | Value |
|---|---|
| Purpose | `<what this fixture tests, e.g. "map parsing and one message">` |
| Editor | WOLF RPG Editor `<exact version, e.g. 2.xx>` |
| Created | `<YYYY-MM-DD>` |
| Author | `<who made it>` |
| Default content removed | `<yes / list what was kept and why>` |

## Files

| Path | Origin | License | Notes |
|---|---|---|---|
| `Data/BasicData/*` | written by the editor from our content | MIT (this project) | default common events and DB entries deleted |
| `Data/MapData/*.mps` | written by the editor from our content | MIT (this project) | |
| `Data/MapChip/<file>.png` | drawn by us | MIT (this project) | |
| `Data/CharaChip/<file>.png` | `<source URL>` | CC0 | |
| `archived/*.wolf` | packed by the editor from `Data/` above | MIT (this project) | |
| `reference.png` | screenshot of the PC runtime running this fixture | MIT (this project) | |

Allowed origins: made by this project, CC0, or another license listed as compatible in
REQUIREMENTS §7 (with a link to the license). Not allowed: assets or data shipped with the editor,
anything from a third-party game, anything with unclear terms.

## Checks

- [ ] No `Game.exe`, editor files or runtime DLLs in the folder
- [ ] No bundled editor graphics, sounds or default base data
- [ ] Every file listed above
