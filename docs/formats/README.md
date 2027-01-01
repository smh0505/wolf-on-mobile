# File formats

One document per WOLF RPG Editor file format, written from our own fixtures and observed behavior
(clean room: no decompiled code, see hard rule 4 in [.claude/CLAUDE.md](../../.claude/CLAUDE.md)).
Each document is updated in the same change as its parser.

| Document | Files | Parser | Verified with |
|---|---|---|---|
| [mps.md](mps.md) | `MapData/*.mps` maps: header, tile layers and tile values, events, pages, move routes | `crates/wolf-formats/src/map.rs`, `route.rs` | m0-hello, m1-routes, m1-tileset; the editor's sample game (local) |
| [database.md](database.md) | `DataBase`, `CDataBase`, `SysDatabase` `.project` / `.dat` | `crates/wolf-formats/src/database.rs` | m1-database; sample game (local) |
| [common-event.md](common-event.md) | `BasicData/CommonEvent.dat` | `crates/wolf-formats/src/common_event.rs` | m0-hello, m1-common-events; sample game (local) |
| [commands.md](commands.md) | Event commands in maps and common events: generic layout, codes, argument layouts, variable references | `crates/wolf-formats/src/command.rs` | m0-hello, m1-routes, m1-common-events, m1-commands-vars, m1-commands-flow, m1-commands-media |
| [maptree.md](maptree.md) | `BasicData/MapTree.dat`, `MapTreeOpenStatus.dat`; the map list in system DB type 0 | `crates/wolf-formats/src/map_tree.rs` | m1-maptree; sample game (local) |
| [tileset.md](tileset.md) | `BasicData/TileSetData.dat`: base and autotile images, tags, tile settings; autotile images | `crates/wolf-formats/src/tileset.rs` | m1-tileset; sample game (local) |
| [charachip.md](charachip.md) | `CharaChip/*.png` character images: how they are cut into frames and directions | none yet (renderer, M3) | m1-commands-media |
| [references.md](references.md) | Community projects we may consult (license checked) and those we must not | — | — |

Not yet documented (planned in [M1_BACKLOG.md](../M1_BACKLOG.md#tasks)): `Game.dat`, `.wolf`
archives.

## Conventions

- All integers are little-endian. A string is a `u32` length that counts the terminating NUL,
  then the bytes, encoded per editor edition (Shift-JIS for the Japanese editor; see
  `crates/wolf-text`).
- Each field carries a status:
  - **verified**: checked in one of our fixtures (named), with the editor settings stated by the
    fixture's author;
  - **sample** / **local game**: seen in the editor's sample game or a purchased game; only
    counts and value ranges are written down, never content;
  - **reference**: taken from a community project in [references.md](references.md), not yet
    checked against our files;
  - **unknown**: not understood yet.
- Write the editor version a fact was verified against (2.2961 so far).
- Open questions live only in the backlog ([M1_BACKLOG.md](../M1_BACKLOG.md#open-questions)),
  with their status and sources. Format docs have no open-questions section: a row whose status is
  not "verified" links to its backlog section, and the sources part names that section. When one
  is solved, its answer goes here.

## Adding a format document

1. Name it after the file (`tileset.md`, `maptree.md`, …) and add a row above.
2. Start with the sources used (fixtures, references) and the parser path.
3. Use one table per structure: size, field, status, notes.
4. Cite any community reference by name in the notes; never copy its code.
