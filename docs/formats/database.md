# Databases (`BasicData/*.project`, `BasicData/*DataBase.dat`)

Parser: `crates/wolf-formats/src/database.rs`.

Three databases, each two files:

| Files | Editor name |
|---|---|
| `DataBase.project` / `.dat` | user DB (ユーザーデータベース) |
| `CDataBase.project` / `.dat` | variable DB (可変データベース) |
| `SysDatabase.project` / `.dat` | system DB (システムデータベース) |

`.project` holds the schema (names and field settings); `.dat` holds the values. Types, fields
and rows are matched **by position** between the two files.

`SysDataBaseBasic.dat` / `.project` (dated 2006 in the editor's template) use an older layout this
parser does not read; the PC runtime starts without them (m0-hello NOTES.md).

## Sources and verification

| Source | Use |
|---|---|
| [wolfrpg-map-parser 0.6.0](https://github.com/G1org1owo/wolfrpg-map-parser) (MIT, community), `src/db_parser/` | field order; read as reference only, no code copied |
| `tests/fixtures/m0-hello` (editor 2.2961) | empty user/variable DBs (byte-exact), full system DB |
| `tests/fixtures/m1-database` (editor 2.2961) | user and variable DB values, special settings, defaults, data-ID settings, with the editor settings recorded in its NOTES.md |
| `tests/fixtures/m1-database-2` (editor 2.2961) | DB references to every DB, file load with the checkbox ticked, data-ID settings `2`, `10000 + t`, `20000 + t` |
| editor sample game `Data_Sample/BasicData` (2.2961, local only) | all three DBs parse to the last byte; type, field and row counts agree between `.project` and `.dat` for all 66 types |

Other community references, not yet used for this file: [references.md](references.md).

Open questions about this format: [M1_BACKLOG.md](../M1_BACKLOG.md#databases-formatsdatabasemd);
rows whose status is not "verified" link there.

All integers little-endian. Strings: `u32` length including NUL, then bytes.

## `.project`

No signature.

| Size | Field | Status | Notes |
|---|---|---|---|
| u32 | type count | verified | |
| per type | | | |
| string | type name | verified | e.g. `技能`, `マップ設定` |
| u32 + strings | field names | verified | |
| u32 + strings | data (row) names | verified | |
| string | note | verified | the type memo |
| u32 + bytes | special-setting block | verified | always 100 bytes, one per possible field slot; unused slots are 0. Values below |
| u32 | count = field count | verified | |
| field count × 5 bytes | per-field record | verified size ([open](../M1_BACKLOG.md#databases-formatsdatabasemd)) | `01 00 00 00 00` for every field seen (m1-database, m1-database-2, all 1,613 sample-game fields). The community parser reads this as an opaque blob with its own count; WodiLib reads it as the field memo, but the 2.2961 editor shows no per-field memo box |
| u32 | count = field count | verified | the community parser discards it; equal to the field count in every type |
| per field: u32 + strings | string arguments | verified | by special setting, below |
| u32 | count = field count | verified | |
| per field: u32 + i32s | int arguments | verified | by special setting, below |
| u32 | count = field count | verified | |
| per field: i32 | default value | verified | string fields store 0 |

### Special settings (特殊設定)

Verified with m1-database and m1-database-2; the sample game uses only these four values.

| Byte | Editor setting | String args | Int args |
|---|---|---|---|
| `0` | none | `[]` | `[]` |
| `1` | file load (ファイル読み込み) | `[folder]`, e.g. `Picture` | `[0]` with the "skip folder name on save" checkbox unticked, `[1]` ticked |
| `2` | DB reference (DBの指定) | `[]`, or three empty strings with the options ticked | `[db, type, options]`. `db`: `0` system DB, `1` user DB, `2` variable DB, `3` common event (type `0`). `options` `1` = the extra `-1`..`-3` options are added (all verified) |
| `3` | manual choices (選択肢を手動生成) | choice labels | choice values, same order |

The parser rejects a per-field count that differs from the field count, so a misread is
reported instead of shifting every later field.

## `.dat`

| Size | Field | Status | Notes |
|---|---|---|---|
| 10 | signature `00 57 00 00 4F 4C 00 46 4D 00` | verified | |
| u8 | version byte | verified | `C1` in 2.2961 |
| u32 | table count | verified | equals the `.project` type count |
| per table | | | |
| i32 | (field) | unknown ([open](../M1_BACKLOG.md#databases-formatsdatabasemd)) | `-2` in every table |
| u32 | data-ID setting (データIDの設定方法) | partly verified ([open](../M1_BACKLOG.md#databases-formatsdatabasemd)) | `0` default; `1` sync with the first string field; `2` same as the previous type; `10000 + t` system DB type `t`; `20000 + t` user DB type `t` (verified). Reference (WodiLib): `30000 + t` variable DB, also seen in the sample game |
| u32 | field count | verified | |
| field count × u32 | field codes | verified | `1000 + i` = the i-th integer of the row, `2000 + i` = the i-th string |
| u32 | row count | verified | equals the `.project` data name count |
| per row | int count × i32, then string count × string | verified | all integers first, then all strings; fields pick values by their code |
| u8 | end byte | verified | same as the version byte (`C1`) |

## Row names

With data-ID setting `1` the editor shows the first string field as row names, but the
`.project` row names are not reliably updated (m1-database: empty for `items`, filled for
`party`; m1-database-2: filled for `refs`). Readers take them from the first string field (`TableData::row_name`).
