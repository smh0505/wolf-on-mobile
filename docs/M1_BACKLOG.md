# M1 backlog

Working list for milestone M1 (data formats). Update it as items close; when M1 is done, fold
what remains into [MILESTONES.md](MILESTONES.md) or later milestones.

Community references for these formats: [formats/references.md](formats/references.md).

## Status

- Done and pushed: map parser (`.mps`), Shift-JIS / CP949 / Windows-1252 decoding,
  `wolf-cli dump` and `commands`, fixtures `m0-hello` and `m1-routes`.
- Done: database parser (`.project` / `.dat`) with `wolf-cli dump` support and
  [formats/database.md](formats/database.md); fixtures `m1-database` and `m1-database-2`.
- Done: common event parser (`CommonEvent.dat`) with `wolf-cli dump` and `commands` support and
  [formats/common-event.md](formats/common-event.md); fixture `m1-common-events` verifies the
  meanings (arguments, start conditions, colors, return value) and call codes 210 and 300.
- Done: map tree parser (`MapTree.dat`, `MapTreeOpenStatus.dat`) with `wolf-cli dump` support
  and [formats/maptree.md](formats/maptree.md); fixture `m1-maptree`.
- Done: tileset parser (`TileSetData.dat`) with `wolf-cli dump` support and
  [formats/tileset.md](formats/tileset.md); autotile tile values decoded (`Tile`); fixture
  `m1-tileset`.
- Event commands named for every code in the sample game except save and load (220–222);
  fixtures `m1-commands-vars`, `m1-commands-flow`, `m1-commands-media`.

## Tasks

1. Parsers for the remaining files, each with a format doc:
   - `Game.dat`: title, fonts, settings. Most of the file is scrambled and re-scrambled on every
     save; needs its own investigation (see open questions).
2. Typed command model: an enum with `Command::Unknown { code, ints, strings }` as fallback;
   names and argument layouts for the 3 sample-game codes still shown as `?` (save and load,
   220–222).
3. 3.x detection: recognise data written by 3.x and return a clear "unsupported version" error.
   Done for `CommonEvent.dat` (version marker at offset 6: `00` 2.x, `55` 3.x per the reference);
   to do for maps, databases and the remaining files.
4. `wolf-cli`:
   - `dump` for every file type;
   - report `Unknown` codes once the typed model exists.
5. Tests:
   - snapshot tests for each file type;
   - fuzz targets for each parser (`cargo fuzz`, nightly);
   - extend the local sample-game test to all files.
6. M1 exit check: `wolf-cli` parses every file of the sample game, with zero `Unknown` commands
   except a documented deferred list.
7. Housekeeping (local only):
   - delete the `pre-sign-backup` branch and editor crash dumps (SHA-1 backups deleted
     2026-12-31);
   - optionally, an allowed-signers file so `git log` checks signatures locally.

## Deferred ideas

Written down so they are not lost; not scheduled. Pick one up when its trigger happens.

- **Fixture checker** (trigger: fixtures multiply, other people add fixtures, or a provenance
  slip happens). A CI test that walks `tests/fixtures/` and fails when a file has no row in its
  `PROVENANCE.md`, a row names a missing file, a forbidden file is present (`Game.exe`, DLLs,
  `AutoBackup*`, `Log.txt`), or a fixture lacks `NOTES.md` or its row in
  `tests/fixtures/README.md`. It automates checklist steps, not origin: whether content is ours
  still needs a person.
- **More under `tests/`** (trigger: the milestone that needs it). `archived/` builds for the
  `m1-*` fixtures (M2 archive reader); `tests/saves/` with `SaveXX.sav` written by the PC
  runtime from our fixtures (save compatibility); `tests/replays/` with input scripts and
  expected VM state for headless playthroughs (M4/M5); `tests/frames/` with expected frames from
  our renderer (M3). Fuzz targets and seeds go in a root `fuzz/` folder (task 5).

## Open questions

This is the only list of open format questions. Format docs mark unknown fields in their tables
and link each such row here; fixture `NOTES.md` files list the questions they raised under
"Raised here", one line each with a link here. Do not copy a question's status or sub-bullets anywhere else.

How questions are tracked:

- Each question is one bullet with a status tag: **open** (nothing known), **partial** (some of
  it verified), **reference** (answered only by a community reference, see
  [formats/references.md](formats/references.md); still needs a fixture).
- Format docs (`docs/formats/*.md`) have no open-questions section: a table row whose status is
  not "verified" links to its section here, and each doc's sources part names that section.
- One bullet per question: before adding one, search this list and extend the existing bullet
  instead.
- Sub-bullets record what is known so far, newest last, each with its source:
  - `Verified (<fixture>):` checked in one of our fixtures;
  - `Reference (<project>):` from a community reference, not yet verified;
  - `Seen (<fixture> / sample / local game):` observed values that do not settle it;
  - a fixture name in `Verified` or `Seen` links to its `NOTES.md`, a project in `Reference` to
    [formats/references.md](formats/references.md); "sample" and "local game" stay plain (never
    committed);
  - `Next:` the fixture or check that would close it.
- Each section links the `NOTES.md` and `PROVENANCE.md` of the fixtures it draws on.
- When a question is solved (verified in a fixture):
  1. the answer goes into the format doc (`docs/formats/*.md`) with status "verified" and the
     fixture name, in the same change as the parser or test;
  2. the fixture's `NOTES.md` lists it under "What this fixture established", and the fixture
     that raised it marks its "Raised here" line as resolved;
  3. the bullet moves from here to [Resolved](#resolved) as one line with a link to the doc.

### Maps ([formats/mps.md](formats/mps.md))

Fixtures: m0-hello ([NOTES](../tests/fixtures/m0-hello/NOTES.md), [PROVENANCE](../tests/fixtures/m0-hello/PROVENANCE.md)) · m1-routes ([NOTES](../tests/fixtures/m1-routes/NOTES.md), [PROVENANCE](../tests/fixtures/m1-routes/PROVENANCE.md)) · m1-common-events ([NOTES](../tests/fixtures/m1-common-events/NOTES.md), [PROVENANCE](../tests/fixtures/m1-common-events/PROVENANCE.md)) · m1-commands-vars ([NOTES](../tests/fixtures/m1-commands-vars/NOTES.md), [PROVENANCE](../tests/fixtures/m1-commands-vars/PROVENANCE.md))

- **reference** Header bytes `64 00 00 00 65`, the header string `なし`, and what 3.x writes.
  - Reference ([djytw](formats/references.md#format-descriptions-and-parser-libraries)): `64 00 00 00`
    constant; `65` = 2.x map, `66` = 3.x map; the byte after `WOLFM\0` is `00` in 2.x,
    `55` in 3.x; `なし` is the map's title field.
  - Next: a 3.x map (needs the 3.x editor).
- **reference** Page graphic direction and frame bytes.
  - Reference ([djytw](formats/references.md#format-descriptions-and-parser-libraries)): the row
    and column of the graphic.
  - Next: m1-routes follow-up with a charachip graphic facing another direction.
- **partial** Page condition operators other than ≥.
  - Verified ([m1-routes](../tests/fixtures/m1-routes/NOTES.md)): `0x20` unused, `0x11` = ≥
    enabled.
  - Verified ([m1-commands-vars](../tests/fixtures/m1-commands-vars/NOTES.md)): operator codes
    `0`–`6` in condition commands; pages use them in the high nibble (reference: djytw).
  - Next: a page condition with another operator.
- **reference** Constant route bytes `03 03 03 00 03` in the move command.
  - Seen ([m1-routes](../tests/fixtures/m1-routes/NOTES.md)): the same in every move command.
  - Reference ([WodiLib](formats/references.md#format-descriptions-and-parser-libraries)): a
    constant header.
- **reference** Unknown event and page fields: the event byte after its signature, event
  `unknown1` (after the page count), page `unknown2` (after the command list).
  - Seen (all fixtures): always `00`, `0` and `3`.
  - Reference ([djytw](formats/references.md#format-descriptions-and-parser-libraries)):
    constants (separator `0`, `3`).
- **reference** Page fields known only from a reference: blend, options bits, shadow graphic,
  range extension X and Y.
  - Seen (all fixtures): blend `0`, options `0x23` (editor default) or `0x03`, the others `0`.
  - Reference
    ([wolfrpg-map-parser](formats/references.md#format-descriptions-and-parser-libraries),
    [djytw](formats/references.md#format-descriptions-and-parser-libraries)): blend 0 normal, 1
    add, 2 multiply, 3 subtract; options 0x01 idle animation, 0x02 move animation, 0x04 fixed
    direction, 0x08 slip through, 0x10 above hero, 0x20 square hit box, 0x40 half step up.
  - Next: m1-routes follow-up with those settings changed.

### Common events ([formats/common-event.md](formats/common-event.md))

Fixtures: m1-common-events ([NOTES](../tests/fixtures/m1-common-events/NOTES.md), [PROVENANCE](../tests/fixtures/m1-common-events/PROVENANCE.md))

- **reference** Start condition `1` (auto-run), colors 3, 5, 6 and condition operators other
  than `1` / `2`, not yet saved in a fixture.
  - Seen ([m1-common-events](../tests/fixtures/m1-common-events/NOTES.md)): the editor's lists,
    in order (stated by the author).
  - Reference ([djytw](formats/references.md#format-descriptions-and-parser-libraries),
    [WodiLib](formats/references.md#format-descriptions-and-parser-libraries)): same codes.
  - Next: a later fixture that saves them.
- **partial** DB-reference codes `0` (system DB), `2` (variable DB), `3` (common event) for
  arguments.
  - Verified ([m1-common-events](../tests/fixtures/m1-common-events/NOTES.md)): `1` = user DB,
    third value `1` = "-1 to -3" options.
  - Reference ([WodiLib](formats/references.md#format-descriptions-and-parser-libraries)):
    arguments use the same codes as database fields.
  - Verified ([m1-database-2](../tests/fixtures/m1-database-2/NOTES.md)): `0`, `1`, `2`, `3` on
    database fields.
  - Next: an argument referencing the system DB or common events.
- **open** The description and footer strings.
  - Seen ([m1-common-events](../tests/fixtures/m1-common-events/NOTES.md)): always empty; no
    editor box found.

### Commands ([formats/commands.md](formats/commands.md))

Fixtures: m0-hello ([NOTES](../tests/fixtures/m0-hello/NOTES.md), [PROVENANCE](../tests/fixtures/m0-hello/PROVENANCE.md)) · m1-routes ([NOTES](../tests/fixtures/m1-routes/NOTES.md), [PROVENANCE](../tests/fixtures/m1-routes/PROVENANCE.md)) · m1-common-events ([NOTES](../tests/fixtures/m1-common-events/NOTES.md), [PROVENANCE](../tests/fixtures/m1-common-events/PROVENANCE.md)) · m1-commands-vars ([NOTES](../tests/fixtures/m1-commands-vars/NOTES.md), [PROVENANCE](../tests/fixtures/m1-commands-vars/PROVENANCE.md)) · m1-database-2 ([NOTES](../tests/fixtures/m1-database-2/NOTES.md), [PROVENANCE](../tests/fixtures/m1-database-2/PROVENANCE.md)) · m1-commands-flow ([NOTES](../tests/fixtures/m1-commands-flow/NOTES.md), [PROVENANCE](../tests/fixtures/m1-commands-flow/PROVENANCE.md)) · m1-commands-media ([NOTES](../tests/fixtures/m1-commands-media/NOTES.md), [PROVENANCE](../tests/fixtures/m1-commands-media/PROVENANCE.md)) · m1-maptree ([NOTES](../tests/fixtures/m1-maptree/NOTES.md), [PROVENANCE](../tests/fixtures/m1-maptree/PROVENANCE.md))

- **reference** Names and arguments of the 3 unnamed codes in the sample game: 220, 221, 222.
  - Reference ([WodiLib](formats/references.md#format-descriptions-and-parser-libraries)): 220
    save/load, 221 load variable, 222 save variable.
  - Verified ([m1-commands-flow](../tests/fixtures/m1-commands-flow/NOTES.md)): 99, 103, 106,
    107, 170–176, 179, 180, 202, 211–213, 498 (removed from the list).
  - Verified ([m1-commands-media](../tests/fixtures/m1-commands-media/NOTES.md)): 123, 126, 130,
    140, 150, 151, 160–162, 270, 280, 290 (removed).
  - Next: a save fixture (m1-commands-save).
- **partial** Sound (140) flag bits and the two zero ints after the fade.
  - Verified ([m1-commands-media](../tests/fixtures/m1-commands-media/NOTES.md)): top byte =
    source (`0x02` file, `0x00` system DB list, `0x01` number).
  - Seen ([m1-commands-media](../tests/fixtures/m1-commands-media/NOTES.md)): low byte `0x00`
    BGM, `0x21` SE; byte 1 `0x01` on the system-DB line.
  - Next: BGS, SE by DB, a non-zero value in every field of the dialog.
- **partial** Picture (150) blend and anchor bits in flags byte 1.
  - Seen ([m1-commands-media](../tests/fixtures/m1-commands-media/NOTES.md)): `0x11` with blend
    add, anchor center.
  - Next: pictures with other blend and anchor choices.
- **partial** Shake (280) encoding and the vertical option.
  - Seen ([m1-commands-media](../tests/fixtures/m1-commands-media/NOTES.md)): `0x64` for
    vertical, strength 5, speed 7; fits (speed − 1) << 4 | (strength − 1).
  - Next: a horizontal shake with other strength and speed.
- **partial** Zoom (290) first int, the two zeros, and the other effects of the effect section.
  - Seen ([m1-commands-media](../tests/fixtures/m1-commands-media/NOTES.md)): `2, 32, 0, 0, 10,
    7, 150` for zoom at (10, 7), 150 %, 32 frames; the section's radio buttons are
    picture/character/map, scroll screen, screen color.
  - Next: scroll screen and the other picture/character/map effects.
- **open** Transition settings (160) flag `0x10000`.
  - Seen ([m1-commands-media](../tests/fixtures/m1-commands-media/NOTES.md)): `0x1001B` for type
    7, 27 frames.
- **partial** Key input (123) and input control (126) individual key bits.
  - Verified ([m1-commands-media](../tests/fixtures/m1-commands-media/NOTES.md)): 126 byte 1 =
    dropdown position, `0x01` confirm key.
  - Seen ([m1-commands-media](../tests/fixtures/m1-commands-media/NOTES.md)): 123 `0x72` for
    confirm, cancel, sub key and 8 directions.
  - Next: one key type per line.
- **open** Checkpoint (99): its int and whether checkpoints are numbered.
  - Seen ([m1-commands-flow](../tests/fixtures/m1-commands-flow/NOTES.md)): three checkpoints,
    each `99 0`; the command opens no dialog. Any numbering the editor shows is not stored.
  - Next: a checkpoint in the sample game with another value, or the editor's display.
- **open** Erase event (173) fade time from a variable.
  - Seen ([m1-commands-flow](../tests/fixtures/m1-commands-flow/NOTES.md)): fade `20` stored
    as `20`; the author suspects the field accepts a variable.
  - Next: a later fixture entering a variable (e.g. `2000000`) as the fade.
- **open** Reserve common event (211): the second int.
  - Seen ([m1-commands-flow](../tests/fixtures/m1-commands-flow/NOTES.md)): `0`; the editor
    greys out the argument fields, so it is not an argument count that can change.
  - Next: a reserve by variable or of another common event, if the dialog allows.
- **partial** Call arguments of 210/300.
  - Verified ([m1-common-events](../tests/fixtures/m1-common-events/NOTES.md)): byte 0 `0x13` =
    3 integer + 1 string argument; the integer arguments follow; `2000001` = return destination.
  - Reference ([WodiLib](formats/references.md#format-descriptions-and-parser-libraries)): byte
    0 = string count << 4 | integer count; byte 1 bit `0x10 << n` = string argument `n` is
    literal text (in the strings), else a string-variable reference in the ints (`0` when
    literal: the unexplained `0`); byte 3 `1` = return value stored. Fits m1-common-events
    exactly.
  - Next: a call passing a string variable instead of text, and one without a return value.
- **partial** Variable-reference ranges not yet used in a fixture.
  - Verified: `2000000+n` normal variable ([m1-routes](../tests/fixtures/m1-routes/NOTES.md));
    `1600000+n` common self variable and `500000+n` common event as the 210 target
    ([m1-common-events](../tests/fixtures/m1-common-events/NOTES.md)); `1100000+n` this event's
    self variable, `3000000+n` string variable, `9000000+n` system variable, `2000000 + 100000·k
    + n` spare variable set `k`
    ([m1-commands-vars](../tests/fixtures/m1-commands-vars/NOTES.md)).
  - Reference ([WodiLib](formats/references.md#format-descriptions-and-parser-libraries)):
    `1000000 + 10·event + n` map event self variable; `8000000+n` random 0..n; `9100000+` event
    info, `9180000+` hero info, `9180010+` party member info, `9190000+` this event's info;
    `9900000+n` system string; `15000000+` another common event's self variable; `1000000000+`
    user DB, `1100000000+` variable DB, `1300000000+` system DB (type, data and field in the
    digits).
  - Next: a follow-up referencing another event's self variable, a DB cell and system strings.
- **reference** Set variable (121) flags beyond the operators and the target's "variable in
  variable".
  - Verified ([m1-commands-vars](../tests/fixtures/m1-commands-vars/NOTES.md)): assignment and
    calculation operators, target flag `0x10`.
  - Reference ([WodiLib](formats/references.md#format-descriptions-and-parser-libraries)):
    `0x01` round million, `0x02` real-number calc, `0x04`/`0x08` constant operands,
    `0x20`/`0x40` "variable in variable" on the operands, byte 2 `0x01` range.
  - Next: a follow-up with those checkboxes ticked.
- **open** Why set variable stores angle as `0xF9` (high nibble F instead of a calculation
  operator).
  - Seen ([m1-commands-vars](../tests/fixtures/m1-commands-vars/NOTES.md)): only angle has it;
    it takes slope X and Y as its operands.
- **reference** Set string (122) sources and operators beyond text / string variable / number
  and `=` / `+=`.
  - Reference ([WodiLib](formats/references.md#format-descriptions-and-parser-libraries)):
    operators `2` copy first line … `0xB` cut after.
  - Next: follow-ups as needed by the sample game's usage.
- **reference** Choice (102) cancel settings other than `0` (own branch) and `3` (choice 2).
  - Reference ([WodiLib](formats/references.md#format-descriptions-and-parser-libraries)): `1`
    cannot cancel, `n + 1` = same as choice `n`.
  - Next: follow-ups as needed by the sample game's usage.
- **partial** DB management (250) flag bits other than the DB, direction and name bits.
  - Verified ([m1-commands-vars](../tests/fixtures/m1-commands-vars/NOTES.md)): DB codes `0`
    variable, `2` user; `0x10` DB → variable; names `0x01`/`0x02`/`0x04`.
  - Verified ([m1-database-2](../tests/fixtures/m1-database-2/NOTES.md)): DB code `1` = system
    DB.
  - Next: follow-ups as needed by the sample game's usage.

### Databases ([formats/database.md](formats/database.md))

Fixtures: m1-database ([NOTES](../tests/fixtures/m1-database/NOTES.md), [PROVENANCE](../tests/fixtures/m1-database/PROVENANCE.md)) · m1-database-2 ([NOTES](../tests/fixtures/m1-database-2/NOTES.md), [PROVENANCE](../tests/fixtures/m1-database-2/PROVENANCE.md))

- **reference** Each field's 5-byte record (always `01 00 00 00 00`).
  - Reference ([WodiLib](formats/references.md#format-descriptions-and-parser-libraries)): the
    field memo (項目メモ), a string; empty in our fixtures.
  - Seen ([m1-database-2](../tests/fixtures/m1-database-2/NOTES.md)): still constant; the author
    found no per-field memo box in the 2.2961 editor (the memo went into the type memo).
  - Next: another editor version, or a sample-game record that differs.
- **reference** Data-ID setting `30000 + t`.
  - Seen (sample): `30000`.
  - Reference ([WodiLib](formats/references.md#format-descriptions-and-parser-libraries)):
    variable DB type `t`.
  - Next: a fixture syncing a type with the variable DB.
- **open** Each table's `-2`; the version byte `C1` in 3.x.
  - Next: a 3.x database.

### `Game.dat`

Fixtures: m0-hello ([NOTES](../tests/fixtures/m0-hello/NOTES.md), [PROVENANCE](../tests/fixtures/m0-hello/PROVENANCE.md)) · m1-routes ([NOTES](../tests/fixtures/m1-routes/NOTES.md), [PROVENANCE](../tests/fixtures/m1-routes/PROVENANCE.md)) · m1-database-2 ([NOTES](../tests/fixtures/m1-database-2/NOTES.md), [PROVENANCE](../tests/fixtures/m1-database-2/PROVENANCE.md)) · m1-commands-media ([NOTES](../tests/fixtures/m1-commands-media/NOTES.md), [PROVENANCE](../tests/fixtures/m1-commands-media/PROVENANCE.md))

- **open** The scrambled region: plain obfuscation (allowed to decode) or tied to Pro protection
  (forbidden by hard rule 5)?
  - Seen ([m1-database-2](../tests/fixtures/m1-database-2/NOTES.md)): changing only the title
    rewrote most bytes after it; one `u32` after the title holds the file size minus 1.
- **open** Character settings in `Game.dat`: movement directions, image type, animation frames,
  shadow, default step, default hit box.
  - Seen ([m1-commands-media](../tests/fixtures/m1-commands-media/NOTES.md)): the new-project
    defaults are 8 directions, 8-direction image type, 3 frames, shadow on, step 0.5 tiles, hit
    box 1 tile; the 8-direction image type cuts images into 6 × 4 cells
    ([formats/charachip.md](formats/charachip.md)).
  - Next: m1-gamedat with each setting changed.
- **open** The string after `0000-0000` that changes when packing (`WLFRPrO!…`).
  - Seen ([m0-hello](../tests/fixtures/m0-hello/NOTES.md)): 10 bytes before packing, 31 bytes
    after.

### Map tree ([formats/maptree.md](formats/maptree.md))

Fixtures: m1-maptree ([NOTES](../tests/fixtures/m1-maptree/NOTES.md), [PROVENANCE](../tests/fixtures/m1-maptree/PROVENANCE.md))

- **partial** `MapTreeOpenStatus.dat`: whether the flags follow map numbers or tree order, and
  what the count follows.
  - Verified ([m1-maptree](../tests/fixtures/m1-maptree/NOTES.md)): `1` = expanded; `1 0 0 0 0`
    with Map000 expanded and `tree_a` collapsed (fits both orders).
  - Seen ([m0-hello](../tests/fixtures/m0-hello/NOTES.md)): count 2 with one map, whose map
    settings have a second, empty row; sample: count = number of maps.
  - Next: a tree where a map with children sits at a different place in map order and tree
    order, expanded.
- **partial** Map settings (system DB type 0): BGM `-1` / `-3`, BGS, loop codes, distant view
  `-2`.
  - Verified ([m1-maptree](../tests/fixtures/m1-maptree/NOTES.md)): BGM number = BGM list row
    (`0`), `-1` = none.
  - Seen ([m1-maptree](../tests/fixtures/m1-maptree/NOTES.md)): BGS `-1`, loop `0`, distant view
    `-2` on every map; the field names say `-3` = use the file name field.
  - Next: m1-gamedat or a map-settings follow-up with BGS, loop and distant view set.

### Tilesets ([formats/tileset.md](formats/tileset.md))

Fixtures: m1-tileset ([NOTES](../tests/fixtures/m1-tileset/NOTES.md), [PROVENANCE](../tests/fixtures/m1-tileset/PROVENANCE.md))

- **partial** Tile settings bits: which of `0x01`, `0x04`, `0x08` is which direction, and
  `0x20`, `0x100`, `0x200`.
  - Verified ([m1-tileset](../tests/fixtures/m1-tileset/NOTES.md)): `0x0F` impassable, `0x02`
    blocked from the left, `0x10` above the hero, `0x80` counter.
  - Seen (sample game, local): bits `0x01`–`0x08`, `0x10`, `0x20`, `0x80`, `0x100`, `0x200`.
  - Next: a tileset follow-up with the other three directions blocked one per tile and every
    other setting in the tile settings panel tried once.
- **partial** Autotile animation: frame count and speed, and the wider images.
  - Verified ([m1-tileset](../tests/fixtures/m1-tileset/NOTES.md)): a 48 × 80 image is accepted
    in a slot; the map value does not depend on the width.
  - Seen (sample game, local): autotile images 16, 32, 64 and 96 px wide.
  - Next: a test-play recording of `[A]fixture_auto_anim.png` (which frame follows which, how
    many frames per step).
- **open** Corner digits in empty cells (slot 0) next to painted autotiles, e.g. `104141`.
  - Seen ([m1-tileset](../tests/fixtures/m1-tileset/NOTES.md)): on every layer around painted
    autotiles; nothing visible in the editor.
  - Next: check in the M3 renderer against a PC runtime screenshot that they draw nothing.

### Archives (`.wolf`)

Fixtures: m0-hello ([NOTES](../tests/fixtures/m0-hello/NOTES.md), [PROVENANCE](../tests/fixtures/m0-hello/PROVENANCE.md))

- **open** Contents of `archived/Data.wolf` (DXLib archive header, version 8).
  - Next: the M2 archive reader lists it; expected to hold only the files in `Data/`.

### Runtime behavior

Fixtures: m0-hello ([NOTES](../tests/fixtures/m0-hello/NOTES.md), [PROVENANCE](../tests/fixtures/m0-hello/PROVENANCE.md))

- **partial** Which `.project` files the runtime requires.
  - Verified ([m0-hello](../tests/fixtures/m0-hello/NOTES.md)): `SysDatabase.project` is
    required.
  - Next: start the PC runtime without `DataBase.project` and `CDataBase.project`.
- **partial** `Text_Pause` frame count.
  - Verified ([m0-hello](../tests/fixtures/m0-hello/NOTES.md)): frames are 15 px high.
  - Seen ([m0-hello](../tests/fixtures/m0-hello/NOTES.md)): 6 frames inferred from the 90 px
    image.

### Encodings

Fixtures: m0-hello ([NOTES](../tests/fixtures/m0-hello/NOTES.md), [PROVENANCE](../tests/fixtures/m0-hello/PROVENANCE.md))

- **open** Korean edition = CP949, English edition = Windows-1252.
  - Next: m1-hello-ko / m1-hello-en (needs those editor editions).

## Resolved

One line per question: answer, fixture, doc.

- Common-event start conditions, colors, argument slots and special settings, memo, return
  value — m1-common-events — [formats/common-event.md](formats/common-event.md).
- Call common event codes 210 (by number, `500000 + id`) and 300 (by name) — m1-common-events —
  [formats/commands.md](formats/commands.md).
- Set variable (121) operators, number and string conditions (111, 112) with the full
  comparison tables, branches (401, 420, 421, 499), choices (102), set string (122), set
  variable+ (124), DB management (250) — m1-commands-vars —
  [formats/commands.md](formats/commands.md).
- Move-command route flags (`0x04` wait, `0x01` repeat, `0x02` skip) — m1-routes, settings
  confirmed in m1-commands-vars — [formats/mps.md](formats/mps.md).
- Database field special settings, defaults, data-ID settings `0`/`1`/`20000 + t`, row names
  from the first string field — m1-database — [formats/database.md](formats/database.md).
- DB-reference codes (`0` system, `1` user, `2` variable, `3` common event) and the "-1 to -3"
  options value; file load `1` with "skip folder name" ticked; data-ID settings `2` and
  `10000 + t`; DB management (250) DB code `1` = system DB — m1-database-2 —
  [formats/database.md](formats/database.md), [formats/commands.md](formats/commands.md).
- DB management (250) did not offer V7 as a destination because the normal-variable name list
  (system DB type 14) had only V0–V6; adding names makes more variables available —
  m1-database-2 — [formats/database.md](formats/database.md).
- Flow commands 99, 103, 106, 107, 170–176, 179, 180, 202, 211–213, 498, and erase event (173):
  target `-2` = this event, otherwise the map event ID, then the fade frames — m1-commands-flow
  — [formats/commands.md](formats/commands.md).
- Map tree layout (parent, map pairs; sibling order), folder flags, map numbers = system DB
  type 0 rows, map BGM as a BGM-list row, transfer (130) map field — m1-maptree —
  [formats/maptree.md](formats/maptree.md), [formats/commands.md](formats/commands.md).
- Tileset file layout (files, tags, settings, tile order), autotile tile values (slot and
  four corner blocks), autotile image blocks — m1-tileset —
  [formats/tileset.md](formats/tileset.md), [formats/mps.md](formats/mps.md#tile-values).
- Media and input commands 123, 126, 130, 140, 150, 151, 160–162, 270, 280, 290 (names and
  argument layouts); character image cells for the 8-direction type — m1-commands-media —
  [formats/commands.md](formats/commands.md), [formats/charachip.md](formats/charachip.md).

## Real-game check

When the maintainer provides a purchased game, run it through everything implemented so far and
use it to narrow the open questions. A real game finds questions; fixtures answer them (we do not
know which editor settings produced its bytes).

Rules (local tier, see [tests/fixtures/README.md](../tests/fixtures/README.md)):

- Keep it in `/games/` or `/local-games/` (gitignored). Tests read it through
  `WOLF_LOCAL_GAME_DIR` and skip when it is unset.
- Commit nothing from it: no files, excerpts, snapshots or quoted text. Docs may say "seen in a
  local game" with counts or value ranges only.
- `.wolf` archives need the M2 archive reader; until then only an unpacked `Data/` works.
  Pro-protected archives open only with a key the maintainer enters (hard rule 5). 3.x games are
  reported as unsupported (hard rule 8).

Steps:

1. Check the version (2.x vs 3.x) and the text encoding.
2. Parse every file with `wolf-cli dump` (maps, databases, and each parser added later). Each
   error or trailing-bytes warning becomes a bug or an open question.
3. `wolf-cli commands <game>`: list undecoded command codes; use the counts to order fixture work.
4. Gather statistics for the open questions above, e.g. condition operators, variable-reference
   ranges, DB reference codes, data-ID settings, the per-field 5-byte record, unknown map and
   page fields. Record only the counts and ranges in the format docs, marked "local game".
5. Extend the local test (`crates/wolf-formats/tests/local_sample_game.rs` or a sibling) to
   parse the game when `WOLF_LOCAL_GAME_DIR` is set.
6. Later milestones reuse it: M3 map rendering, M4/M5 playthrough, M10 compatibility list
   (title and status only).

## Fixtures needed

| Fixture | Contents | Covers |
|---|---|---|
| ~~m1-database~~ (done: [NOTES](../tests/fixtures/m1-database/NOTES.md), [PROVENANCE](../tests/fixtures/m1-database/PROVENANCE.md)) | User DB `items` (name, price, memo, kind as choice list; 3 rows; a non-zero default); variable DB `party` (2 rows); a type whose data IDs come from `items` | DB values, flag block, field records and arguments, data-ID setting |
| ~~m1-common-events~~ (done: [NOTES](../tests/fixtures/m1-common-events/NOTES.md), [PROVENANCE](../tests/fixtures/m1-common-events/PROVENANCE.md)) | 2–3 common events: one with 2 integer and 1 string argument (names, a choice-list argument, a DB-reference argument with the `-1`..`-3` option, non-zero defaults), a return value, a memo, a list color, a named common self variable, one autorun or parallel with a condition (e.g. variable 0 ≥ 1); called from a map event with arguments | meanings in [formats/common-event.md](formats/common-event.md), call commands (210…) |
| ~~m1-commands-vars~~ (done: [NOTES](../tests/fixtures/m1-commands-vars/NOTES.md), [PROVENANCE](../tests/fixtures/m1-commands-vars/PROVENANCE.md)) | Variable operations (each operator), conditions (number and string, each comparison), choices, self variables, DB read/write | 102, 111, 112, 121–123, condition-operator table, variable-reference scheme |
| ~~m1-database-2~~ (done: [NOTES](../tests/fixtures/m1-database-2/NOTES.md), [PROVENANCE](../tests/fixtures/m1-database-2/PROVENANCE.md)) | User DB type `refs`: DB-reference fields to the system DB, to common events and to `items` with the "-1 to -3" options; a file-load field with "skip folder name on save" ticked; a field memo; types with data-ID settings "same as previous type", sync with variable DB `party`, sync with a system DB type; one DB management command reading the system DB | the remaining database questions, system DB code in 250 |
| ~~m1-commands-flow~~ (done: [NOTES](../tests/fixtures/m1-commands-flow/NOTES.md), [PROVENANCE](../tests/fixtures/m1-commands-flow/PROVENANCE.md)) | Loop, break, labels and jumps, wait, erase event, comments | 170–180 and others, erase event's `-2` |
| ~~m1-commands-media~~ (done: [NOTES](../tests/fixtures/m1-commands-media/NOTES.md), [PROVENANCE](../tests/fixtures/m1-commands-media/PROVENANCE.md)) | Picture show/erase, sound play, transfer, screen effects | 130, 140, 150, 151, 161, 162… (needs a generated picture and sound) |
| m1-commands-save | Save and load commands, load and save variable; a `SaveXX.sav` written by the PC runtime | 220, 221, 222; save file layout (M5) |
| ~~m1-tileset~~ (done: [NOTES](../tests/fixtures/m1-tileset/NOTES.md), [PROVENANCE](../tests/fixtures/m1-tileset/PROVENANCE.md)) | Autotiles plus passability and tag settings, painted on the map | `TileSetData.dat`, autotile values |
| ~~m1-maptree~~ (done: [NOTES](../tests/fixtures/m1-maptree/NOTES.md), [PROVENANCE](../tests/fixtures/m1-maptree/PROVENANCE.md)) | 3 maps with parent and child, folder open state | `MapTree.dat`, `MapTreeOpenStatus.dat` |
| m1-gamedat | Changed game settings: screen mode, fonts, title | `Game.dat` fields, the scrambled region |
| m1-hello-ko / m1-hello-en | m0-hello with Korean or English text | CP949 / Windows-1252 (needs those editor editions) |
| 3.x sample | Any file written by the 3.x editor (authored by us, or local only) | 3.x detection (needs the 3.x editor) |

Next: `m1-gamedat` or `m1-commands-save`.
