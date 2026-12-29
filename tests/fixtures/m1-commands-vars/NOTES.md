# m1-commands-vars

Variable, string, condition, choice and DB commands, one map event per group. Made in the same
working project as `m1-common-events` (its data plus six map events); databases, tilesets and
the system DB are unchanged.

## Editor

- WOLF RPG Editor 2.2961, Japanese original (see `m0-hello/NOTES.md`).
- Created 2026-12-29. Game title `fixture-m1-commands-vars` (export dialog).
- `Game.dat` is re-scrambled on every save; never compare it byte for byte.
- `CommonEvent.dat` is identical to `m1-common-events`. An intermediate save had `ce_always`'s
  trigger byte at `0x03` instead of `0x23` (operator changed while the start condition was
  parallel-always); the author restored it by switching to parallel, setting the operator and
  switching back. The author also observed that the game ignores the operator with
  parallel-always.

## Content

Map events 5–10 on `Map000`, all triggered by the confirm key, one page each. Settings as
entered (stated by the author) and the values on disk. Events 0–4 are unchanged from
`m1-common-events`.

The editor's dropdowns, in order (stated by the author):

- Assignment operators: equal, add, subtract, multiply, divide, modulo, lower bound, upper
  bound, absolute value, angle ×10 from slope X and Y, sin ×1000 from angle ×10, cos ×1000 from
  angle ×10.
- Calculation operators: add, subtract, multiply, divide, modulo, bitwise AND, random.
- Set variable+ character fields: the 5th is 地面からの高さ (height above ground, in pixels), the
  6th is the direction.

### 5 `ev_set` (2, 0): set variable (121)

| # | Editor | Ints after the code |
|---|---|---|
| 1 | V0 = 5 | `2000000, 5, 0, 0` |
| 2–12 | V0 [each other assignment operator, in dropdown order] 2 | `2000000, 2, 0, op << 8` with op `1`…`8`, `0xF9` (angle), `0xA`, `0xB` |
| 13–19 | V1 = V0 [each calculation operator, in dropdown order] 4 | `2000001, 2000000, 4, op << 12` with op `0`…`6` |
| 20 | V2 = 1 random 6 | `2000002, 1, 6, 0x6000` |
| 21, 22 | this event's self variables 0 and 9 = 1 | `1100000, 1, 0, 0`; `1100009, 1, 0, 0` |
| 23 | system variable 0 = 1 | `9000000, 1, 0, 0` |
| 24 | V[V0] = 1 ("variable in variable" on the target) | `2000000, 1, 0, 0x10` |

### 6 `ev_str` (3, 0): set string (122)

| # | Editor | Ints after the code | Strings |
|---|---|---|---|
| 1 | S0 = `hello` | `3000000, 0` | `hello` |
| 2 | S0 += `!` | `3000000, 0x100` | `!` |
| 3 | S1 = S0 | `3000001, 1, 3000000` | |
| 4 | S2 = V0 as text | `3000002, 2, 2000000` | |

### 7 `ev_plus` (4, 0): set variable+ (124)

| # | Editor | Ints after the code |
|---|---|---|
| 1 | V4 = hero's X | `2000004, 0x1000, -2, 0` |
| 2 | V5 = this event's height above ground (5th field) | `2000005, 0x1000, -1, 4` |

### 8 `ev_cond` (5, 0): conditions (111, 112)

1. Number condition, else ticked: V0 > 1 (`c1`), V0 ≥ 2 (`c2`), V0 = 3 (`c3`), else (`else`).
   Ints `0x13, 2000000, 1, 0, 2000000, 2, 1, 2000000, 3, 2`.
2. Number condition: V0 ≤ 4 (`c4`), V0 < 5 (`c5`), V0 ≠ 6 (`c6`). Ints `3, 2000000, 4, 3,
   2000000, 5, 4, 2000000, 6, 5`.
3. Number condition: V0 & 7 (`c7`). Ints `1, 2000000, 7, 6`.
4. String condition on S0, else ticked: equals `hello` (`sc1`), contains `ell` (`sc2`), not
   equal `bye` (`sc3`), starts with `hell` (`sc4`), else (`else`). Ints `0x14, 3000000,
   0x202DC6C0, 0x102DC6C0, 0x302DC6C0`; strings `hello`, `ell`, `bye`, `hell`.

Each branch is `401 n` (n from 1), the else branch `420 0`, the end `499`; branch bodies are one
indent deeper and end with code 0.

### 9 `ev_choice` (6, 0): choices (102)

1. Choices `A`, `B`, `C`, cancel = its own branch: `102 3`, branches `401 2`, `401 3`, `401 4`,
   `421 0` (`canceled`), `499`.
2. Choices `X`, `Y`, cancel = same as choice 2: `102 0x32`, branches `401 2`, `401 3`, `499`.

### 10 `ev_db` (7, 0): DB management (250)

| # | Editor | Ints after the code | Strings |
|---|---|---|---|
| 1 | V6 = user DB `items` [1 `shield`] `price` | `0, 1, 1, 0x1200, 2000006` | 4 empty |
| 2 | variable DB `party` [0 `hero`] `hp` = V6 | `0, 0, 1, 0, 2000006` | 4 empty |
| 3 | V6 = user DB by name `items` / `potion` / `price` | `0, 2, 1, 0x071200, 2000006` | `""`, `items`, `potion`, `price` |
| 4 | number of data in `items` into V7-0 (the author found no plain V7 in that list) | `0, -1, 0, 0x011200, 2700000` | `""`, `items`, `""`, `""` |

## What this fixture established

- Set variable (121): ints = target, operand 1, operand 2, flags. Flags byte 1 low nibble =
  assignment operator in dropdown order (`0` = … `0xB` cos), except angle = `0xF9`; high
  nibble = calculation operator in dropdown order (`0` + … `5` &, `6` random range). Byte 0
  `0x10` = "variable in variable" on the target. Constant operands need no flag.
- Variable references: `1100000 + n` this event's self variable, `9000000 + n` system variable,
  `3000000 + n` string variable, `2000000 + 100000·k + n` = spare variable set `k`, variable `n`
  (`V7-0` = `2700000`).
- Set string (122): ints = target, flags (low byte = source: `0` text in the strings, `1`
  string variable, `2` number as text; byte 1 = operator: `0` =, `1` +=), then the source
  variable.
- Set variable+ (124): `0x1000` = character; `-2` hero, `-1` this event; field index `0` = X,
  `4` = height above ground (`5` = direction per the editor's order, not saved).
- Number condition (111): first int low nibble = branch count, `0x10` = else; per branch
  variable, value, operator with `0` >, `1` ≥, `2` =, `3` ≤, `4` <, `5` ≠, `6` &.
- String condition (112): first int as in 111; per branch one int = variable | operator << 28
  (`0` equals, `1` not equal, `2` contains, `3` starts with); compared texts in the strings.
- Branch commands: `401 n` branch, `420 0` else, `421 0` cancel, `499` end. Condition branches
  count from 1, choice branches from 2.
- Choices (102): low nibble = choice count, high nibble = cancel (`0` own branch, `3` = choice
  2); labels in the strings.
- DB management (250): ints = type, data, field, flags, variable. Flags byte 1: `0x02` user DB,
  `0x00` variable DB; `0x10` = DB into variable (clear = variable into DB). Byte 2 = names
  used (`0x01` type, `0x02` data, `0x04` field), names in strings 2–4. Data `-1` with field
  `0` = number of data (the editor's "count" option).
- m1-routes' move-command flags: the dialog's checkboxes are wait until completed, repeat,
  skip if unable to move; the author ticked the first and third, so `0x04` wait, `0x01`
  repeat, `0x02` skip (`0x06`).

## Open questions

Tracked as in [docs/M1_BACKLOG.md](../../../docs/M1_BACKLOG.md#open-questions): status tag
(**open** / **partial** / **reference**), sub-bullets newest last with their source. When one is
solved, it moves to "What this fixture established" (or to the fixture that solved it) and to the
backlog's Resolved section.

- **open** Why angle is stored as `0xF9` (high nibble F instead of a calculation operator).
  - Seen (this fixture): only angle has it; it takes slope X and Y as its operands.
- **reference** Set variable flags `0x01` round million, `0x02` real-number calc, `0x04` /
  `0x08` constant operands, `0x20` / `0x40` "variable in variable" on the operands; byte 2
  `0x01` range target.
  - Reference (WodiLib).
  - Next: a follow-up with those checkboxes ticked.
- **partial** Set string sources and operators beyond `=` / `+=` and text / string variable /
  number.
  - Reference (WodiLib): operators `2` copy first line … `0xB` cut after.
- **partial** Choice branch numbering from 2, and cancel settings other than `0` and `3`.
  - Reference (WodiLib): cancel `0x10` = cannot cancel, `0x20` + n = choice n.
- **partial** DB management: the system DB code, the other flag bits, and why V7 was not
  offered as the count destination.
  - Reference (WodiLib): system DB `0x01`.
