//! `wolf-cli dump`: parse one data file and return it as JSON.

use std::path::Path;

use anyhow::{bail, Context};
use serde_json::Value;
use wolf_text::Encoding;

use crate::strings::decode_strings;

/// Parses `path` by its file type and returns JSON with strings decoded.
pub(crate) fn dump_file(path: &Path, encoding: Encoding, tiles: bool) -> anyhow::Result<Value> {
    let data = std::fs::read(path).with_context(|| format!("reading {}", path.display()))?;
    let ext = path
        .extension()
        .and_then(|e| e.to_str())
        .map(str::to_ascii_lowercase);
    let stem = path
        .file_stem()
        .and_then(|e| e.to_str())
        .map(str::to_ascii_lowercase)
        .unwrap_or_default();
    let parse_ctx = || format!("parsing {}", path.display());
    let mut value = match ext.as_deref() {
        Some("project") => serde_json::to_value(
            wolf_formats::parse_database_project(&data).with_context(parse_ctx)?,
        )?,
        Some("dat") if stem == "tilesetdata" => {
            serde_json::to_value(wolf_formats::parse_tilesets(&data).with_context(parse_ctx)?)?
        }
        Some("dat") if stem == "maptree" => {
            serde_json::to_value(wolf_formats::parse_map_tree(&data).with_context(parse_ctx)?)?
        }
        Some("dat") if stem == "maptreeopenstatus" => serde_json::to_value(
            wolf_formats::parse_map_tree_open_status(&data).with_context(parse_ctx)?,
        )?,
        Some("dat") if stem == "commonevent" => serde_json::to_value(
            wolf_formats::parse_common_events(&data).with_context(parse_ctx)?,
        )?,
        // DataBase.dat, CDataBase.dat, SysDatabase.dat (not Game.dat, TileSetData.dat, ...).
        Some("dat") if stem.contains("database") => {
            serde_json::to_value(wolf_formats::parse_database_data(&data).with_context(parse_ctx)?)?
        }
        Some("mps") => {
            let map = wolf_formats::parse_map(&data)
                .with_context(|| format!("parsing {}", path.display()))?;
            let mut v = serde_json::to_value(&map)?;
            if !tiles {
                if let Value::Object(m) = &mut v {
                    m.insert("layers".into(), "omitted; pass --tiles".into());
                }
            }
            v
        }
        _ => bail!(
            "{}: unsupported file type (supported so far: .mps, *.project, *DataBase.dat, CommonEvent.dat, MapTree.dat, MapTreeOpenStatus.dat, TileSetData.dat)",
            path.display()
        ),
    };
    decode_strings(&mut value, encoding);
    Ok(value)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn fixture(rel: &str) -> std::path::PathBuf {
        Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("../../tests/fixtures")
            .join(rel)
    }

    #[test]
    fn m0_hello_map() {
        let v = dump_file(
            &fixture("m0-hello/Data/MapData/Map000.mps"),
            Encoding::ShiftJis,
            false,
        )
        .unwrap();
        assert_eq!(v["layers"], "omitted; pass --tiles");
        insta::assert_json_snapshot!(v);
    }

    #[test]
    fn tiles_flag_keeps_layers() {
        let v = dump_file(
            &fixture("m0-hello/Data/MapData/Map000.mps"),
            Encoding::ShiftJis,
            true,
        )
        .unwrap();
        assert_eq!(v["layers"][0].as_array().unwrap().len(), 20 * 15);
    }

    #[test]
    fn map_tree() {
        let v = dump_file(
            &fixture("m1-maptree/Data/BasicData/MapTree.dat"),
            Encoding::ShiftJis,
            false,
        )
        .unwrap();
        assert_eq!(v["nodes"][1]["parent"], 0);
        assert_eq!(v["nodes"][1]["map"], 2);
    }

    #[test]
    fn tileset() {
        let v = dump_file(
            &fixture("m1-tileset/Data/BasicData/TileSetData.dat"),
            Encoding::ShiftJis,
            false,
        )
        .unwrap();
        assert_eq!(v["tilesets"][1]["name"], "ts_two");
    }

    #[test]
    fn unsupported_type() {
        let err = dump_file(
            &fixture("m0-hello/Data/BasicData/Game.dat"),
            Encoding::ShiftJis,
            false,
        )
        .unwrap_err();
        assert!(err.to_string().contains("unsupported file type"));
    }
}
