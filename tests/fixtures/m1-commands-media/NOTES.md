# m1-commands-media

Media and input commands, one map event per group: transfer, sound, pictures, screen effects,
transitions, party graphic, key input and input control. Made in the same working project as
`m1-commands-flow` (its data plus map events 20–26), with the media set from
`../tools/generate_assets.py --media`.

## Editor

- WOLF RPG Editor 2.2961, Japanese original (see `m0-hello/NOTES.md`).
- Created 2026-12-30 to 2026-12-31. Game title `fixture-m1-commands-media` (export dialog).
- `Game.dat` is re-scrambled on every save; never compare it byte for byte.
- Game settings, unchanged from the new project (stated by the author): 8-direction movement,
  8-direction character image type with 3-frame animation, shadow on, default step 0.5 tiles,
  default hit box 1 tile.
- Every number field was given its own value (11, 22, …) so values can be matched to fields
  without the Japanese labels; dropdowns and checkboxes are recorded by position below.
- For a test play of the party graphic, `ce_always` was switched to "triggered" and saved; the
  author restored it to parallel-always before import (`CommonEvent.dat` is identical to
  `m1-common-events`).
- The first hero image (3 × 4 cells) showed half a ball, alternating while walking: the
  8-direction image type cuts the image into 6 × 4 cells. The redrawn image (see
  [docs/formats/charachip.md](../../../docs/formats/charachip.md)) shows the whole ball, both eyes
  facing down, and every diagonal matched the keys pressed (author).

## Content

Map events 20–26 on `Map000`, all triggered by the confirm key, one page each. Events 0–19 are
unchanged from `m1-commands-flow`. "Ints" are the values after the code.

### 20 `ev_transfer` (19, 1): transfer (130)

The transition dropdown has three items: no transition, fast transition without blackout, slow
transition with blackout. Target dropdown: hero.

| # | Editor | Ints |
|---|---|---|
| 1 | hero to (5, 6) on this map, fast transition without blackout | `-1, 5, 6, -1, 0x10` |
| 2 | hero to (V0, V1) on this map, slow transition with blackout | `-1, 2000000, 2000001, -1, 0x20` |

### 21 `ev_sound` (19, 2): sound (140)

| # | Editor | Ints | Strings |
|---|---|---|---|
| 1 | play BGM by file, fade-in 22, volume 77, tempo 111 | `0x02000000, 22, 0, 0, 77, 111, 0` | `BGM/fixture_bgm.wav` |
| 2 | play SE by file, volume 66, pitch 122 | `0x02000021, 0, 0, 0, 66, 122` | `SE/fixture_se.wav` |
| 3 | play BGM with no file (stops the BGM), fade 33 | `0x02000000, 33, 0, 0, 77, 111, 0` | |
| 4 | play BGM chosen from the system DB (no type choice: the BGM list) | `0x100, 33, 0, 0` | |
| 5 | play BGM by system DB number `2` (the field also accepts a variable, e.g. `2000002`) | `0x01000000, 33, 2, 0` | |

### 22 `ev_picture` (19, 3): picture (150)

Blend dropdown: normal, add, subtract, multiply. Anchor: top left, top right, center, bottom
left, bottom right. The author chose add and center.

| # | Editor | Ints | Strings |
|---|---|---|---|
| 1 | show picture 3, opacity 201, at (101, 52), zoom 150, angle 15 | `0x1100, 3, 0, 1, 1, 1, 201, 101, 52, 150, 15` | `Picture/fixture_pic.png` |
| 2 | move picture 3 to (202, 83) over 34 frames | `0x1101, 3, 34, 0, 0, 1, 201, 202, 83, 150, 15` | |
| 3 | show picture 4 as text `abc` at (303, 114) | `0x1120, 4, 34, 1, 1, 1, 201, 303, 114, 150, 15` | `abc` |
| 4 | erase picture 3 over 34 frames | `0x1122, 3, 34` | |

The three `1`s after the frame count are, by the author's reading of the dialog: columns, rows
and the pattern number (1-based) of a picture cut into cells.

### 23 `ev_screen` (19, 4): screen color, shake, flash, zoom (151, 280, 290)

The effect section has three large radio buttons: picture/character/map, scroll screen, screen
color.

| # | Editor | Ints |
|---|---|---|
| 1 | screen color R 81, G 92, B 103 over 24 frames | `151 0x675C51, 24` |
| 2 | screen color back to 100/100/100 over 36 frames | `151 0x646464, 36` |
| 3 | picture/character/map: shake, vertical, strength 5, speed 7, 26 frames | `280 100, 26` |
| 4 | flash 200/200/200 over 30 frames | `151 0x01C8C8C8, 30` |
| 5 | zoom at center (10, 7), 150 %, 32 frames | `290 2, 32, 0, 0, 10, 7, 150` |

### 24 `ev_transition` (19, 5): transitions (160, 161, 162)

| # | Editor | Ints |
|---|---|---|
| 1 | transition settings: type 7, 27 frames | `160 7, 0x1001B` |
| 2 | prepare transition | `161`, no ints |
| 3 | run transition (no frame field) | `162`, no ints |

Choosing type 7 made the editor add rows 1–7 (empty) to system DB type 11 トランジションタイプ
(transition types).

### 25 `ev_party` (19, 6): party graphic (270)

Mode 3 (third item), member 1, graphic `CharaChip/fixture_hero.png`: `270 2, 1`.

### 26 `ev_input` (19, 7): key input (123), input control (126)

| # | Editor | Ints |
|---|---|---|
| 1 | key input into V2: confirm, cancel, sub key, 8 directions | `123 2000002, 0x72` |
| 2 | input control: basic input, confirm key only; 3rd dropdown item (deny during movement, deny during key input) | `126 0x201` |
| 3 | the same, 1st item (allow during movement, allow during key input) | `126 0x001` |
| 4 | the same, 2nd item (deny during movement, allow during key input) | `126 0x101` |

## What this fixture established

- Transfer (130): ints = target (`-1` hero), X, Y (constants or variable references), map
  (`-1` this map), flags; the transition dropdown position is in bits 4–5 (`0x10`, `0x20`).
- Sound (140): the first int's top byte is the source: `0x02` file name, `0x00` system DB list,
  `0x01` number (constant or variable); the next int is the fade. A BGM with no file name stops
  the BGM. File plays continue with volume and tempo or pitch.
- Picture (150): ints = flags, picture number, frames, columns, rows, pattern, opacity, X, Y,
  zoom, angle; erase stops after the frame count. Flags byte 0: `0x00` show, `0x01` move, `0x02`
  erase, `0x20` text instead of a file (the text is the string).
- Screen color (151): R, G, B packed as `B << 16 | G << 8 | R` (`100` each = normal), then the
  frames; top byte `0x01` = flash.
- Shake (280): first int `0x64` for strength 5, speed 7, then the frames.
- Zoom (290): `2`, frames, `0, 0`, center X, center Y, percent.
- Transition settings (160): type, then frames in the low 16 bits; 161 and 162 have no ints.
- Party graphic (270): mode (0-based), member (1-based), graphic file as the string.
- Key input (123): target variable, key flags; input control (126): byte 1 = the movement/key
  input dropdown position, `0x01` = confirm key.
- Character images with the 8-direction type are cut into 6 × 4 cells; the middle column of
  each block is the standing pose; the diagonal rows are down-left, down-right, up-left,
  up-right ([docs/formats/charachip.md](../../../docs/formats/charachip.md)).
- Choosing a transition type adds rows to system DB type 11, as adding variables adds rows to
  type 14 (m1-database-2).

## Raised here

Questions this fixture raised. Status and progress are tracked only in the backlog
([M1_BACKLOG.md](../../../docs/M1_BACKLOG.md#open-questions)).

- [Sound (140) flag bits and the two zero ints](../../../docs/M1_BACKLOG.md#commands-formatscommandsmd)
- [Picture (150) blend and anchor bits in byte 1](../../../docs/M1_BACKLOG.md#commands-formatscommandsmd)
- [Shake (280) encoding and the vertical option](../../../docs/M1_BACKLOG.md#commands-formatscommandsmd)
- [Zoom (290) first int and the two zeros](../../../docs/M1_BACKLOG.md#commands-formatscommandsmd)
- [Transition settings (160) flag `0x10000`](../../../docs/M1_BACKLOG.md#commands-formatscommandsmd)
- [Key input (123) and input control (126) individual key bits](../../../docs/M1_BACKLOG.md#commands-formatscommandsmd)
- [Game.dat character settings (directions, image type, frames, shadow, step, hit box)](../../../docs/M1_BACKLOG.md#gamedat)
