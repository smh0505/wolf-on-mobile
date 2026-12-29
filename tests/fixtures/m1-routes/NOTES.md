# m1-routes

Event-page features for the M1 map parser: tile graphics, custom move routes, the "move event"
command with its own route, a variable command and a page condition. Made from a copy of
`m0-hello`'s data, so it also contains m0-hello's event.

## Editor

- WOLF RPG Editor 2.2961, Japanese original (see `m0-hello/NOTES.md`).
- Created 2026-12-28. Hero start position moved to (0, 1); game title `fixture-m1-routes`
  (set in the editor's export dialog, which writes it to `Game.dat`).
- The editor re-scrambles most of `Game.dat` on every save (28,735 of 29,165 bytes differed
  between two saves with no visible change), so tests must not compare it byte for byte.
- Images: same generated placeholders as `m0-hello` (`../tools/generate_assets.py`).

## Content (`Data/MapData/Map000.mps`, 20 x 15, same tiles as m0-hello)

Settings as entered in the editor (stated by the author), and the values they produce on disk:

| Event | Position | Editor settings | On disk |
|---|---|---|---|
| 0 `ev_hello_world` | (10, 7) | m0-hello's autorun message | unchanged |
| 1 `ev_tile_graphic` | (2, 1) | graphic = tileset tile; movement: custom route, options **repeat** and **skip if blocked**; route: move down, move down, wait 10 frames, jump (+1, 0), face right | graphic tile `6`; move type `1`; page options byte `0x03`; route options byte `3`; route steps `00`, `00`, `2F [10]`, `15 [1, 0]`, `0A` |
| 2 `ev_move_cmd` | (0, 0) | confirm key; "move event" (動作指定) on **the hero**: move up, move left, wait 5 frames; then normal variable 0 = 1 | command 201 args `[-2]`, terminator 1, route bytes `03 03 03 00 03`, flags `0x06`, steps `03`, `01`, `2F [5]`; command 121 args `[2000000, 1, 0, 0]` |
| 3 `ev_two_page` | (1, 0) | page 1: no condition, graphic tile, message `Page 1`; page 2: condition 通常変数 0 以上 (≥) 1, graphic tile, message `Page 2` | page 1 tile `5`; page 2 tile `3`, condition 1 = operator `0x11`, variable `2000000`, value `1`; unused conditions `0x20`, `1000000`, `0` |

## What this fixture established

- Page header: `0x79`, then `i32` graphic tile (`-1` = none), not a fixed `FF FF FF FF`.
- Move route steps: `u8` code, `u8` argument count, `i32` arguments, trailer `01 00`.
- Move codes: `0x00` move down, `0x01` move left, `0x03` move up, `0x0A` face right, `0x15` jump
  (2 args), `0x2F` wait (1 arg, frames).
- "Move event" target `-2` = the hero (author double-checked in the editor).
- Normal variable 0 is addressed as `2000000`, in conditions and in the variable command.
- Route options byte (after the page options): `2` by default, `3` with repeat and
  skip-if-blocked ticked; so `0x01` repeat, `0x02` skip if blocked (on by default).
- Condition operator byte: `0x20` unused, `0x11` for "≥".

## Open questions

Tracked as in [docs/M1_BACKLOG.md](../../../docs/M1_BACKLOG.md#open-questions): status tag
(**open** / **partial** / **reference**), sub-bullets newest last with their source. When one is
solved, it moves to "What this fixture established" (or to the fixture that solved it) and to the
backlog's Resolved section.

- **reference** Move command flags `0x06`.
  - Seen (this fixture): `0x01` is not set although the author ticked repeat and skip if
    blocked, so the bits differ from the page's route options.
  - Reference (WodiLib): `0x01` repeat, `0x02` skip if blocked, `0x04` wait until done, so
    `0x06` = skip if blocked + wait until done.
  - Next: the author confirms which options were ticked on the move command itself.
- **reference** Route bytes `03 03 03 00 03`.
  - Reference (WodiLib): a constant header.
- **partial** Condition operator table.
  - Verified (this fixture): `0x20` unused, `0x11` = ≥ enabled.
  - Verified (m1-common-events): same operator codes in common events.
  - Reference (djytw, WodiLib): `0` >, `1` ≥, `2` =, `3` ≤, `4` <, `5` ≠, `6` bitwise AND (high
    nibble); low nibble = enabled.
  - Next: m1-commands-vars.
- **partial** Variable command (121) fields.
  - Verified (this fixture): `2000000, 1, 0, 0` = normal variable 0 = 1.
  - Reference (WodiLib): target, operand 1, operand 2, flags (operators and options; see the
    backlog).
  - Next: m1-commands-vars.

No `archived/` or `reference.png` for this fixture yet.
