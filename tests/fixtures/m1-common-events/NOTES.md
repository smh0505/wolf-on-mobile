# m1-common-events

Common events with arguments, special settings, defaults, start conditions, list colors, a memo
and a return value, called from a map event by name and by number. Made from a copy of
`m1-database`' data; databases, tilesets and the system DB are unchanged from it.

## Editor

- WOLF RPG Editor 2.2961, Japanese original (see `m0-hello/NOTES.md`).
- Created 2026-12-28. Game title `fixture-m1-common-events` (export dialog).
- `Game.dat` is re-scrambled on every save; never compare it byte for byte.

## Content

Settings as entered in the editor (stated by the author), and what they produce on disk.
Common events 3–10 are empty slots the editor keeps.

### Common event 0 `ce_args`

- Start condition: triggered (call only). List color: red. Memo: `memo text`.
- Arguments:

| Slot | Name | Kind | Special setting (editor) | On disk: byte, string args, int args | Default |
|---|---|---|---|---|---|
| int 1 (slot 0) | `count` | number | none | `0`, `[]`, `[]` | `7` |
| int 2 (slot 1) | `kind` | number | manual choices: 0 = 赤, 1 = 青 | `2`, `[赤, 青]`, `[0, 1]` | `1` |
| int 3 (slot 2) | `item` | number | DB reference: user DB type 0 `items`, "-1 to -3" options ticked; label `none` for -1, -2 and -3 left blank | `1`, `[none, "", ""]`, `[1, 0, 1]` | `0` |
| str 1 (slot 5) | `label` | string | none (the editor has no default for string arguments) | `0`, `[]`, `[]` | — |

- Return value: name `result`, from common self variable 10.
- Common self variable names typed by the author: 0 `first`, 10 `result_var`. The editor
  filled 1 `kind`, 2 `item` and 5 `label` from the argument names: it fills an empty self
  variable name from the argument (or return value) of the same slot.
- Commands: one variable operation on common self variables 10 and 0.

### Common event 1 `ce_auto`

- Start condition: parallel, condition normal variable 0 ≥ 1. List color: blue.
- Commands: message `auto`.

### Common event 2 `ce_always`

- Start condition: parallel always; the editor greys out the condition fields but keeps the
  operator set earlier (here `2`, =). Color: black (default).
- Commands: message `always`.

### Map event 4 `ev_call` (Map000, tile 19,0, confirm key)

1. Call common event by name: `ce_args`, count = 3, kind = 0, item = 0, label = `abc`, return
   value into normal variable 1.
2. The same call by number (common event 0).

The editor's lists, in order (stated by the author):

- Start conditions: triggered, auto-run, parallel, parallel-always.
- Colors: black, red, blue, green, purple, yellow, grey.

## What this fixture established

- Trigger byte: low nibble = start condition in the editor's order (`0`, `2`, `3` saved);
  high nibble = condition operator with the map page codes (`1` = ≥). With parallel-always
  the stored operator is kept but ignored: the author saw the game behave the same with every
  operator (confirmed while making m1-commands-vars).
- Argument slots 0–4 are integer arguments, 5–9 string arguments; 5 defaults, integers only.
- Argument special settings: `0` none, `1` DB reference, `2` manual choices (database fields
  use `2` and `3` for these).
- DB-reference argument int args `[1, 0, 1]`: `1` = user DB, type 0, `1` = "-1 to -3" options;
  string args are the labels of those options.
- Colors are the editor list index (red `1`, blue `2`, black `0`; an intermediate save had
  purple `4`).
- The memo is the second string after the commands; the first (description) stays empty.
- Common self variable `n` is referenced as `1600000 + n`.
- Variable command (121) `1600010, 1600000, 1, 0` = common self 10 = common self 0 + 1
  (operator codes verified later in m1-commands-vars).
- Code 210 = call common event by number, target `500000 + id`; code 300 = call by name, the
  name in the first string. Both take the same argument ints.

## Open questions

Tracked as in [docs/M1_BACKLOG.md](../../../docs/M1_BACKLOG.md#open-questions): status tag
(**open** / **partial** / **reference**), sub-bullets newest last with their source. When one is
solved, it moves to "What this fixture established" (or to the fixture that solved it) and to the
backlog's Resolved section.

- **reference** Start condition `1` (auto-run), colors 3, 5, 6 and condition operators other
  than `1` / `2`.
  - Seen (this fixture): the editor's lists, in order (stated by the author).
  - Reference (djytw, WodiLib): same codes.
  - Next: a later fixture that saves them.
- **partial** DB-reference argument codes.
  - Verified (this fixture): `1` = user DB, third value `1` = "-1 to -3" options.
  - Reference (WodiLib): `0` system DB, `2` variable DB, `3` common event.
  - Next: database follow-up fixture.
- **partial** Call-argument flags of 210/300 and the `0` before the return destination.
  - Verified (this fixture): low byte `0x13` = 3 integer + 1 string argument.
  - Reference (WodiLib): byte 1 `0x10` = string argument 1 is literal text, so its int slot
    is `0`; byte 3 `1` = return value stored.
  - Next: a call passing a string variable, and one without a return value.
