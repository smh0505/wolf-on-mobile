//! Tilesets (`BasicData/TileSetData.dat`).
//!
//! Layout: docs/formats/tileset.md. Worked out from our own fixtures (m0-hello, m1-tileset, with
//! every setting stated by the author) and checked against the editor's sample game (2.2961);
//! no community description was used.

use crate::error::{FormatError, Result};
use crate::reader::Reader;
use crate::string::WolfString;

/// File signature (the same as the databases').
const SIGNATURE: &[u8] = &[0x00, 0x57, 0x00, 0x00, 0x4F, 0x4C, 0x00, 0x46, 0x4D, 0x00];
/// Marker byte before each per-tile array.
const ARRAY_MARKER: u8 = 0xFF;
/// Number of autotile file names per tileset.
pub const AUTOTILE_SLOTS: usize = 15;
/// Per-tile arrays start with one entry for "no autotile" and one per autotile slot; base tiles
/// follow. A tile value `v` from a map layer maps to entry `v + AUTOTILE_ENTRIES` for a base
/// tile, and to entry `v / 100000 - 1` for an autotile.
pub const AUTOTILE_ENTRIES: usize = AUTOTILE_SLOTS + 1;

/// All tilesets of a game.
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize)]
pub struct Tilesets {
    /// Byte after the signature; `0xD1` in 2.2961.
    pub version_byte: u8,
    /// Tilesets in number order (a map's tileset field indexes this list).
    pub tilesets: Vec<Tileset>,
    /// Last byte of the file; `0xCF` in 2.2961.
    pub end_byte: u8,
}

/// One tileset (タイルセット).
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize)]
pub struct Tileset {
    /// Tileset name.
    pub name: WolfString,
    /// Base tile image (`MapChip/[Base]….png`); empty for an unused tileset.
    pub base_file: WolfString,
    /// Autotile images for slots 1–15 (`MapChip/[A]….png`); empty = slot unused.
    pub autotile_files: Vec<WolfString>,
    /// Tag number (タグ番号) per tile: entry 0 = no autotile, 1–15 = autotile slots, then the
    /// base tiles in image order (left to right, top to bottom). The editor gives autotile slot
    /// `n` tag `n` by default (m1-tileset).
    pub tags: Vec<u8>,
    /// Settings per tile, same order as `tags`. Bits, verified in m1-tileset: `0x0F` impassable
    /// (all four directions), `0x02` blocked from the left, `0x10` drawn above the hero,
    /// `0x80` counter. Other bits seen in the sample game: `0x20`, `0x100`, `0x200`.
    pub flags: Vec<u32>,
}

/// Parses `BasicData/TileSetData.dat`.
pub fn parse_tilesets(data: &[u8]) -> Result<Tilesets> {
    let mut r = Reader::new(data);
    r.expect("tileset signature", SIGNATURE)?;
    let version_byte = r.u8()?;
    // Smallest tileset: 17 empty strings (5 bytes each) and two empty arrays (5 bytes each).
    let count = r.count("tileset count", 17 * 5 + 2 * 5)?;
    let mut tilesets = Vec::with_capacity(count);
    for _ in 0..count {
        tilesets.push(read_tileset(&mut r)?);
    }
    let end_byte = r.u8()?;
    if !r.is_at_end() {
        log::warn!(
            "{} trailing bytes in tileset file at offset {:#x}",
            r.remaining(),
            r.offset()
        );
    }
    Ok(Tilesets {
        version_byte,
        tilesets,
        end_byte,
    })
}

fn read_tileset(r: &mut Reader<'_>) -> Result<Tileset> {
    let name = r.string()?;
    let base_file = r.string()?;
    let mut autotile_files = Vec::with_capacity(AUTOTILE_SLOTS);
    for _ in 0..AUTOTILE_SLOTS {
        autotile_files.push(r.string()?);
    }
    array_marker(r, "tileset tag array marker")?;
    let tag_count = r.count("tileset tag count", 1)?;
    let tags = r.bytes(tag_count)?.to_vec();
    array_marker(r, "tileset flag array marker")?;
    let flag_offset = r.offset();
    let flag_count = r.count("tileset flag count", 4)?;
    if flag_count != tag_count {
        return Err(FormatError::InvalidValue {
            what: "tileset flag count (differs from the tag count)",
            offset: flag_offset,
            value: flag_count as i64,
        });
    }
    let mut flags = Vec::with_capacity(flag_count);
    for _ in 0..flag_count {
        flags.push(r.u32()?);
    }
    Ok(Tileset {
        name,
        base_file,
        autotile_files,
        tags,
        flags,
    })
}

fn array_marker(r: &mut Reader<'_>, what: &'static str) -> Result<()> {
    let offset = r.offset();
    let b = r.u8()?;
    if b != ARRAY_MARKER {
        return Err(FormatError::InvalidValue {
            what,
            offset,
            value: b.into(),
        });
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn empty_string() -> [u8; 5] {
        [1, 0, 0, 0, 0]
    }

    fn file(tags: &[u8], flags: &[u32]) -> Vec<u8> {
        let mut b = SIGNATURE.to_vec();
        b.push(0xD1);
        b.extend(1u32.to_le_bytes());
        for _ in 0..2 + AUTOTILE_SLOTS {
            b.extend(empty_string());
        }
        b.push(ARRAY_MARKER);
        b.extend((tags.len() as u32).to_le_bytes());
        b.extend(tags);
        b.push(ARRAY_MARKER);
        b.extend((flags.len() as u32).to_le_bytes());
        for f in flags {
            b.extend(f.to_le_bytes());
        }
        b.push(0xCF);
        b
    }

    #[test]
    fn minimal_tileset() {
        let t = parse_tilesets(&file(&[0, 1], &[0, 0xF])).unwrap();
        assert_eq!(t.tilesets[0].tags, [0, 1]);
        assert_eq!(t.tilesets[0].flags, [0, 0xF]);
        assert_eq!(t.end_byte, 0xCF);
    }

    #[test]
    fn mismatched_counts_are_an_error() {
        assert!(matches!(
            parse_tilesets(&file(&[0, 1], &[0])),
            Err(FormatError::InvalidValue { .. })
        ));
    }

    #[test]
    fn missing_marker_is_an_error() {
        let mut b = file(&[0], &[0]);
        let marker = SIGNATURE.len() + 1 + 4 + (2 + AUTOTILE_SLOTS) * 5;
        b[marker] = 0;
        assert!(matches!(
            parse_tilesets(&b),
            Err(FormatError::InvalidValue { .. })
        ));
    }

    #[test]
    fn truncated_is_an_error() {
        let mut b = file(&[0, 1], &[0, 0]);
        b.truncate(b.len() - 6);
        assert!(parse_tilesets(&b).is_err());
    }
}
