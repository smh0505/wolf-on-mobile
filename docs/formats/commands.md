# Event commands

Used by map event pages (`.mps`) and, presumably, `CommonEvent.dat` (to be checked).
Parser: `crates/wolf-formats/src/command.rs`.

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

A terminator other than 0 is reported by the community parser to precede a move route (after
the "move event" command). Not yet in a fixture; the parser returns an error for it until then.

## Codes seen in fixtures

| Code | Ints after code | Strings | Meaning | Fixture |
|---|---|---|---|---|
| 0 | none | none | end of list (blank last line in the editor) | m0-hello |
| 101 | none | 1: text | show message | m0-hello |
| 173 | 2: `-2, 0` | none | erase event (this event; community table: `03 AD` "EraseEvent") | m0-hello |

Further codes are added here as fixtures cover them.
