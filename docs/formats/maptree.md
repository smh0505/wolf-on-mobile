# Map tree (`BasicData/MapTree.dat`, `BasicData/MapTreeOpenStatus.dat`)

Parser: `crates/wolf-formats/src/map_tree.rs`.

The editor's map tree (マップツリー): which map is under which, in what order, and which folders
are expanded. The maps themselves are registered in system DB type 0 (below). The runtime needs
the map list; the tree and its folder state are for the editor.

## Sources and verification

| Source | Use |
|---|---|
| `tests/fixtures/m0-hello` … `m1-commands-media` (editor 2.2961) | a single map |
| `tests/fixtures/m1-maptree` (editor 2.2961) | five maps on two levels, saved before and after moving a map, with the tree as shown in the editor recorded in its NOTES.md |
| editor sample game `Data_Sample/BasicData` (2.2961, local only) | both files parse to the end; each map appears once and every parent exists |

No community description was used. Open questions about this format:
[M1_BACKLOG.md](../M1_BACKLOG.md#map-tree-formatsmaptreemd); rows whose status is not "verified"
link there.

All integers little-endian.

## `MapTree.dat`

| Size | Field | Status | Notes |
|---|---|---|---|
| 10 | `00` × 10 | verified | |
| u8 | version byte | verified | `90` in 2.2961 |
| u32 | node count | verified | one per map |
| per node: i32 | parent | verified | map number of the parent; `-1` = top level |
| per node: i32 | map | verified | map number |
| u8 | end byte | verified | `BC` |

Nodes are not in map-number order. **Siblings appear in the order the editor shows them**;
nodes with different parents may interleave. In m1-maptree, moving `tree_b` above `tree_a`
changed the pairs from `(-1,0) (0,1) (-1,4) (1,3) (0,2)` to `(-1,0) (0,2) (-1,4) (0,1) (1,3)`;
the parents did not change.

The editor saves the tree with its own command, separately from the maps (m1-maptree NOTES.md).

## `MapTreeOpenStatus.dat`

| Size | Field | Status | Notes |
|---|---|---|---|
| 20 | `00` × 20 | verified | |
| u32 | count | verified | 5 for five maps; 2 in the one-map fixtures, whose map settings have a second, empty row |
| count × u8 | expanded flags | partly verified ([open](../M1_BACKLOG.md#map-tree-formatsmaptreemd)) | `1` = expanded. m1-maptree: `1 0 0 0 0` (Map000 expanded, `tree_a` collapsed); fits both map-number and tree order |
| u8 | end byte | verified | `26` |

## Map list: system DB type 0 マップ設定 (map settings)

A map number is a row of this type (verified in m1-maptree). Row names are the map names shown
in the tree. Fields:

| # | Field (editor) | Value | Status |
|---|---|---|---|
| 0 | マップファイル名 (map file name) | `MapData/Map000.mps`, … | verified |
| 1 | BGM number (list) | row of system DB type 1 BGMリスト; `-1` = none | verified (`0`, `-1`) |
| 2 | BGS number (list) | `-1` = none | unknown ([open](../M1_BACKLOG.md#map-tree-formatsmaptreemd)) |
| 3 | loop: 1 horizontal, 2 vertical, 3 both | `0` = none | unknown ([open](../M1_BACKLOG.md#map-tree-formatsmaptreemd)) |
| 4 | distant view number | `-2` in every row | unknown ([open](../M1_BACKLOG.md#map-tree-formatsmaptreemd)) |
| 5–7 | BGM, BGS, distant view file names (used when the number is `-3`) | empty | unknown ([open](../M1_BACKLOG.md#map-tree-formatsmaptreemd)) |

A transfer command (130) names the destination by this map number
([commands.md](commands.md)).
