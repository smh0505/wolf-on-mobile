# Character images (`CharaChip/*.png`)

How the runtime cuts a character image into frames. No parser yet; the renderer (M3) will use
this. Open questions about this format:
[M1_BACKLOG.md](../M1_BACKLOG.md#gamedat) (the game settings that choose the layout).

## Sources and verification

| Source | Use |
|---|---|
| `tests/fixtures/m1-commands-media` (editor 2.2961) | `CharaChip/fixture_hero.png` as the party graphic, checked in test play by the author: standing pose, walking frames and all eight facings |

## Layout for "8 directions, 3 frames"

The game setting (stored in `Game.dat`, not decoded yet) was 8-direction movement with the
8-direction image type and 3-frame animation, the editor's default for a new project.

The image is cut into **6 columns × 4 rows** of equal cells (verified: a 3 × 4 image showed half
cells). The left three columns hold the four main directions, the right three the diagonals.

| Row | Columns 0–2 | Columns 3–5 | Status |
|---|---|---|---|
| 0 | down | down-left | verified |
| 1 | left | down-right | verified |
| 2 | right | up-left | verified |
| 3 | up | up-right | verified |

Within a block, the middle column is the standing pose and walking alternates the outer
columns (verified: standing showed the middle cell).

Other image types (4 directions, other frame counts) are not observed yet.
