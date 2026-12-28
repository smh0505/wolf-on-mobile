# Event commands

Used by map event pages (`.mps`) and, presumably, `CommonEvent.dat` (to be checked).
Parser: `crates/wolf-formats/src/command.rs`.

Other community references, not yet used here: [references.md](references.md). WodiLib and
wolf-rpg-formats describe most command codes; check them first when naming a new code.

## Generic layout

Verified against `tests/fixtures/m0-hello` (editor 2.2961). Every command has the same shape, so
a list can always be read even when a code is unknown:

| Size | Field | Notes |
|---|---|---|
| u8 | int count `n` | ≥ 1 |
| n × i32 | ints | `ints[0]` is the command code |
| u8 | indent | nesting depth in the editor's list |
| u8 | string count `m` | |
| m × string | strings | `u32` length including NUL, then bytes |
| u8 | terminator | `0` |

The community parser [wolfrpg-map-parser 0.6.0](https://github.com/G1org1owo/wolfrpg-map-parser)
(MIT) instead reads a 4-byte big-endian "signature" such as `01 65 00 00` for show message. That
is the int count (1) followed by the first two bytes of the little-endian code (101), so its
signature table doubles as a table of (int count, code) pairs.

Terminator `1` means a movement route follows (see [mps.md](mps.md), "Move route in a
command"); seen on code 201 in the editor's sample game. Any other value is an error.

## Codes seen in fixtures

| Code | Ints after code | Strings | Meaning | Fixture |
|---|---|---|---|---|
| 0 | none | none | end of list (blank last line in the editor) | m0-hello |
| 101 | none | 1: text | show message | m0-hello |
| 121 | 4: variable, value, `0`, `0` | none | set variable; `2000000` = normal variable 0 (operation fields in the zeros, not yet decoded) | m1-routes |
| 173 | 2: `-2, 0` | none | erase event per the community table (`03 AD` "EraseEvent"); meaning of `-2` here unknown | m0-hello |
| 201 | 1: target | none | move event; target `-2` = the hero (verified in the editor); terminator 1 and a route follow | m1-routes |

Event and variable references:

| Value | Meaning | Source |
|---|---|---|
| `-2` | the hero, as a "move event" target | m1-routes |
| `2000000 + n` | normal variable `n` (通常変数) | m1-routes (n = 0) |

Further codes are added here as fixtures cover them.
