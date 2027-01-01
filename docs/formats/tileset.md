# Tilesets (`BasicData/TileSetData.dat`)

Parser: `crates/wolf-formats/src/tileset.rs`. Tile values in maps: [mps.md](mps.md#tile-values).

A tileset (タイルセット) names a base tile image and up to 15 autotile images, and keeps a tag
number and a settings word for every tile. A map picks its tileset by number (`.mps` header).

## Sources and verification

| Source | Use |
|---|---|
| `tests/fixtures/m0-hello` … `m1-maptree` (editor 2.2961) | one tileset with a base image and no settings |
| `tests/fixtures/m1-tileset` (editor 2.2961) | three autotiles, tags and tile settings stated by the author, a second tileset, autotile shapes painted on a map with an editor screenshot (kept outside the repo) |
| editor sample game `Data_Sample/BasicData` (2.2961, local only) | six tilesets parse to the end; every tile value in its maps fits its tileset |

No community description was used. Open questions about this format:
[M1_BACKLOG.md](../M1_BACKLOG.md#tilesets-formatstilesetmd); rows whose status is not "verified"
link there.

All integers little-endian. Strings as in the other formats (`u32` length with the NUL, bytes).

## File

| Size | Field | Status | Notes |
|---|---|---|---|
| 10 | `00 57 00 00 4F 4C 00 46 4D 00` | verified | same signature as the databases |
| u8 | version byte | verified | `D1` in 2.2961 |
| u32 | tileset count | verified | 4 in every fixture, 6 in the sample game |
| tilesets | | verified | see below, `count` times |
| u8 | end byte | verified | `CF` |

## Tileset

| Size | Field | Status | Notes |
|---|---|---|---|
| string | name | verified | |
| string | base tile image | verified | `MapChip/[Base]….png`; empty in unused tilesets |
| 15 × string | autotile images, slots 1–15 | verified | `MapChip/[A]….png`; empty = slot unused |
| u8 | `FF` | verified | |
| u32 | tile count *n* | verified | 16 + the number of base tiles (m1-tileset: 16 + 8 × 23 = 200); 24 in unused tilesets |
| n × u8 | tag numbers (タグ番号) | verified | one per tile, order below |
| u8 | `FF` | verified | |
| u32 | tile count | verified | always equal to *n* |
| n × u32 | tile settings | partly verified ([open](../M1_BACKLOG.md#tilesets-formatstilesetmd)) | bits below |

**Tile order** in both arrays: entry 0 = no autotile, entries 1–15 = autotile slots 1–15, then
the base tiles left to right, top to bottom (16 × 16 tiles, 8 per row in every image seen so far).
For a map tile value `v` (see [mps.md](mps.md#tile-values)), the entry is `16 + v` for a base tile
and `v / 100000 - 1` for an autotile.

**Tag numbers:** the editor gives autotile slot *n* the tag *n* by default (m1-tileset: slots
2–15 show 2–15 without being set; unused tileset 1 holds 1–7 in its 24 entries). Base tiles
default to `0`.

**Tile settings bits:**

| Bit | Meaning | Status |
|---|---|---|
| `0x0F` | impassable (all four directions) | verified (m1-tileset, tile 1 and autotile slot 3) |
| `0x02` | blocked from the left | verified (m1-tileset, tile 2) |
| `0x01`, `0x04`, `0x08` | the other three directions | partly verified ([open](../M1_BACKLOG.md#tilesets-formatstilesetmd)): together with `0x02` they make `0x0F` |
| `0x10` | drawn above the hero (★) | verified (m1-tileset, tile 3) |
| `0x80` | counter (the only choice the editor offered in that setting) | verified (m1-tileset, tile 5) |
| `0x20`, `0x100`, `0x200` | unknown | unknown ([open](../M1_BACKLOG.md#tilesets-formatstilesetmd)): used in the sample game |

## Autotile images

An autotile image is one 16 px column per animation frame, five 16 × 16 blocks high (16 × 80 per
frame; the sample game has 16, 32, 64 and 96 px wide ones). The blocks, top to bottom, as the
editor uses them (m1-tileset, editor screenshot):

| Block | Used where the cell's quarter has |
|---|---|
| 0 | no neighbour on either side: outer corner (an isolated cell is all block 0) |
| 1 | a neighbour above or below only: left or right edge |
| 2 | a neighbour left or right only: top or bottom edge |
| 3 | neighbours on both sides but not diagonally: inner corner |
| 4 | neighbours on both sides and diagonally: full |

Each 8 × 8 quarter of a map cell is taken from the same quarter of the chosen block. Which block
each quarter uses is stored in the map tile value, so the runtime does not compute it. Only the
same autotile counts as a neighbour: two autotiles side by side both stay isolated.
