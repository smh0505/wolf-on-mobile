# m1-maptree

Map tree: five maps with parents, sibling order and folder state, the map settings the editor
keeps in the system DB, and a transfer to another map. Made in the same working project as
`m1-commands-media` (its data plus maps 1–4 and map event 27).

## Editor

- WOLF RPG Editor 2.2961, Japanese original (see `m0-hello/NOTES.md`).
- Created 2026-12-31. Game title `fixture-m1-maptree` (export dialog).
- `Game.dat` is re-scrambled on every save; never compare it byte for byte.
- The map tree has its own save command: moving a map changes nothing on disk until the tree is
  saved (author). Maps cannot be dragged; a menu offers move up, move down, move inward and move
  outward.
- Renaming Map000 left `MapData/Map000_1.mps`, a byte-identical copy of the old `Map000.mps`
  that nothing refers to (most likely the editor's; not included, see PROVENANCE.md).
- Map sizes were first left at 20 × 15 and set afterwards.
- Event 25 `ev_party` was moved from (19, 6) to (1, 1); its commands are unchanged.

## Content

### Tree

As the editor shows it, top to bottom (map number, name, size):

```
0  Map000   20 x 15   expanded
├─ 2  tree_b   21 x 16
└─ 1  tree_a   22 x 17   collapsed
   └─ 3  tree_a1  23 x 18
4  root2    24 x 19
```

Created in the order `tree_a`, `tree_b`, `tree_a1`, `root2`; `tree_b` was then moved above
`tree_a` with "move up".

`MapTree.dat`, (parent, map) pairs in file order:

| Save | Pairs | Tree shown |
|---|---|---|
| before moving `tree_b` | `(-1,0) (0,1) (-1,4) (1,3) (0,2)` | 0 → [1 → 3, 2], 4 |
| after moving `tree_b` (committed) | `(-1,0) (0,2) (-1,4) (0,1) (1,3)` | 0 → [2, 1 → 3], 4 |

`MapTreeOpenStatus.dat`: count 5, flags `1 0 0 0 0`.

### System DB type 0 マップ設定 (map settings)

Rows 0–4, one per map number; row names are the map names (`Map000`, `tree_a`, `tree_b`,
`tree_a1`, `root2`; Map000's was `<マップ名を入力>` before). Fields: map file name, BGM number
(list), BGS number (list), loop (1 horizontal, 2 vertical, 3 both), distant view number, BGM file
name (when BGM number = -3), BGS file name, distant view file name.

| Row | File | BGM number | BGS number | Loop | Distant view |
|---|---|---|---|---|---|
| 0 | `MapData/Map000.mps` | `0` | `-1` | `0` | `-2` |
| 1–4 | `MapData/Map001.mps` … `Map004.mps` | `-1` | `-1` | `0` | `-2` |

The author set Map000's BGM to entry 0 of the BGM list and added `BGM/fixture_bgm.wav` as that
entry (system DB type 1 BGMリスト, row 0), leaving its volume, frequency and loop start blank:
stored as `0`.

### Map events

| Map | Event | Commands |
|---|---|---|
| Map000 | 27 `ev_transfer_map`, confirm key | transfer hero to `tree_b` (3, 4), no transition: `130 -1, 3, 4, 2, 0` |
| Map002 `tree_b` | 0 `ev_back`, confirm key | transfer hero to Map000 (5, 6), no transition: `130 -1, 5, 6, 0, 0` |

## What this fixture established

- `MapTree.dat`: 10 zero bytes, version byte `0x90`, `u32` count, then one (parent, map) pair of
  `i32` per map, end byte `0xBC`. Parent `-1` = top level. Siblings are in display order;
  pairs of different parents may interleave. Checked against the sample game's tree.
- `MapTreeOpenStatus.dat`: 20 zero bytes, `u32` count, one byte per entry (`1` = expanded), end
  byte `0x26`.
- Map numbers are the rows of system DB type 0 (map settings), whose first field is the `.mps`
  file name; the row name is the map name shown in the tree.
- A map's BGM is stored there as a BGM-list number (system DB type 1); `-1` = none.
- Transfer (130): the fourth int is the map number (`-1` = this map); flags `0` = no
  transition.
- Nothing about the tree is stored in the `.mps` files: the new maps differ from each other only
  in size (and `ev_back`).

## Raised here

Questions this fixture raised. Status and progress are tracked only in the backlog
([M1_BACKLOG.md](../../../docs/M1_BACKLOG.md#open-questions)).

- [Open-status flags: by map number or by tree order; the count](../../../docs/M1_BACKLOG.md#map-tree-formatsmaptreemd)
- [Map settings: BGM `-1`/`-3`, distant view `-2`, loop codes](../../../docs/M1_BACKLOG.md#map-tree-formatsmaptreemd)
