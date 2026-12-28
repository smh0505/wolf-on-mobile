# M1 backlog

Working list for milestone M1 (data formats). Update it as items close; when M1 is done, fold
what remains into [MILESTONES.md](MILESTONES.md) or later milestones.

Community references for these formats: [formats/references.md](formats/references.md).

## Status

- Done and pushed: map parser (`.mps`), Shift-JIS / CP949 / Windows-1252 decoding,
  `wolf-cli dump` and `commands`, fixtures `m0-hello` and `m1-routes`.
- Done, not committed (waiting for `m1-database`): database parser (`.project` / `.dat`), its
  tests, `wolf-cli dump` for databases, `formats/database.md`.

## Tasks

1. Commit the database parser once `m1-database` exists.
2. Parsers for the remaining files, each with a format doc:
   - `CommonEvent.dat`: signature differs from the databases (`…46 43 00 8F` instead of
     `…46 4D 00`); probably reuses the command-list reader.
   - `TileSetData.dat`: tileset images, autotiles, passability, tags.
   - `MapTree.dat` and `MapTreeOpenStatus.dat`: map hierarchy and editor folder state.
   - `Game.dat`: title, fonts, settings. Most of the file is scrambled and re-scrambled on every
     save; needs its own investigation (see open questions).
3. Typed command model: an enum with `Command::Unknown { code, ints, strings }` as fallback;
   names and argument layouts for the 27 sample-game codes still shown as `?`.
4. 3.x detection: recognise data written by 3.x and return a clear "unsupported version" error.
5. `wolf-cli`:
   - `dump` for every file type;
   - `commands` also counts `CommonEvent.dat`;
   - report `Unknown` codes once the typed model exists.
6. Tests:
   - snapshot tests for each file type;
   - fuzz targets for each parser (`cargo fuzz`, nightly);
   - extend the local sample-game test to all files.
7. M1 exit check: `wolf-cli` parses every file of the sample game, with zero `Unknown` commands
   except a documented deferred list.
8. Housekeeping (local only):
   - delete the SHA-1 backups, the `pre-sign-backup` branch and editor crash dumps;
   - optionally, an allowed-signers file so `git log` checks signatures locally.

## Open questions

### Maps ([formats/mps.md](formats/mps.md))

- Meaning of the 5 header bytes `64 00 00 00 65` and the header string `なし`; what 3.x writes.
- Encoding of the page's graphic direction and frame bytes.
- Full condition-operator table (known: `0x20` unused, `0x11` "≥").
- Unknown event byte and fields (event `unknown1`, page `unknown2` = 3).
- Autotile values in the tile layers.
- Move-command route bytes `03 03 03 00 03` and flags `0x06` (they do not match the ticked
  options the way the page's options do).

### Commands ([formats/commands.md](formats/commands.md))

- Names and arguments of the 27 unnamed codes: 102, 103, 111, 112, 122, 123, 130, 140, 150, 151,
  161, 162, 170, 171, 174, 175, 179, 180, 202, 210, 280, 290, 401, 420, 421, 498, 499.
- Meaning of erase event's `-2` (for move event it is the hero).
- Fields of the variable operation in code 121.
- Variable-reference scheme: `2000000+n` is a normal variable; what are `1000000+n`, self
  variables, database references?

### Databases (`formats/database.md`, not yet committed)

- The 100-byte field flag block and each field's 5-byte record (likely field type and display
  settings).
- Meaning of each field's string and int arguments.
- Each table's `-2` and data-ID setting values (0, 1, 2, 20002–20004, 30000).
- Version byte `C1` in 3.x.

### `Game.dat`

- The scrambled region: plain obfuscation (allowed to decode) or tied to Pro protection
  (forbidden by hard rule 5)?
- The string after `0000-0000` that changes when packing (`WLFRPrO!…`).

### Runtime behavior

- Which `.project` files the runtime requires (confirmed so far: `SysDatabase.project` only).
- `Text_Pause` frame count: 6 is inferred.

### Encodings

- Korean edition = CP949 and English edition = Windows-1252: both unverified.

## Fixtures needed

| Fixture | Contents | Covers |
|---|---|---|
| **m1-database** (next) | User DB `items` (name, price, memo, kind as choice list; 3 rows; a non-zero default); variable DB `party` (2 rows); a type whose data IDs come from `items` | DB values, flag block, field records and arguments, data-ID setting |
| m1-common-events | 2–3 common events with input arguments and a return value, called from a map event | `CommonEvent.dat`, call commands (210…) |
| m1-commands-vars | Variable operations (each operator), conditions (number and string, each comparison), choices, self variables, DB read/write | 102, 111, 112, 121–123, condition-operator table, variable-reference scheme |
| m1-commands-flow | Loop, break, labels and jumps, wait, erase event, comments | 170–180 and others, erase event's `-2` |
| m1-commands-media | Picture show/erase, sound play, transfer, screen effects | 130, 140, 150, 151, 161, 162… (needs a generated picture and sound) |
| m1-tileset | Autotiles plus passability and tag settings, painted on the map | `TileSetData.dat`, autotile values (needs autotile images in `generate_assets.py`) |
| m1-maptree | 3 maps with parent and child, folder open state | `MapTree.dat`, `MapTreeOpenStatus.dat` |
| m1-gamedat | Changed game settings: screen mode, fonts, title | `Game.dat` fields, the scrambled region |
| m1-hello-ko / m1-hello-en | m0-hello with Korean or English text | CP949 / Windows-1252 (needs those editor editions) |
| 3.x sample | Any file written by the 3.x editor (authored by us, or local only) | 3.x detection (needs the 3.x editor) |

`m1-database` is next; after it, `m1-common-events` and `m1-commands-vars` unlock the most work.
