# m1-database-2

Follow-up to `m1-database`: DB references to every DB, the "skip folder name on save" checkbox,
the remaining data-ID settings and a DB management command on the system DB. Made in the same
working project as `m1-commands-vars` (its data plus user DB types 3–6, map event 11 and two
more normal variable names). Common events, the variable DB, tilesets and the map tree are
unchanged.

## Editor

- WOLF RPG Editor 2.2961, Japanese original (see `m0-hello/NOTES.md`).
- Created 2026-12-29. Game title `fixture-m1-database-2` (export dialog).
- `Game.dat` is re-scrambled on every save; never compare it byte for byte.
- The author found no memo box for a single field in this editor version; the text
  `field memo` was typed in the type memo of `refs` instead.
- An intermediate save had `sync_var` synced with user DB type 0 (setting `20000`, like
  `shops`); the author changed it to user DB type 3 to check the type number.

## Content

Settings as entered in the editor (stated by the author), and what they produce on disk.
User DB types 0–2 (`items`, `shops`, `plain`) are unchanged from `m1-database`.

### User DB type 3 `refs`

Type memo `field memo`. Data-ID setting: sync with the first string field (on disk `1`); the
only row is named `hello.png`, the value of `icon2`, its first string field.

| # | Field | Type | Special setting (editor) | On disk: flag byte, string args, int args | Row 0 value (editor) |
|---|---|---|---|---|---|
| 0 | `ref_sys` | number | DB reference: system DB, type 0 | `2`, `[]`, `[0, 0, 0]` | `0` (system DB type 0, data 0 `<Enter map name>`) |
| 1 | `ref_ce` | number | DB reference: common events | `2`, `[]`, `[3, 0, 0]` | `1` (common event 1 `ce_auto`) |
| 2 | `ref_user_opt` | number | DB reference: user DB, type 0 (`items`), "-1 to -3" options ticked | `2`, `["", "", ""]`, `[1, 0, 1]` | `2` (`potion`) |
| 3 | `icon2` | string | file load, folder `Picture`, "skip folder name on save" ticked | `1`, `[Picture]`, `[1]` | `hello.png` |

### User DB types 4–6: data-ID settings

One unnamed string field and one row each.

| Type | Data-ID setting (editor) | On disk |
|---|---|---|
| 4 `same_prev` | same as the previous type | `2` |
| 5 `sync_var` | sync with user DB type 3 (`refs`) | `20003` |
| 6 `sync_sys` | sync with system DB type 0 | `10000` |

### System DB

Type 14 通常変数名 (normal variable names) has 9 rows instead of 7: the author added V7 and V8
(names left empty).

### Map events

| Event | Change | Commands |
|---|---|---|
| 10 `ev_db` (7, 0) | last command's target changed from V7-0 to V7 | `250 0, -1, 0, 0x011200, 2000007`, strings `"", items, "", ""` |
| 11 `ev_sysdb` (8, 0), new | system DB type 1, data 2, field 0 into V8 | `250 1, 2, 0, 0x1100, 2000008`, strings all empty |

## What this fixture established

- DB-reference int args `[db, type, options]` on a field: `db` `0` system DB, `1` user DB,
  `2` variable DB (m1-database), `3` common event (type `0`). `options` `1` = "-1 to -3"
  options ticked; the field then stores three empty string args.
- File load: int arg `1` with "skip folder name on save" ticked (`0` unticked, m1-database).
- Data-ID settings: `2` same as the previous type, `10000 + t` system DB type `t`,
  `20000 + t` user DB type `t` (seen with `t` = 0 and 3).
- With setting `1`, the `.project` row name of `refs` is filled (`hello.png`), unlike `items`
  in m1-database; readers still take row names from the first string field.
- DB management (250): flags byte 1 low nibble `1` = system DB.
- The type memo of `refs` is in the same place as `items note` (the type's note); the
  per-field 5-byte record is still `01 00 00 00 00`.
- The editor stores normal-variable names as system DB type 14 rows and adds rows as more
  variables are made available.

## Open questions

Tracked as in [docs/M1_BACKLOG.md](../../../docs/M1_BACKLOG.md#open-questions): status tag
(**open** / **partial** / **reference**), sub-bullets newest last with their source.

- **reference** The per-field 5-byte record.
  - Seen (this fixture): `01 00 00 00 00` for every field; no per-field memo box found in the
    editor (author).
  - Reference (WodiLib): the field memo (項目メモ).
  - Next: check another editor version, or the sample game's records if any differ.
- **reference** Data-ID setting for the variable DB (`30000 + t`).
  - Reference (WodiLib): `30000 + t`.
  - Next: a later fixture syncing a type with variable DB `party`.
