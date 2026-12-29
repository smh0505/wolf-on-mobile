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
| Events | 1 autorun event at (10, 7): show message (code 101), then code 173 with args `-2, 0` (erase event per the community command table; per WodiLib the args are target and fade time, `-2` = this event), then the end-of-list code 0 |
| Message text | `Hello, Wolf! こんにちは` (Shift-JIS, 23 bytes + NUL) |
| Common events | none |
| User DB / variable DB | 1 empty type each, no fields, no data |
| System graphics | `SystemGraphic/WindowBase.png` (18x18), `CursorBase.png` (12x12), `Text_Pause.png` (17x90) |

Confirmed by the `wolf-formats` map parser (`crates/wolf-formats/tests/m0_hello.rs`):

| What | Value |
|---|---|
| Map size | 20 x 15 tiles, tileset 0 |
| Bottom layer | grass (0), brick frame (5) one tile in, dirt (1) at (18, 11) and (18, 12); tiles stored column by column |
| Upper layers | all `100000` (empty) |
| Event position | (10, 7), id 0, empty name, 1 page |
| Message string | length-prefixed (`u32` 24, includes NUL) at offset 0xEA8 |

## Deliberate oddities

- `SysDatabase.dat` still references `CharaChip\tesT.png` (template default, probably the hero
  graphic). No `CharaChip/` folder exists, so the runtime must handle a missing image gracefully.
  Note the backslash path separator.
- `SysDataBaseBasic.dat` / `.project` are absent; the PC runtime starts without them.

## Runtime behavior observed (PC, Game.exe)

- The game does not start if the `.project` files are removed (error reading `SysDatabase.dat`),
  so the runtime reads `SysDatabase.project` as well. Whether `DataBase.project` and
  `CDataBase.project` are also required was not tested.
- The message is drawn as plain text over the map, **without a window frame**
  (`reference.png`), so the basic message command does not use `WindowBase.png`. Matches the
  manual: message windows are built with common events in the base system.
- Screen: 640x480 client area showing all 20 x 15 tiles at 32 px, i.e. 16 px tiles drawn at 2x.
  Text starts at the left edge around y = 300; the key-wait marker is at the bottom center.
- The packed build (only `Data.wolf`, no `Data/` folder) starts and shows the same screen.
- `Text_Pause.png` (key-wait marker at the end of a message) is an animation of frames stacked
  vertically, cut into **15 px high frames** (confirmed 2026-12-28):
  - A first image with triangles spaced 18 px apart, each shifted 2 px, jumped visibly, so the
    runtime does cycle through frames.
  - The current image, 6 identical frames 15 px apart, stays still, so the cut is every 15 px.
  - Frame count 6 (90 / 15) is inferred, not separately confirmed.
  - The default image's bounce comes from the drawing itself: its sprites sit at different
    offsets within their 15 px frames. The runtime only swaps frames; it adds no motion.

## Packed data (`archived/`)

- `archived/Data.wolf`: the whole `Data/` packed by the editor's game-data encryption into one
  archive, standard edition, no Pro key. 37,894 bytes; the unpacked `Data/` is 59,274 bytes.
- The file begins with `44 58 08 00` (`DX`, then 8): a DXLib archive header, version 8
  (observed, not yet parsed).
- Packing rewrote `Game.dat`: a length-prefixed string right after `0000-0000` changed from
  10 bytes to a 31-byte ASCII string starting `WLFRPrO!`. Likely archive-related; the committed
  `Game.dat` is the one written at packing time, so `Data/` and `archived/` match.
- The archive's contents have not been listed yet; confirm with the M1 archive reader that it
  holds only the files in `Data/`.

## Reference screenshot

`reference.png`: the packed build's client area (640x480), captured about 3 s after start with
`PrintWindow`, message and key-wait marker visible.

## Regenerating images

```sh
uv run --no-project --with pillow tests/fixtures/tools/generate_assets.py tests/fixtures/m0-hello/Data
```

Output is deterministic; the committed PNGs equal the script's output.

## Open questions

Tracked as in [docs/M1_BACKLOG.md](../../../docs/M1_BACKLOG.md#open-questions): status tag
(**open** / **partial** / **reference**), sub-bullets newest last with their source. When one is
solved, it moves to "What this fixture established" (or to the fixture that solved it) and to the
backlog's Resolved section.

- **reference** Code 173 args `-2, 0`.
  - Reference (WodiLib): erase event; target `-2` = this event, `0` = fade time.
  - Next: m1-commands-flow.
- **partial** Which `.project` files the runtime requires.
  - Verified (this fixture): `SysDatabase.project` is required.
  - Next: start the PC runtime without `DataBase.project` and `CDataBase.project`.
- **partial** `Text_Pause` frame count.
  - Verified (this fixture): frames are 15 px high.
  - Seen (this fixture): 6 frames inferred from the 90 px image.
- **open** The `Game.dat` string after `0000-0000` that changes when packing (`WLFRPrO!…`).
  - Seen (this fixture): 10 bytes before packing, 31 bytes after.
- **open** Contents of `archived/Data.wolf` (DXLib archive header, version 8).
  - Next: M2 archive reader lists it; expected to hold only the files in `Data/`.
