# m0-hello

Smallest bootable WOLF RPG Editor 2.x game: one map with one autorun event that shows a message.
First fixture (M0); used by the M1 parsers and the first runtime tests.

## Editor

- WOLF RPG Editor 2.2961, Japanese original. The editor's About box says 2.295; a file shipped
  with the release states that 2.2961 is correct.
- Started from `データ集/（完全初期状態データ）` (empty data without the base system).
- PC runtime log: DXLib 3.23a, window mode 640x480, back buffer `DXGI_FORMAT_R8G8B8A8_UNORM`
  (relevant to the M3 decision on gamma-space blending).

## Content

| What | Value |
|---|---|
| Game title (`Game.dat`) | `fixture-m0-hello` |
| Maps | 1: `MapData/Map000.mps`, registered in the system DB, start map |
| Tileset | 1, base chip `MapChip/[Base]WorldMap_custom.png` (128x368, 16 px tiles), no autotiles |
| Events | 1 autorun event with one "show message" command |
| Message text | `Hello, Wolf! こんにちは` (Shift-JIS, 23 bytes + NUL) |
| Common events | none |
| User DB / variable DB | 1 empty type each, no fields, no data |
| System graphics | `SystemGraphic/WindowBase.png` (18x18), `CursorBase.png` (12x12), `Text_Pause.png` (17x90) |

Observed in the raw files, not yet confirmed by a parser (fix this table when M1 parses them):

| What | Observed | Where |
|---|---|---|
| Map size | 20 x 15 tiles | `Map000.mps` offsets 0x26 and 0x2A (`u32` LE 20, 15) |
| Event position | (10, 7) | `Map000.mps` offset 0xE50 |
| Message string | length-prefixed (`u32` 24, includes NUL) | `Map000.mps` offset 0xEA8 |

## Deliberate oddities

- `SysDatabase.dat` still references `CharaChip\tesT.png` (template default, probably the hero
  graphic). No `CharaChip/` folder exists, so the runtime must handle a missing image gracefully.
  Note the backslash path separator.
- `SysDataBaseBasic.dat` / `.project` are absent; the PC runtime starts without them.

## Runtime behavior observed (PC, Game.exe)

- The game does not start if the `.project` files are removed (error reading `SysDatabase.dat`),
  so the runtime reads `SysDatabase.project` as well. Whether `DataBase.project` and
  `CDataBase.project` are also required was not tested.
- The message appears without the base system. Whether its window frame comes from
  `WindowBase.png` was not checked yet.
- `Text_Pause.png`: a first version with 5 frames of 18 px jumped visibly. The editor's default
  image looks like 6 frames of 15 px; the current image uses 6 identical 15 px frames.
  **To verify:** if the icon now stays still, record "6 frames x 15 px" here as confirmed.

## Regenerating images

```sh
uv run --no-project --with pillow tests/fixtures/m0-hello/generate_assets.py tests/fixtures/m0-hello/Data
```

Output is deterministic; the committed PNGs equal the script's output.

## To do

- `archived/`: pack the game with the editor's encryption (no Pro key) and add the `.wolf` files.
- `reference.png`: screenshot of the PC runtime showing the message (native resolution, no frame).
