# Map files (`MapData/*.mps`)

Parser: `crates/wolf-formats/src/map.rs`.

## Sources and verification

| Source | Use |
|---|---|
| [wolfrpg-map-parser 0.6.0](https://github.com/G1org1owo/wolfrpg-map-parser) (MIT, community) | field order, marker bytes, meanings of page fields; read as reference only, no code copied |
| `tests/fixtures/m0-hello` (editor 2.2961) | byte-by-byte check of every field marked "verified" |
| `tests/fixtures/m1-routes` (editor 2.2961) | tile graphics, custom routes, "move event" routes, page conditions, with the editor settings recorded in its NOTES.md |
| editor sample game, `Data_Sample/MapData/*.mps` (2.2961, local only, never committed) | all 4 maps parse to the end marker with this layout (31 events, 526 commands); fields marked "sample" |

Other community references, not yet used for this file: [references.md](references.md).

Open questions about this format: [M1_BACKLOG.md](../M1_BACKLOG.md#maps-formatsmpsmd); rows
whose status is not "verified" link there.

Status column: **verified** = matches a committed fixture; **sample** = only seen in the sample
game; **reference** = from the community parser, not
yet present in a fixture; **unknown** = read and kept, meaning not known.

All integers are little-endian. Strings: `u32` byte length including a terminating NUL, then the
bytes (Shift-JIS in 2.x). Verified.

## Layout

### Header

| Size | Field | Status | Notes |
|---|---|---|---|
| 20 | signature | verified | `00`×10, `"WOLFM"`, `00`×5 |
| 5 | header bytes | unknown ([open](../M1_BACKLOG.md#maps-formatsmpsmd)) | `64 00 00 00 65` in 2.2961; candidate for version detection |
| string | header string | unknown ([open](../M1_BACKLOG.md#maps-formatsmpsmd)) | `なし` ("none") in m0-hello. The community parser skips it as an opaque length-prefixed block |
| u32 | tileset number | verified | index into `TileSetData.dat` ([tileset.md](tileset.md)); m1-tileset `Map002.mps` uses 1 |
| u32 | width | verified | tiles |
| u32 | height | verified | tiles |
| u32 | event count | verified | |
| 3 × w × h × u32 | tile layers | verified | bottom, middle, top |
| events | | verified | see below, `event count` times |
| u8 | map end `0x66` | verified | last byte of the file |

Tile layers are stored **column by column**: cell (x, y) is at index `x * height + y` (verified
against `reference.png`).

#### Tile values

Verified in m1-tileset (parser: `Tile::from_value` in `map.rs`):

- **Below `100000`: a base tile**, the index into the tileset's base image (0 = first 16×16
  tile, left to right, top to bottom across the 8-tile-wide image). Any layer may hold one.
- **`100000` and above: an autotile cell**: `100000 × (slot + 1)` plus four decimal digits, one
  per 8×8 quarter in the order top left, top right, bottom left, bottom right. Each digit is the
  block (0–4) of the autotile image drawn in that quarter ([tileset.md](tileset.md#autotile-images)).
  Example: `200214` = slot 1, blocks 0, 2, 1, 4 (the top-left cell of a 3×3 square).
- **Slot 0 = no autotile.** `100000` is an empty cell. The editor also writes corner digits into
  empty cells next to painted ones (m1-tileset: `104141` left of an isolated cell); they draw
  nothing as far as known ([open](../M1_BACKLOG.md#tilesets-formatstilesetmd)).

### Event

| Size | Field | Status | Notes |
|---|---|---|---|
| 4 | signature `6F 39 30 00` | verified | |
| 1 | (byte) | unknown ([open](../M1_BACKLOG.md#maps-formatsmpsmd)) | `00` |
| u32 | event id | verified | |
| string | name | verified | empty in m0-hello |
| u32 | x | verified | tiles |
| u32 | y | verified | tiles |
| u32 | page count | verified | |
| u32 | (field) | unknown ([open](../M1_BACKLOG.md#maps-formatsmpsmd)) | `0` |
| pages | | verified | `page count` times |
| u8 | event end `0x70` | verified | |

### Event page

| Size | Field | Status | Notes |
|---|---|---|---|
| 1 | page marker `0x79` | verified | |
| i32 | graphic tile | verified | tileset tile used as the event's graphic; `-1` = none. The community parser treats these 4 bytes as a fixed `FF FF FF FF` signature, which fails on such pages |
| string | graphic file | verified | empty = none |
| u8 | graphic direction/row | unknown ([open](../M1_BACKLOG.md#maps-formatsmpsmd)) | `2` for no graphic. The community parser decodes `(b >> 1) - 1` without explanation |
| u8 | graphic frame/column | unknown ([open](../M1_BACKLOG.md#maps-formatsmpsmd)) | `1` |
| u8 | opacity | verified | `255` |
| u8 | blend | reference ([open](../M1_BACKLOG.md#maps-formatsmpsmd)) | 0 normal, 1 add, 2 multiply, 3 subtract |
| u8 | trigger | verified (1) | 0 confirm key, **1 autorun**, 2 parallel, 3 player touch, 4 event touch |
| 4 × u8 | condition operators | partly verified ([open](../M1_BACKLOG.md#maps-formatsmpsmd)) | `0x20` unused, `0x11` = "≥" (m1-routes); full table open. Community parser uses the high nibble |
| 4 × i32 | condition variables | verified | `2000000` = normal variable 0; `1000000` in unused slots |
| 4 × i32 | condition values | verified | |
| u8 | animation speed | verified | `3` (editor default) |
| u8 | move speed | verified | `3` |
| u8 | move frequency | verified | `3` |
| u8 | move type | verified (0, 1) | 0 none, 1 custom, 2 random, 3 approach hero |
| u8 | options | reference ([open](../M1_BACKLOG.md#maps-formatsmpsmd)) | `0x23` default. Bits: 0x01 idle anim, 0x02 move anim, 0x04 fixed direction, 0x08 slip through, 0x10 above hero, 0x20 square hit box, 0x40 half step up |
| u8 | route options | verified | `0x01` repeat, `0x02` skip if blocked; default `2`, `3` with both ticked |
| u32 | move route length | verified | |
| moves | move route | verified | see below |
| u32 | command count | verified | |
| commands | command list | verified | see [commands.md](commands.md) |
| u32 | (field) | unknown ([open](../M1_BACKLOG.md#maps-formatsmpsmd)) | `3` |
| u8 | shadow graphic | reference ([open](../M1_BACKLOG.md#maps-formatsmpsmd)) | |
| u8 | range extension x | reference ([open](../M1_BACKLOG.md#maps-formatsmpsmd)) | |
| u8 | range extension y | reference ([open](../M1_BACKLOG.md#maps-formatsmpsmd)) | |
| u8 | page end `0x7A` | verified | |

### Move route step

| Size | Field | Status | Notes |
|---|---|---|---|
| u8 | code | verified | see table below |
| u8 | argument count `n` | verified | |
| n × i32 | arguments | verified | |
| 2 | trailer `01 00` | verified | every step in m1-routes and the sample game |

Codes verified in m1-routes: `0x00` move down, `0x01` move left, `0x03` move up, `0x0A` face right,
`0x15` jump (2 args: x, y), `0x2F` wait (1 arg: frames). The community parser's table lists the
others (e.g. `0x16` turn right, seen in the sample game).

The community parser reads the first two bytes as one `u16` code whose high byte happens to be the
argument count (e.g. `0x0215` jump: 2 args).

### Move route in a command

A command whose terminator byte is `1` (seen on code 201, "move event") is followed by:

| Size | Field | Status | Notes |
|---|---|---|---|
| 5 | (bytes) | reference ([open](../M1_BACKLOG.md#maps-formatsmpsmd)) | `03 03 03 00 03` in m1-routes and the sample game; a constant header per WodiLib |
| u8 | flags | verified | the dialog's checkboxes: `0x04` wait until completed, `0x01` repeat action, `0x02` skip if unable to move. m1-routes: wait + skip ticked = `06` (stated by the author, recorded in m1-commands-vars/NOTES.md); the sample game uses `02` |
| u32 | step count | verified | |
| steps | | verified | as above |
