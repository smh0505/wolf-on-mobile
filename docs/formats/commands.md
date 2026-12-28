# Event commands

Used by map event pages (`.mps`) and common events (`CommonEvent.dat`; same layout, verified on
the sample game's 25,611 common-event commands).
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
| 121 | 4: variable, value, `0`, `0` | none | set variable; `2000000` = normal variable 0 (operation fields in the zeros, not yet decoded). m1-common-events: `1600010, 1600000, 1, 0` (common self 10 and 0; the operation is not decoded yet) | m1-routes, m1-common-events |
| 173 | 2: `-2, 0` | none | erase event per the community table (`03 AD` "EraseEvent"); meaning of `-2` here unknown | m0-hello |
| 201 | 1: target | none | move event; target `-2` = the hero (verified in the editor); terminator 1 and a route follow | m1-routes |
| 210 | 1: common event, then the call arguments (below) | 2: `""`, string argument | call common event (by number); `500000 + id` = common event `id` | m1-common-events |
| 300 | `0`, then the call arguments (below) | 2: common event name, string argument | call common event by name | m1-common-events |

Call arguments (210 and 300), seen with one call of `ce_args` (3 integer arguments, 1 string
argument, return value stored): ints `0x01001013, 3, 0, 0, 0, 2000001` for count = 3, kind = 0,
item = 0, label = `abc`, result into normal variable 1. The low byte `0x13` matches 3 integer and
1 string argument, `3, 0, 0` are the integer arguments and `2000001` the return destination;
the remaining bits and the `0` before `2000001` are not decoded yet (WodiLib documents the
flags; to be verified with more calls).

Event and variable references:

| Value | Meaning | Source |
|---|---|---|
| `-2` | the hero, as a "move event" target | m1-routes |
| `2000000 + n` | normal variable `n` (通常変数) | m1-routes (n = 0) |
| `1600000 + n` | common self variable `n` (コモンセルフ変数), inside a common event | m1-common-events (n = 0, 10) |
| `500000 + n` | common event `n`, as the target of code 210 | m1-common-events (n = 0) |

Further codes are added here as fixtures cover them.
