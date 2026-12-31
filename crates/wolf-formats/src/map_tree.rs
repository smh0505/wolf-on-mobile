//! Map tree (`BasicData/MapTree.dat`) and its folder state (`BasicData/MapTreeOpenStatus.dat`).
//!
//! Layout: docs/formats/maptree.md. Worked out from our own fixtures (m0-hello, m1-maptree: the
//! same tree saved before and after moving a map) and checked against the editor's sample game
//! (2.2961); no community description was used.

use crate::error::{FormatError, Result};
use crate::reader::Reader;

/// `MapTree.dat` starts with 10 zero bytes, then this version byte.
const TREE_SIGNATURE: &[u8] = &[0; 10];
/// `MapTree.dat`: byte after the signature in 2.2961.
const TREE_VERSION: u8 = 0x90;
/// `MapTree.dat`: last byte in 2.2961.
const TREE_END: u8 = 0xBC;
/// `MapTreeOpenStatus.dat` starts with 20 zero bytes.
const OPEN_STATUS_SIGNATURE: &[u8] = &[0; 20];
/// `MapTreeOpenStatus.dat`: last byte in 2.2961.
const OPEN_STATUS_END: u8 = 0x26;

/// The editor's map tree (マップツリー).
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize)]
pub struct MapTree {
    /// One node per map, in file order. Siblings appear in the order the editor shows them;
    /// nodes with different parents can be interleaved (verified in m1-maptree).
    pub nodes: Vec<MapTreeNode>,
}

/// One map in the tree.
#[derive(Debug, Clone, Copy, PartialEq, Eq, serde::Serialize)]
pub struct MapTreeNode {
    /// Map number of the parent, or `-1` for a top-level map.
    pub parent: i32,
    /// Map number: the row in system DB type 0 (マップ設定, map settings), whose first field
    /// names the `.mps` file.
    pub map: i32,
}

impl MapTree {
    /// Map numbers of the children of `parent` (`-1` for the top level), in display order.
    pub fn children(&self, parent: i32) -> impl Iterator<Item = i32> + '_ {
        self.nodes
            .iter()
            .filter(move |n| n.parent == parent)
            .map(|n| n.map)
    }
}

/// Parses `BasicData/MapTree.dat`.
pub fn parse_map_tree(data: &[u8]) -> Result<MapTree> {
    let mut r = Reader::new(data);
    r.expect("map tree signature", TREE_SIGNATURE)?;
    let version_offset = r.offset();
    let version = r.u8()?;
    if version != TREE_VERSION {
        return Err(FormatError::UnsupportedVersion {
            what: "map tree",
            offset: version_offset,
            detail: format!("version byte {version:#04x}; 2.2961 writes {TREE_VERSION:#04x}"),
        });
    }
    let count = r.count("map tree node count", 8)?;
    let mut nodes = Vec::with_capacity(count);
    for _ in 0..count {
        let parent = r.i32()?;
        let map = r.i32()?;
        nodes.push(MapTreeNode { parent, map });
    }
    let end_offset = r.offset();
    let end = r.u8()?;
    if end != TREE_END {
        return Err(FormatError::InvalidValue {
            what: "map tree end byte",
            offset: end_offset,
            value: end.into(),
        });
    }
    if !r.is_at_end() {
        log::warn!(
            "{} trailing bytes in map tree at offset {:#x}",
            r.remaining(),
            r.offset()
        );
    }
    Ok(MapTree { nodes })
}

/// Folder state of the map tree in the editor (editor-only; the runtime does not need it).
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize)]
pub struct MapTreeOpenStatus {
    /// One flag per entry, `true` = expanded. The count follows the number of map-settings rows
    /// in the system DB (2 in fixtures with one map and an empty second row). Whether the flags
    /// follow map numbers or tree order is not settled (m1-maptree fits both).
    pub open: Vec<bool>,
}

/// Parses `BasicData/MapTreeOpenStatus.dat`.
pub fn parse_map_tree_open_status(data: &[u8]) -> Result<MapTreeOpenStatus> {
    let mut r = Reader::new(data);
    r.expect("map tree open status signature", OPEN_STATUS_SIGNATURE)?;
    let count = r.count("map tree open status count", 1)?;
    let mut open = Vec::with_capacity(count);
    for _ in 0..count {
        open.push(r.u8()? != 0);
    }
    let end_offset = r.offset();
    let end = r.u8()?;
    if end != OPEN_STATUS_END {
        return Err(FormatError::InvalidValue {
            what: "map tree open status end byte",
            offset: end_offset,
            value: end.into(),
        });
    }
    if !r.is_at_end() {
        log::warn!(
            "{} trailing bytes in map tree open status at offset {:#x}",
            r.remaining(),
            r.offset()
        );
    }
    Ok(MapTreeOpenStatus { open })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn tree_bytes(pairs: &[(i32, i32)]) -> Vec<u8> {
        let mut b = vec![0; 10];
        b.push(TREE_VERSION);
        b.extend((pairs.len() as u32).to_le_bytes());
        for (p, m) in pairs {
            b.extend(p.to_le_bytes());
            b.extend(m.to_le_bytes());
        }
        b.push(TREE_END);
        b
    }

    #[test]
    fn children_keep_file_order() {
        let tree = parse_map_tree(&tree_bytes(&[(-1, 0), (0, 2), (-1, 1), (0, 3)])).unwrap();
        assert_eq!(tree.children(-1).collect::<Vec<_>>(), [0, 1]);
        assert_eq!(tree.children(0).collect::<Vec<_>>(), [2, 3]);
    }

    #[test]
    fn truncated_tree_is_an_error() {
        let mut b = tree_bytes(&[(-1, 0)]);
        b.truncate(b.len() - 3);
        assert!(parse_map_tree(&b).is_err());
    }

    #[test]
    fn wrong_end_byte_is_an_error() {
        let mut b = tree_bytes(&[(-1, 0)]);
        *b.last_mut().unwrap() = 0;
        assert!(matches!(
            parse_map_tree(&b),
            Err(FormatError::InvalidValue { .. })
        ));
    }

    #[test]
    fn huge_count_is_an_error() {
        let mut b = vec![0; 10];
        b.push(TREE_VERSION);
        b.extend(u32::MAX.to_le_bytes());
        assert!(matches!(
            parse_map_tree(&b),
            Err(FormatError::InvalidValue { .. })
        ));
    }
}
