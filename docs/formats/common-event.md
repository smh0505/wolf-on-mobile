# Common events (`BasicData/CommonEvent.dat`)

Parser: `crates/wolf-formats/src/common_event.rs`.

## Sources and verification

| Source | Use |
|---|---|
| [djytw/wolf-rpg-formats](https://github.com/djytw/wolf-rpg-formats) `commonevent_dat.ksy` (MIT, community) | field order, markers, meanings marked "reference"; read as reference only, no code copied |
| `tests/fixtures/m0-hello` (editor 2.2961) | 11 empty common events (the editor keeps the slots after the defaults are deleted), byte-exact to the end |
| `tests/fixtures/m1-common-events` (editor 2.2961) | arguments, special settings, defaults, start conditions, colors, memo, return value, self variable names; settings stated by the author (see its NOTES.md) |
| editor sample game `Data_Sample/BasicData/CommonEvent.dat` (2.2961, local only) | all 225 common events and 25,611 commands parse to the last byte; value statistics below marked "sample" |

Other community references: [references.md](references.md). Status "reference" means the
meaning comes only from the community description; "verified" means checked in a fixture.

Open questions about this format:
[M1_BACKLOG.md](../M1_BACKLOG.md#common-events-formatscommon-eventmd); rows whose status is not
"verified" link there.

All integers little-endian. Strings: `u32` length including NUL, then bytes. Commands use the
generic layout in [commands.md](commands.md).

## File

| Size | Field | Status | Notes |
|---|---|---|---|
| 6 | `00 57 00 00 4F 4C` | verified | |
| u8 | version marker | verified (2.x) | `00` in 2.x; `55` in 3.x per the reference. The parser reports any other value as unsupported |
| 3 | `46 43 00` | verified | |
| u8 | version byte | verified | `8F` in 2.2961 |
| u32 | common event count | verified | the editor writes empty slots too |
| per common event | see below | | |
| u8 | end byte | verified | same as the version byte |

## Common event

| Size | Field | Status | Notes |
|---|---|---|---|
| u8 | `8E` start marker | verified | |
| u32 | ID | verified | equals the position |
| u8 | trigger byte | verified | low nibble = start condition, in the editor's order: `0` triggered (call only), `1` auto-run, `2` parallel, `3` parallel always (`0`, `2`, `3` verified; sample: `0` ×222, `3` ×3). High nibble = condition operator, same codes as the condition commands (see [commands.md](commands.md#conditions-111-112)): `1` = ≥ verified. With `3` the editor greys out the condition fields but keeps whatever operator was set before (`2` in m1-common-events, `0` in an intermediate save), and the game ignores the operator: the author saw the same behavior with every operator. A reader must ignore the condition for `3`. Open parts: [backlog](../M1_BACKLOG.md#common-events-formatscommon-eventmd). |
| i32 | condition variable | verified | `2000000 + n` = normal variable `n`; `2000000` when unused |
| i32 | condition value | verified | |
| u8 | integer argument count | verified | 0–4 in the sample |
| u8 | string argument count | verified | 0–3 in the sample |
| string | name | verified | |
| u32 + commands | command list | verified | ends with code 0 |
| string | description (説明, per WodiLib) | sample ([open](../M1_BACKLOG.md#common-events-formatscommon-eventmd)) | always empty (`01 00 00 00 00`); the 2.2961 editor has no box for it; the ksy reference treats it as 5 constant bytes |
| string | memo | verified | the editor's memo box |
| u8 | `8F` marker | verified | |
| u32 + strings | argument names | verified | 10 slots: 0–4 integer arguments, 5–9 string arguments (same numbers as common self variables 0–9) |
| u32 + bytes | argument special settings | verified | 10 bytes: `0` none, `1` DB reference, `2` manual choices (**different codes from database fields**, where DB reference is `2` and choices `3`) |
| u32 + per slot (u32 + strings) | argument string args | verified | choice labels; for a DB reference, the labels of the `-1`..`-3` options (empty = editor default label) |
| u32 + per slot (u32 + i32s) | argument int args | verified | choice values; for a DB reference `[db, type, extra options]`: `db` `1` = user DB verified (reference: `0` system, `2` variable), `extra options` `1` = `-1`..`-3` offered. Open parts: [backlog](../M1_BACKLOG.md#common-events-formatscommon-eventmd). |
| u32 + i32s | integer argument defaults | verified | 5 values, one per integer slot; string arguments have no default in the editor |
| u8 | `90` marker | verified | |
| u32 | color in the editor list | verified | editor order: 0 black, 1 red, 2 blue, 3 green, 4 purple, 5 yellow, 6 grey (0, 1, 2, 4 saved in the fixture); sample uses 0, 1, 4, 5, 6. Open parts: [backlog](../M1_BACKLOG.md#common-events-formatscommon-eventmd). |
| 100 × string | common self variable names | verified | the editor fills an empty name from the argument name of the same slot (0–9) and from the return value; a name the author typed is kept |
| u8 | `91` marker | verified | |
| string | footer string (WodiLib's name) | sample ([open](../M1_BACKLOG.md#common-events-formatscommon-eventmd)) | always empty; meaning unknown |
| u8 | `92` marker | verified | |
| string | return value name | verified | |
| i32 | return variable | verified | common self variable index (10 in the fixture), `-1` = none; sample uses 0, 9, 10, 11, 30, 90, 99 |
| u8 | `92` marker | verified | |

## Other editor versions

- **1.x (WodiLib, versions 1.20–1.31):** same layout, except that a common event ends right
  after the footer string with `91` instead of `92`, return value name, return variable, `92`
  (return values were added in 2.00). Not implemented: 1.x support is post-1.0 (REQUIREMENTS
  F-8), and we have no 1.x file to verify with.
- **3.x:** version marker `55` (reference); reported as unsupported.
