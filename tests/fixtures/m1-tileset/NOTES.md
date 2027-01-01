# m1-tileset

Tilesets and autotiles: three autotile slots, tag numbers and tile settings, a second tileset, and
autotile shapes painted on a map. Made in the same working project as `m1-maptree` (its data plus
the changes below).

## Editor

- WOLF RPG Editor 2.2961, Japanese original (see `m0-hello/NOTES.md`).
- Created 2026-12-31. Game title `fixture-m1-tileset` (export dialog).
- `Game.dat` is re-scrambled on every save; never compare it byte for byte.
- Autotile images from `../tools/generate_assets.py --tileset`: five colored 16 × 16 blocks
  (red, orange, yellow, green, blue), each 8 × 8 quarter shaded differently with a dark dot in its
  outer corner; `[A]fixture_auto_b.png` tinted blue-purple; `[A]fixture_auto_anim.png` three
  frames marked with 1, 2 and 3 white dots.
- Making tile 1 impassable left the hero unable to move on Map000, whose floor was tile 1; the
  author repainted the floor with tile 4 (below). `ce_always` was set to "triggered" for a test
  play and restored before import.
- An editor screenshot of `root2` was taken (kept outside the repo); the corner blocks below
  match it.
- `MapData/Map000_1.mps` from `m1-maptree` is still in the working project and still not
  included.

## Content

Tiles are named as the author counted them: "tile *n*" = the *n*-th base tile from the top left,
counting from 1 (value *n* − 1 in a map).

### Tileset 0 `test_map`

| Setting | Tile | Stored (entry: value) |
|---|---|---|
| autotile slots 1–3 | `[A]fixture_auto_a`, `[A]fixture_auto_b`, `[A]fixture_auto_anim`; slots 4–15 empty | file names |
| tag 7 | autotile slot 1 | tags[1] = 7 |
| tag 5 | tile 4 | tags[19] = 5 |
| impassable | tile 1 | flags[16] = `0x0F` |
| blocked from the left | tile 2 | flags[17] = `0x02` |
| above the hero (★) | tile 3 | flags[18] = `0x10` |
| counter (the only option in that setting) | tile 5 | flags[20] = `0x80` |
| impassable | autotile slot 3 | flags[3] = `0x0F` |

The editor showed tags 2–15 on autotile slots 2–15 without the author setting them (its
defaults). 200 entries: 16 autotile entries plus the 8 × 23 tiles of the 128 × 368 base image.

### Tileset 1 `ts_two`

Same base image, no autotiles, no settings. `tree_b` (Map002) uses it: header field `1`.
Tilesets 2 and 3 are the editor's unused entries (24 tiles each).

### Map004 `root2`, bottom layer

| Painted | Cells (x, y) | Stored, e.g. |
|---|---|---|
| auto_a, one cell | (1, 1) | `200000` |
| auto_a, horizontal line | (1–3, 3) | `200202`, `202222`, `202020` |
| auto_a, vertical line | (5, 1–3) | `200011`, `201111`, `201100` |
| auto_a, 3 × 3 square | (7–9, 1–3) | corners `200214` … `204120`, center `204444` |
| auto_a, ring around a 3 × 3 hole | (11–15, 1–5) | ring corners `200213` … `203120` (inner corner block 3) |
| auto_b, 2 × 2 | (1–2, 6–7) | `300214`, `302041`, `301402`, `304120` |
| auto_a and auto_b side by side | (5, 6), (6, 6) | `200000`, `300000` |
| auto_anim, one cell | (9, 6) | `400000` |

Empty cells hold `100000`, or slot-0 values with corner digits next to painted cells (for example
`104141` at (0, 1)); the same happens on the upper layers.

### Map004, upper layers

| Painted | Layer | Cell | Stored |
|---|---|---|---|
| tile 3 | middle | (1, 9) | `2` |
| tile 4 | top | (2, 9) | `3` |

### Map000 floor

Repainted from tile 1 (value 0, 242 cells) to tile 4 (value 3); the two cells of tile 2 (value 1)
became tile 6 (value 5) like the wall ring around them (56 → 58 cells).

## What this fixture established

- `TileSetData.dat`: database signature, version byte `D1`, tileset count; per tileset the name,
  base image, 15 autotile images, then `FF`, count, one tag byte per tile, `FF`, count, one `u32`
  of settings per tile; end byte `CF`. Checked against the sample game.
- Tile order in both arrays: entry 0 = no autotile, 1–15 = autotile slots, then the base tiles.
- Settings bits `0x0F` impassable, `0x02` blocked from the left, `0x10` above the hero, `0x80`
  counter. Autotile slots get tag = slot number by default.
- Map tile values: below `100000` a base tile index (on any layer); otherwise
  `100000 × (slot + 1)` plus one digit per quarter (top left, top right, bottom left, bottom
  right) naming the block of the autotile image: 0 outer corner, 1 left/right edge, 2 top/bottom
  edge, 3 inner corner, 4 full. Each quarter comes from the same quarter of that block. Only the
  same autotile joins.
- A map's tileset field indexes the tileset list.

## Raised here

Questions this fixture raised. Status and progress are tracked only in the backlog
([M1_BACKLOG.md](../../../docs/M1_BACKLOG.md#open-questions)).

- [Tile settings bits: the other three directions, `0x20`, `0x100`, `0x200`](../../../docs/M1_BACKLOG.md#tilesets-formatstilesetmd)
- [Autotile animation: frames and speed](../../../docs/M1_BACKLOG.md#tilesets-formatstilesetmd)
- [Corner digits in empty cells](../../../docs/M1_BACKLOG.md#tilesets-formatstilesetmd)
- [Autotile tile values](../../../docs/M1_BACKLOG.md#resolved): resolved in m1-tileset
