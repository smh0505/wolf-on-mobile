//! Databases: `DataBase` (user DB), `CDataBase` (variable DB) and `SysDatabase` (system DB).
//!
//! Each database is two files: `<name>.project` holds the schema (type, field and row names,
//! field settings), `<name>.dat` holds the values. Types, fields and rows are matched by
//! position between the two.
//!
//! Layout: docs/formats/database.md. Field order follows the community parser
//! wolfrpg-map-parser 0.6.0 (MIT, <https://github.com/G1org1owo/wolfrpg-map-parser>), checked
//! against tests/fixtures/m0-hello and the editor's sample game (2.2961).

use crate::error::{FormatError, Result};
use crate::reader::Reader;
use crate::string::WolfString;

const DAT_SIGNATURE: &[u8] = &[0x00, 0x57, 0x00, 0x00, 0x4F, 0x4C, 0x00, 0x46, 0x4D, 0x00];

// ---------------------------------------------------------------------------------------------
// .project
// ---------------------------------------------------------------------------------------------

/// Schema of one database (`.project` file).
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize)]
pub struct DatabaseProject {
    /// Types (tables), in order.
    pub types: Vec<TypeSchema>,
}

/// Schema of one database type (table).
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize)]
pub struct TypeSchema {
    /// Type name.
    pub name: WolfString,
    /// Fields (columns), in order.
    pub fields: Vec<FieldSchema>,
    /// Row (data) names, in order.
    pub data_names: Vec<WolfString>,
    /// Note (memo) of the type.
    pub note: WolfString,
    /// Special-setting bytes (特殊設定), one per field slot. The editor writes 100 slots
    /// regardless of the field count (m0-hello and all 66 sample-game types);
    /// [`FieldSchema::special`] decodes the first `fields.len()` of them.
    pub field_flags: Vec<u8>,
}

/// Schema of one field (column).
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize)]
pub struct FieldSchema {
    /// Field name.
    pub name: WolfString,
    /// Special setting (特殊設定), from the type's flag block.
    pub special: SpecialSetting,
    /// Five bytes per field, stored after the flag block (one record per field in all 66
    /// sample-game types). Not yet decoded.
    pub extra: [u8; 5],
    /// String arguments; meaning depends on [`Self::special`] (choice labels, file folder).
    pub string_args: Vec<WolfString>,
    /// Integer arguments; meaning depends on [`Self::special`] (choice values, DB reference
    /// target, file-load option).
    pub int_args: Vec<i32>,
    /// Default value (string fields store 0).
    pub default: i32,
}

/// A field's special setting (特殊設定). Verified with tests/fixtures/m1-database.
#[derive(Debug, Clone, Copy, PartialEq, Eq, serde::Serialize)]
pub enum SpecialSetting {
    /// `0`: none.
    None,
    /// `1`: file load (ファイル読み込み). String args: `[folder]`; int args: `[option]`,
    /// `0` with "skip folder name on save" unticked (ticked value not yet observed).
    FileLoad,
    /// `2`: DB reference (DBの指定). Int args: `[db, type, options]`; `db` 2 = variable DB
    /// (verified), `0` system and `1` user per the community reference. Third value: `1` adds
    /// the `-1`..`-3` options (reference, not yet verified).
    DbReference,
    /// `3`: manual choices (選択肢を手動生成). String args: labels; int args: their values.
    Choices,
    /// Any other byte, kept as is.
    Other(u8),
}

impl SpecialSetting {
    fn from_byte(b: u8) -> Self {
        match b {
            0 => Self::None,
            1 => Self::FileLoad,
            2 => Self::DbReference,
            3 => Self::Choices,
            other => Self::Other(other),
        }
    }
}

/// Parses a database `.project` file.
pub fn parse_database_project(data: &[u8]) -> Result<DatabaseProject> {
    let mut r = Reader::new(data);
    let count = r.count("database type count", 4)?;
    let mut types = Vec::with_capacity(count);
    for _ in 0..count {
        types.push(read_type_schema(&mut r)?);
    }
    if !r.is_at_end() {
        log::warn!(
            "{} trailing bytes in database project at offset {:#x}",
            r.remaining(),
            r.offset()
        );
    }
    Ok(DatabaseProject { types })
}

fn read_strings(r: &mut Reader<'_>, what: &'static str) -> Result<Vec<WolfString>> {
    let n = r.count(what, 4)?;
    (0..n).map(|_| r.string()).collect()
}

/// Reads a `u32` that the editor writes as a per-field list count and checks it.
fn expect_field_count(r: &mut Reader<'_>, what: &'static str, fields: usize) -> Result<()> {
    let offset = r.offset();
    let n = r.u32()?;
    if n as usize != fields {
        return Err(FormatError::InvalidValue {
            what,
            offset,
            value: n.into(),
        });
    }
    Ok(())
}

fn read_type_schema(r: &mut Reader<'_>) -> Result<TypeSchema> {
    let name = r.string()?;
    let field_names = read_strings(r, "field count")?;
    let data_names = read_strings(r, "data name count")?;
    let note = r.string()?;

    let flag_count = r.count("field flag count", 1)?;
    let field_flags = r.bytes(flag_count)?.to_vec();
    let n = field_names.len();
    expect_field_count(r, "field record count", n)?;
    let mut extras = Vec::with_capacity(n);
    for _ in 0..n {
        let mut rec = [0u8; 5];
        rec.copy_from_slice(r.bytes(5)?);
        extras.push(rec);
    }

    expect_field_count(r, "string argument list count", n)?;
    let mut string_args = Vec::with_capacity(n);
    for _ in 0..n {
        string_args.push(read_strings(r, "string argument count")?);
    }
    expect_field_count(r, "int argument list count", n)?;
    let mut int_args = Vec::with_capacity(n);
    for _ in 0..n {
        let k = r.count("int argument count", 4)?;
        int_args.push((0..k).map(|_| r.i32()).collect::<Result<Vec<_>>>()?);
    }
    expect_field_count(r, "default value count", n)?;
    let mut defaults = Vec::with_capacity(n);
    for _ in 0..n {
        defaults.push(r.i32()?);
    }

    let fields = field_names
        .into_iter()
        .zip(string_args)
        .zip(int_args)
        .zip(defaults)
        .zip(extras)
        .enumerate()
        .map(
            |(i, ((((name, string_args), int_args), default), extra))| FieldSchema {
                name,
                special: SpecialSetting::from_byte(field_flags.get(i).copied().unwrap_or(0)),
                extra,
                string_args,
                int_args,
                default,
            },
        )
        .collect();

    Ok(TypeSchema {
        name,
        fields,
        data_names,
        note,
        field_flags,
    })
}

// ---------------------------------------------------------------------------------------------
// .dat
// ---------------------------------------------------------------------------------------------

/// Values of one database (`.dat` file).
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize)]
pub struct DatabaseData {
    /// Byte after the signature; `0xC1` in 2.2961. Kept for version detection.
    pub version_byte: u8,
    /// Tables, in the same order as the `.project` types.
    pub tables: Vec<TableData>,
}

/// Values of one type (table).
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize)]
pub struct TableData {
    /// First field of the table; `-2` in every table seen so far. Meaning unknown.
    pub unknown: i32,
    /// Data-ID setting (データIDの設定方法): `0` default, `1` sync with the first string field,
    /// `20000 + t` sync with type `t` of a selected DB (m1-database, user DB). Also seen in the
    /// sample game: `2`, `30000`; not yet decoded. Use [`Self::row_name`] for row names.
    pub data_id_setting: u32,
    /// Field kinds, in field order.
    pub fields: Vec<FieldKind>,
    /// Rows; each holds one value per field, in field order.
    pub rows: Vec<Vec<FieldValue>>,
}

impl TableData {
    /// Name of row `row` as the editor shows it, when the table's data-ID setting takes names from
    /// the first string field (`1`). The `.project` row names are not reliably updated in that
    /// case (m1-database: empty for `items`, filled for `party`). Returns `None` for other
    /// settings (use [`TypeSchema::data_names`]) or when the row or a string field is missing.
    pub fn row_name(&self, row: usize) -> Option<&WolfString> {
        if self.data_id_setting != 1 {
            return None;
        }
        let col = self
            .fields
            .iter()
            .position(|f| matches!(f, FieldKind::Str { .. }))?;
        match self.rows.get(row)?.get(col)? {
            FieldValue::Str(s) => Some(s),
            FieldValue::Int(_) => None,
        }
    }
}

/// Kind of a database field, from its code in the `.dat` file.
#[derive(Debug, Clone, Copy, PartialEq, Eq, serde::Serialize)]
pub enum FieldKind {
    /// Integer field; the value is the `index`-th integer of each row.
    Int {
        /// Position among the row's integers.
        index: u32,
    },
    /// String field; the value is the `index`-th string of each row.
    Str {
        /// Position among the row's strings.
        index: u32,
    },
}

/// One cell.
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize)]
pub enum FieldValue {
    /// Integer value.
    Int(i32),
    /// String value.
    Str(WolfString),
}

/// Parses a database `.dat` file.
pub fn parse_database_data(data: &[u8]) -> Result<DatabaseData> {
    let mut r = Reader::new(data);
    r.expect("database signature", DAT_SIGNATURE)?;
    let version_byte = r.u8()?;
    let count = r.count("database table count", 16)?;
    let mut tables = Vec::with_capacity(count);
    for _ in 0..count {
        tables.push(read_table(&mut r)?);
    }
    let end_offset = r.offset();
    let end = r.u8()?;
    if end != version_byte {
        log::warn!(
            "database end byte at {end_offset:#x} is {end:#04x}, header has {version_byte:#04x}"
        );
    }
    if !r.is_at_end() {
        log::warn!(
            "{} trailing bytes in database data at offset {:#x}",
            r.remaining(),
            r.offset()
        );
    }
    Ok(DatabaseData {
        version_byte,
        tables,
    })
}

fn read_table(r: &mut Reader<'_>) -> Result<TableData> {
    let unknown = r.i32()?;
    let data_id_setting = r.u32()?;
    let field_count = r.count("field count", 4)?;
    let mut fields = Vec::with_capacity(field_count);
    let (mut ints, mut strs) = (0usize, 0usize);
    for _ in 0..field_count {
        let offset = r.offset();
        let code = r.u32()?;
        let index = code % 1000;
        let kind = match code / 1000 {
            1 => {
                ints += 1;
                FieldKind::Int { index }
            }
            2 => {
                strs += 1;
                FieldKind::Str { index }
            }
            _ => {
                return Err(FormatError::InvalidValue {
                    what: "field code",
                    offset,
                    value: code.into(),
                })
            }
        };
        fields.push(kind);
    }

    let row_count = r.count("row count", ints * 4 + strs * 4)?;
    let mut rows = Vec::with_capacity(row_count);
    for _ in 0..row_count {
        let offset = r.offset();
        let int_values = (0..ints).map(|_| r.i32()).collect::<Result<Vec<_>>>()?;
        let str_values = (0..strs).map(|_| r.string()).collect::<Result<Vec<_>>>()?;
        let row = fields
            .iter()
            .map(|f| match *f {
                FieldKind::Int { index } => {
                    int_values.get(index as usize).map(|v| FieldValue::Int(*v))
                }
                FieldKind::Str { index } => {
                    str_values.get(index as usize).cloned().map(FieldValue::Str)
                }
            })
            .collect::<Option<Vec<_>>>()
            .ok_or(FormatError::InvalidValue {
                what: "field index beyond the row's values",
                offset,
                value: row_count as i64,
            })?;
        rows.push(row);
    }
    Ok(TableData {
        unknown,
        data_id_setting,
        fields,
        rows,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    proptest::proptest! {
        #[test]
        fn project_never_panics(data: Vec<u8>) {
            let _ = parse_database_project(&data);
        }

        #[test]
        fn data_never_panics(tail: Vec<u8>) {
            let mut data = DAT_SIGNATURE.to_vec();
            data.extend_from_slice(&tail);
            let _ = parse_database_data(&data);
        }
    }

    #[test]
    fn bad_field_code() {
        let mut data = DAT_SIGNATURE.to_vec();
        data.push(0xC1);
        data.extend_from_slice(&1u32.to_le_bytes()); // tables
        data.extend_from_slice(&(-2i32).to_le_bytes());
        data.extend_from_slice(&0u32.to_le_bytes());
        data.extend_from_slice(&1u32.to_le_bytes()); // fields
        data.extend_from_slice(&3000u32.to_le_bytes());
        assert!(matches!(
            parse_database_data(&data),
            Err(FormatError::InvalidValue {
                what: "field code",
                ..
            })
        ));
    }
}
