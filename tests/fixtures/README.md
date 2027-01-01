# Test fixtures

Test data for parsers, the archive reader and the interpreter. Every committed byte must be
something this project is allowed to redistribute: see the tiers below.

## Fixtures

All authored fixtures so far were made in WOLF RPG Editor 2.2961 (Japanese original) without the
base system. Each one copies the previous fixture's data and adds one feature area, so later
fixtures also contain the earlier content. Read a fixture's `NOTES.md` before changing a test
that uses it: it holds the settings as entered in the editor, the values on disk, what the
fixture established and the questions it raised.

| Fixture | Based on | What it covers | Extras | Used by | Docs |
|---|---|---|---|---|---|
| `m0-hello` | new project | smallest bootable game: one 20×15 map, one autorun event with a message (101) and erase event (173), generated tileset and system graphics, 11 empty common event slots | `archived/Data.wolf` (packed, standard edition), `reference.png` (PC runtime screenshot) | `wolf-formats` (`tests/m0_hello.rs`, `tests/common_events.rs`, unit tests), `wolf-text`, `wolf-cli commands` | [NOTES](m0-hello/NOTES.md), [PROVENANCE](m0-hello/PROVENANCE.md) |
| `m1-routes` | `m0-hello` | event pages: tile graphics, custom move routes, the move event command (201) with its route, set variable (121), a two-page event with a page condition | | `wolf-formats` (`tests/m1_routes.rs`), `wolf-cli commands` | [NOTES](m1-routes/NOTES.md), [PROVENANCE](m1-routes/PROVENANCE.md) |
| `m1-database` | `m1-routes` | user DB (`items`, `shops`, `plain`) and variable DB (`party`) with values, field special settings (choices, file load, DB reference), defaults, data-ID settings | | `wolf-formats` (`tests/m1_database.rs`, unit tests) | [NOTES](m1-database/NOTES.md), [PROVENANCE](m1-database/PROVENANCE.md) |
| `m1-common-events` | `m1-database` | common events with arguments (choice list, DB reference, defaults), start conditions, list colors, memo, return value, named self variables; a map event calling one by name (300) and by number (210) | | `wolf-formats` (`tests/common_events.rs`) | [NOTES](m1-common-events/NOTES.md), [PROVENANCE](m1-common-events/PROVENANCE.md) |
| `m1-commands-vars` | `m1-common-events` | six map events: set variable (every operator, self, system and "variable in variable" targets), set string (122), set variable+ (124), number and string conditions (111, 112) with every comparison, choices (102), DB management (250); branch commands 401, 420, 421, 499 | | `wolf-formats` (`tests/m1_commands_vars.rs`) | [NOTES](m1-commands-vars/NOTES.md), [PROVENANCE](m1-commands-vars/PROVENANCE.md) |
| `m1-database-2` | `m1-commands-vars` | user DB types `refs` (DB references to the system DB, common events and `items` with the "-1 to -3" options; file load with "skip folder name" ticked) and three data-ID settings (same as previous, user DB type, system DB type); DB management reading the system DB | | `wolf-formats` (`tests/m1_database_2.rs`) | [NOTES](m1-database-2/NOTES.md), [PROVENANCE](m1-database-2/PROVENANCE.md) |
| `m1-commands-flow` | `m1-database-2` | eight map events: loops (170, 171, 176, 179, 498), labels (212, 213), wait (180, 202), comment, debug text, checkpoint (103, 106, 107, 99), erase event on itself and another event (173), exit event (172), reserve common event (211), return to title and end game (174, 175) | | `wolf-formats` (`tests/m1_commands_flow.rs`) | [NOTES](m1-commands-flow/NOTES.md), [PROVENANCE](m1-commands-flow/PROVENANCE.md) |
| `m1-commands-media` | `m1-commands-flow` | seven map events: transfer (130), sound (140), pictures (150), screen color, flash, shake, zoom (151, 280, 290), transitions (160–162), party graphic (270), key input and input control (123, 126); the media set (`--media`: picture, white-ball character, SE, BGM) | | `wolf-formats` (`tests/m1_commands_media.rs`) | [NOTES](m1-commands-media/NOTES.md), [PROVENANCE](m1-commands-media/PROVENANCE.md) |
| `m1-maptree` | `m1-commands-media` | five maps of different sizes on two levels (`MapTree.dat`, `MapTreeOpenStatus.dat`), sibling order changed with "move up", map settings in system DB type 0 with a map BGM, transfer to another map and back | | `wolf-formats` (`tests/m1_maptree.rs`), `wolf-cli` (dump) | [NOTES](m1-maptree/NOTES.md), [PROVENANCE](m1-maptree/PROVENANCE.md) |
| `m1-tileset` | `m1-maptree` | tileset 0 with three autotiles (`--tileset`), tag numbers and tile settings (impassable, one direction, above hero, counter); a second tileset used by `tree_b`; autotile shapes (single cell, lines, square, ring, two slots side by side, animated) and base tiles on the upper layers painted on `root2` | | `wolf-formats` (`tests/m1_tileset.rs`), `wolf-cli` (dump) | [NOTES](m1-tileset/NOTES.md), [PROVENANCE](m1-tileset/PROVENANCE.md) |

`tools/` holds [`generate_assets.py`](tools/generate_assets.py), which writes the placeholder
tileset and system graphics every fixture uses (see [tools/README.md](tools/README.md)).

Planned fixtures (`m1-commands-save`,
`m1-gamedat`, edition-specific text fixtures, a 3.x sample) and the questions
they should answer are listed in
[docs/M1_BACKLOG.md](../../docs/M1_BACKLOG.md#fixtures-needed).

### Running the tests

```sh
cargo test --workspace                       # all authored fixtures; no setup needed
cargo run -p wolf-cli -- dump tests/fixtures/m1-commands-vars/Data/MapData/Map000.mps
cargo run -p wolf-cli -- commands tests/fixtures/m1-commands-vars
```

Tests on local data (the editor's sample game, a purchased game) run only when their
environment variable is set; see [Local](#local).

### Adding a fixture

Follow the [checklist](#checklist-for-a-new-authored-fixture), add a row to the table above, and
link the fixture's `NOTES.md` and `PROVENANCE.md` from the backlog sections it informs.

## Tiers

| Tier | What | In repo | Runs in CI |
|---|---|---|---|
| **Synthetic** | Byte sequences built in test code (parser edge cases, fuzz seeds) | yes, as code | yes |
| **Authored** | Small games made in WOLF RPG Editor 2.x containing only our own content | yes, here | yes |
| **Local** | Real games, the editor's bundled base data and assets | **never** | no: skipped when absent |

Prefer the lowest tier that can test the behavior: synthetic over authored, authored over local.

### Synthetic

Built with helpers in the crate's tests; no files needed. Use for every format edge case that does
not need the editor to prove it (truncated input, bad counts, unknown command codes, encodings).

### Authored

Made by the project in the editor, committed under `tests/fixtures/<name>/`.

- **Only our content.** Delete the editor's default common events, database entries, graphics and
  sounds that a new project copies in. Use images and sounds we made, or ones under CC0.
- **Never** commit `Game.exe`, the editor, runtime DLLs or anything else shipped with the editor.
- **Minimal.** One feature area per fixture; nothing the tests do not use.
- **Provenance required.** Every fixture has a `PROVENANCE.md` (template:
  [PROVENANCE.template.md](PROVENANCE.template.md)). No provenance entry for a file, no commit.

### Local

For behavior that cannot be tested without third-party data, e.g. the default battle and menu
systems (REQUIREMENTS R-9) or real-game compatibility runs (M10).

- Lives only in ignored folders: `/games/`, `/local-games/`, `/tools/wolf-editor/`.
- Tests find it through environment variables (convention: `WOLF_LOCAL_<WHAT>`, e.g.
  `WOLF_LOCAL_SAMPLE_DATA=/path/to/Data` for the editor's sample game (used by
  `crates/wolf-formats/tests/local_sample_game.rs`), `WOLF_LOCAL_BASE_DATA=/path/to/Data`, `WOLF_LOCAL_GAME_DIR=/path/to/game` for a purchased
  game, see [docs/M1_BACKLOG.md](../../docs/M1_BACKLOG.md#real-game-check)) and **skip with a
  message** when unset, so fresh clones
  and CI still pass.
- Never copy local data, excerpts of it, or snapshots generated from it into the repo.
  Snapshot tests on local data keep their snapshots outside the repo too.

## Layout of an authored fixture

```
tests/fixtures/<name>/
  PROVENANCE.md      where every file came from (required)
  NOTES.md           editor version, what the fixture contains, values tests assert
  Data/              unpacked game data as the editor saves it
  archived/          the same game packed by the editor into .wolf archives
  reference.png      optional: screenshot from the PC runtime, for visual comparison
```

Names are short and feature-based: `m0-hello`, `var-ops`, `picture-blend`, `save-basic`.

## Checklist for a new authored fixture

1. Record the exact editor version (Help → version info).
2. Start a new project, then remove all default common events, database entries and bundled assets
   the tests do not need.
3. Build only the content the tests need, with our own or CC0 assets.
4. Save `Data/`, then make the packed distribution data into `archived/`.
5. Write `NOTES.md` with the values tests assert (map size, event positions, texts, variables),
   what the fixture established, and "Raised here": one linked line per question it raised.
   The questions themselves go in [docs/M1_BACKLOG.md](../../docs/M1_BACKLOG.md#open-questions)
   (extend an existing bullet rather than adding a duplicate). Link the fixture's `NOTES.md` and
   `PROVENANCE.md` from the backlog sections it informs.
6. Write `PROVENANCE.md` covering every file.
7. Check that `Game.exe` and other editor files did not sneak into the folder.
