# Map files (`MapData/*.mps`)

Parser: `crates/wolf-formats/src/map.rs`.

## Sources and verification

| Source | Use |
|---|---|
| [wolfrpg-map-parser 0.6.0](https://github.com/G1org1owo/wolfrpg-map-parser) (MIT, community) | field order, marker bytes, meanings of page fields; read as reference only, no code copied |
| `tests/fixtures/m0-hello` (editor 2.2961) | byte-by-byte check of every field marked "verified" |

Status column: **verified** = matches m0-hello; **reference** = from the community parser, not
yet present in a fixture; **unknown** = read and kept, meaning not known.

All integers are little-endian. Strings: `u32` byte length including a terminating NUL, then the
bytes (Shift-JIS in 2.x). Verified.

## Layout

### Header

| Size | Field | Status | Notes |
|---|---|---|---|
| 20 | signature | verified | `00`×10, `"WOLFM"`, `00`×5 |
| 5 | header bytes | unknown | `64 00 00 00 65` in 2.2961; candidate for version detection |
| string | header string | unknown | `なし` ("none") in m0-hello. The community parser skips it as an opaque length-prefixed block |
| u32 | tileset number | verified | 0 |
| u32 | width | verified | tiles |
| u32 | height | verified | tiles |
| u32 | event count | verified | |
| 3 × w × h × u32 | tile layers | verified | bottom, middle, top |
| events | | verified | see below, `event count` times |
| u8 | map end `0x66` | verified | last byte of the file |

Tile layers are stored **column by column**: cell (x, y) is at index `x * height + y` (verified
against `reference.png`). Values in the bottom layer index the base tileset image (0 = first
16×16 tile, row-major across the 8-tile-wide image). Empty cells in the upper layers hold
`100000`. Autotile values are not yet covered.

### Event

| Size | Field | Status | Notes |
|---|---|---|---|
| 4 | signature `6F 39 30 00` | verified | |
| 1 | (byte) | unknown | `00` |
| u32 | event id | verified | |
| string | name | verified | empty in m0-hello |
| u32 | x | verified | tiles |
| u32 | y | verified | tiles |
| u32 | page count | verified | |
| u32 | (field) | unknown | `0` |
| pages | | verified | `page count` times |
| u8 | event end `0x70` | verified | |

### Event page

| Size | Field | Status | Notes |
|---|---|---|---|
| 5 | signature `79 FF FF FF FF` | verified | |
| string | graphic file | verified | empty = none |
| u8 | graphic direction/row | unknown | `2` for no graphic. The community parser decodes `(b >> 1) - 1` without explanation |
| u8 | graphic frame/column | unknown | `1` |
| u8 | opacity | verified | `255` |
| u8 | blend | reference | 0 normal, 1 add, 2 multiply, 3 subtract |
| u8 | trigger | verified (1) | 0 confirm key, **1 autorun**, 2 parallel, 3 player touch, 4 event touch |
| 4 × u8 | condition operators | unknown | `0x20` for unused slots; community parser uses the high nibble |
| 4 × i32 | condition variables | verified (unused) | `1000000` for unused slots |
| 4 × i32 | condition values | verified (unused) | `0` |
| u8 | animation speed | verified | `3` (editor default) |
| u8 | move speed | verified | `3` |
| u8 | move frequency | verified | `3` |
| u8 | move type | reference | 0 none, 1 custom, 2 random, 3 approach hero |
| u8 | options | reference | `0x23` default. Bits: 0x01 idle anim, 0x02 move anim, 0x04 fixed direction, 0x08 slip through, 0x10 above hero, 0x20 square hit box, 0x40 half step up |
| u8 | (byte) | unknown | `2` |
| u32 | move route length | verified (0) | |
| moves | move route | reference | see below |
| u32 | command count | verified | |
| commands | command list | verified | see [commands.md](commands.md) |
| u32 | (field) | unknown | `3` |
| u8 | shadow graphic | reference | |
| u8 | range extension x | reference | |
| u8 | range extension y | reference | |
| u8 | page end `0x7A` | verified | |

### Move route step

Not yet in a fixture. The community parser reads a `u16` code whose high byte equals the number
of `u32` arguments that follow (e.g. `0x0215` jump: 2 args), then 2 bytes it does not check. We
read it as `u8` code, `u8` argument count, `i32` × count, 2 trailing bytes. To be verified with a
fixture containing a custom route.

## Open questions

- Meaning of the 5 header bytes and the header string; what 3.x writes there.
- Graphic direction/frame encoding; condition operator encoding.
- Unknown event and page fields.
- Autotile values in the tile layers.
