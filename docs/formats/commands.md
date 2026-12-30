# Event commands

Used by map event pages (`.mps`) and common events (`CommonEvent.dat`; same layout, verified on
the sample game's 25,611 common-event commands).
Parser: `crates/wolf-formats/src/command.rs`.

Other community references, not yet used here: [references.md](references.md). WodiLib and
wolf-rpg-formats describe most command codes; check them first when naming a new code.

Open questions about commands: [M1_BACKLOG.md](../M1_BACKLOG.md#commands-formatscommandsmd); a
row whose status is "reference" links there.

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

"Reference" in a row means the meaning comes only from WodiLib (MIT, reference only); everything
else is verified in the named fixture, with the settings stated by the author.

| Code | Ints after code | Strings | Meaning | Fixture |
|---|---|---|---|---|
| 0 | none | none | end of list (blank last line in the editor; also ends every branch and loop body) | m0-hello |
| 99 | 1: `0` | none | checkpoint; every checkpoint stores `0` ([open](../M1_BACKLOG.md#commands-formatscommandsmd)) | m1-commands-flow |
| 101 | none | 1: text | show message | m0-hello |
| 102 | 1: choice settings | labels | choices; see [Choices](#choices-102) | m1-commands-vars |
| 103 | none | 1: text | comment | m1-commands-flow |
| 106 | none | 1: text | debug text | m1-commands-flow |
| 107 | none | none | clear debug text | m1-commands-flow |
| 111 | condition settings, then 3 per branch | none | number condition; see [Conditions](#conditions-111-112) | m1-commands-vars |
| 112 | condition settings, then 1 per branch | compared texts | string condition; see [Conditions](#conditions-111-112) | m1-commands-vars |
| 121 | 4: target, operand 1, operand 2, flags | none | set variable; see [Set variable](#set-variable-121) | m1-routes, m1-common-events, m1-commands-vars |
| 122 | 2 or 3: target, flags, source variable | text source | set string; see [Set string](#set-string-122) | m1-commands-vars |
| 124 | 4: target, kind, subject, field | none | set variable+; `0x1000` = character info, subject `-2` hero / `-1` this event, field `0` X, `4` height above ground | m1-commands-vars |
| 170 | none | none | loop; body one indent deeper, ending with `0`, then `498` | m1-commands-flow |
| 171 | none | none | break loop | m1-commands-flow |
| 172 | none | none | exit event | m1-commands-flow |
| 173 | 2: target, fade frames | none | erase event; target `-2` = this event, otherwise the map event ID | m0-hello, m1-commands-flow |
| 174 | none | none | return to title | m1-commands-flow |
| 175 | none | none | end game | m1-commands-flow |
| 176 | none | none | continue loop | m1-commands-flow |
| 179 | 1: count | none | loop N times; the count is a constant or a variable reference (`2000001` = V1); body as for 170 | m1-commands-flow |
| 180 | 1: frames | none | wait | m1-commands-flow |
| 201 | 1: target | none | move event; target `-2` = the hero (verified in the editor); terminator 1 and a route follow | m1-routes |
| 202 | none | none | wait for movement | m1-commands-flow |
| 210 | 1: common event, then the call arguments (below) | 2: `""`, string argument | call common event (by number); `500000 + id` = common event `id` | m1-common-events |
| 211 | 2: common event, `0` | none | reserve common event; `500000 + id`; the editor greys out the arguments ([open](../M1_BACKLOG.md#commands-formatscommandsmd)) | m1-commands-flow |
| 212 | none | 1: label name | label | m1-commands-flow |
| 213 | none | 1: label name | jump to label | m1-commands-flow |
| 250 | 5: type, data, field, flags, variable | 4: `""`, type, data, field names | DB management; see [DB management](#db-management-250) | m1-commands-vars |
| 300 | `0`, then the call arguments (below) | 2: common event name, string argument | call common event by name | m1-common-events |
| 401 | 1: branch number | none | branch of a condition (from 1) or a choice (from 2) | m1-commands-vars |
| 420 | 1: `0` | none | else branch | m1-commands-vars |
| 421 | 1: `0` | none | cancel branch of a choice | m1-commands-vars |
| 498 | none | none | loop end, at the loop's own indent | m1-commands-flow |
| 499 | none | none | end of the branches | m1-commands-vars |

Branches: the condition or choice command, then for each branch a `401`/`420`/`421` line at the
same indent, its body one indent deeper ending with code 0, and `499` after the last branch.

### Set variable (121)

Ints: target, operand 1, operand 2, flags. Flags, by byte:

| Byte | Bits | Meaning | Status |
|---|---|---|---|
| 0 | `0x10` | "variable in variable" on the target (V[V0]) | verified |
| 0 | `0x01` round million, `0x02` real-number calc, `0x04`/`0x08` operand 1/2 is a constant, `0x20`/`0x40` "variable in variable" on operand 1/2 | | reference ([open](../M1_BACKLOG.md#commands-formatscommandsmd)) |
| 1 | low nibble | assignment operator, in the editor's order: `0` =, `1` +=, `2` −=, `3` ×=, `4` ÷=, `5` %=, `6` lower bound, `7` upper bound, `8` absolute value, `0xA` sin ×1000, `0xB` cos ×1000; angle ×10 from slope X, Y is stored as `0xF9` (whole byte) | verified |
| 1 | high nibble | calculation operator between the operands: `0` +, `1` −, `2` ×, `3` ÷, `4` %, `5` bitwise AND, `6` random (operand 1 to operand 2) | verified |
| 2 | `0x01` | range target | reference ([open](../M1_BACKLOG.md#commands-formatscommandsmd)) |

Constant operands below the variable ranges need no flag (`V0 = 5` is `2000000, 5, 0, 0`).

### Set string (122)

Ints: target string variable, flags, then the source variable when the source is a variable.
Flags low byte = source: `0` text (in the strings), `1` string variable, `2` number variable as
text. Byte 1 = operator: `0` =, `1` += (verified); reference: `2` copy first line … `0xB` cut
after.

### Conditions (111, 112)

First int: low nibble = branch count, `0x10` = else branch.

- Number condition (111): per branch three ints: variable, value, operator. Operators: `0` >,
  `1` ≥, `2` =, `3` ≤, `4` <, `5` ≠, `6` bitwise AND (all verified). The same codes are used,
  shifted to the high nibble, by map page conditions and common-event start conditions.
- String condition (112): per branch one int: variable | operator << 28; the compared texts are
  the strings, in branch order. Operators: `0` equals, `1` not equal, `2` contains, `3` starts
  with (verified).

### Choices (102)

One int: low nibble = number of choices, high nibble = cancel behavior: `0` = its own branch
(a `421` branch follows the choices), `3` = same as choice 2 (verified); reference: `1` cannot
cancel, `n + 1` = same as choice `n`. Labels are the strings. Choice branches are numbered
from 2 (`401 2` = first choice).

### DB management (250)

Ints: type, data, field, flags, variable. Strings: an empty first string, then the type, data
and field names when used.

| Byte | Bits | Meaning | Status |
|---|---|---|---|
| 1 | low nibble | DB: `0` variable DB, `1` system DB (m1-database-2), `2` user DB | verified |
| 1 | `0x10` | DB → variable (clear: variable → DB) | verified |
| 2 | `0x01` / `0x02` / `0x04` | type / data / field given by name | verified (`0x01`, `0x07`) |

Data `-1` with field `0` (type by name) stored the number of data of `items`: the editor's
"number of data" option.

### Call arguments (210 and 300)

Seen with one call of `ce_args` (3 integer arguments, 1 string argument, return value stored):
ints `0x01001013, 3, 0, 0, 0, 2000001` for count = 3, kind = 0, item = 0, label = `abc`,
result into normal variable 1. Byte 0 `0x13` = string count << 4 | integer count (verified);
`3, 0, 0` are the integer arguments; `2000001` the return destination. Reference: byte 1 bit
`0x10 << n` = string argument `n` is literal text (then its int slot is `0`, the `0` before
`2000001`), otherwise a string-variable reference in that slot; byte 3 `1` = return value
stored.

## Event and variable references

| Value | Meaning | Source |
|---|---|---|
| `-1` | this event, as a set variable+ subject | m1-commands-vars |
| `-2` | the hero, as a move event target or set variable+ subject; this event, as the erase event target | m1-routes, m1-commands-vars, m1-commands-flow |
| `500000 + n` | common event `n`, as the target of code 210 | m1-common-events (n = 0) |
| `1000000 + 10·e + n` | self variable `n` of map event `e` (reference) | |
| `1100000 + n` | this event's self variable `n` (0–9) | m1-commands-vars (n = 0, 9) |
| `1600000 + n` | common self variable `n` (コモンセルフ変数), inside a common event | m1-common-events (n = 0, 10) |
| `2000000 + n` | normal variable `n` (通常変数) | m1-routes (n = 0) |
| `2000000 + 100000·k + n` | spare variable set `k` (1–9), variable `n` (`V7-0` = `2700000`) | m1-commands-vars (k = 7) |
| `3000000 + n` | string variable `n` | m1-commands-vars (n = 0–2) |
| `9000000 + n` | system variable `n` | m1-commands-vars (n = 0) |

Reference only (WodiLib): `8000000 + n` random 0..n, `9100000+` event info, `9180000+` hero
info, `9180010+` party member info, `9190000+` this event's info, `9900000 + n` system string,
`15000000+` another common event's self variable, `1000000000+` user DB, `1100000000+`
variable DB, `1300000000+` system DB.

Further codes are added here as fixtures cover them.
