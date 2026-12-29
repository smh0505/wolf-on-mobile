# m1-database

Databases with real values for the M1 database parser: field special settings (特殊設定),
default values and data-ID settings (データIDの設定方法). Made from a copy of `m1-routes`' data;
maps, common events, tilesets and the system DB are unchanged from it.

## Editor

- WOLF RPG Editor 2.2961, Japanese original (see `m0-hello/NOTES.md`).
- Created 2026-12-28. Game title `fixture-m1-database` (export dialog).
- `Game.dat` is re-scrambled on every save; never compare it byte for byte.

## Content

Settings as entered in the editor (stated by the author), and what they produce on disk.

### User DB (`DataBase`)

**Type 0 `items`**, note `items note`, data-ID setting: 最初の文字列データと同期 (sync with the
first string field; changed from the default after the first save).

| # | Field | Type | Special setting (editor) | On disk: flag byte, string args, int args | Default |
|---|---|---|---|---|---|
| 0 | `name` | string | none | `0`, `[]`, `[]` | — |
| 1 | `price` | number | none | `0`, `[]`, `[]` | `50` |
| 2 | `memo` | string | none | `0`, `[]`, `[]` | — |
| 3 | `kind` | number | manual choices: 0 = 武器, 1 = 防具, 2 = 道具 | `3`, `[武器, 防具, 道具]`, `[0, 1, 2]` | `0` |
| 4 | `icon` | string | file load, folder `Picture`; "skip folder name on save" checkbox unticked | `1`, `[Picture]`, `[0]` | — |
| 5 | `link` | number | DB reference: variable DB, type 0 (`party`) | `2`, `[]`, `[2, 0, 0]` | `0` |

| Row | name | price | memo | kind | icon | link |
|---|---|---|---|---|---|---|
| 0 | `sword` | 100 | | 0 | | 0 |
| 1 | `shield` | 80 | | 1 | | 0 |
| 2 | `potion` | 15 | `回復薬` | 2 | | 1 |

Row names in `.project` are empty, although the setting shows the `name` column as row names in
the editor (see below).

**Type 1 `shops`**, data-ID setting: sync with a selected type of a selected DB, here user DB
type 0 `items` (its row names). One number field `stock`; rows 1, 1, 5. On disk: data-ID setting
`20000`.

**Type 2 `plain`**, default data-ID setting (on disk `0`). Fields `aaa` (string), `bbb`
(number); one row, empty values. Baseline for comparison.

### Variable DB (`CDataBase`)

**Type 0 `party`**, data-ID setting left at its default, 最初の文字列データと同期 (on disk `1`).
Fields `name` (string), `hp` (number). Rows `hero` 100, `mage` 60; row names in `.project`
are `hero` and `mage`.

## What this fixture established

- The type's field flag block holds one **special setting** byte per field: `0` none, `1` file
  load, `2` DB reference, `3` manual choices.
- Field arguments by special setting:
  - manual choices: string args = labels, int args = their values;
  - file load: string args = `[folder]`, int args = `[0]` with the "skip folder name on save"
    checkbox unticked (the ticked value is not yet observed);
  - DB reference: int args `[2, 0, 0]` for variable DB type 0, so `[db, type, ?]` with
    `2` = variable DB. Codes for the user and system DB and the third value are not yet known.
- Default values are stored per field as `i32` (string fields store 0).
- Data-ID setting (`.dat`, second `u32` of each table): `0` default, `1` sync with the first
  string field, `20000 + t` sync with type `t` of a selected DB (user DB here; how other DBs are
  encoded is not yet known).
- With setting `1`, the `.project` row names are **not** reliably updated (empty in `items`,
  filled in `party`): a reader must take row names from the first string field, not from
  `.project`.
- Each field's 5-byte record is `01 00 00 00 00` for every field here.

## Open questions

Tracked as in [docs/M1_BACKLOG.md](../../../docs/M1_BACKLOG.md#open-questions): status tag
(**open** / **partial** / **reference**), sub-bullets newest last with their source. When one is
solved, it moves to "What this fixture established" (or to the fixture that solved it) and to the
backlog's Resolved section.

- **partial** DB-reference codes for the user and system DB; the third int argument.
  - Verified (this fixture): `2` = variable DB.
  - Verified (m1-common-events): `1` = user DB and third value `1` = "-1 to -3" options, for a
    common-event argument.
  - Reference (WodiLib): `0` system DB, `3` common event; fields use the same codes.
  - Next: database follow-up: field references to the user and system DB, option ticked.
- **reference** Data-ID settings for other DBs and the remaining options (`2`, `30000` in the
  sample game).
  - Reference (WodiLib): `2` = same as the previous type; `10000 + t` system DB, `20000 + t`
    user DB (verified here), `30000 + t` variable DB.
  - Next: database follow-up.
- **reference** The per-field 5-byte record.
  - Seen (this fixture): always `01 00 00 00 00`.
  - Reference (WodiLib): the field memo (項目メモ), an empty string here.
  - Next: database follow-up with a memo on one field.
- **open** The int argument of a file-load field with "skip folder name on save" ticked.
  - Verified (this fixture): `0` when unticked.
  - Next: database follow-up.
