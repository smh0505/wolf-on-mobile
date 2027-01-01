//! Pure parsers for WOLF RPG Editor data files.
//!
//! Input is always `&[u8]`; output is typed structs. No file system, graphics or audio access.
//! Covers `BasicData/Game.dat`, `CommonEvent.dat`, the three databases (`.project`/`.dat`),
//! `TileSetData.dat`, `MapTree.dat` and `MapData/*.mps` maps (milestone M1).
//!
//! Strings are kept as raw bytes ([`WolfString`]) and decoded by the caller with the game's
//! [`wolf_text::Encoding`]. Parsers never panic on malformed input; they return [`FormatError`].

mod command;
mod common_event;
mod database;
mod error;
mod map;
mod map_tree;
mod reader;
mod route;
mod string;
mod tileset;

pub use command::{known_command_name, RawCommand};
pub use common_event::{
    parse_common_events, CommonEvent, CommonEvents, COMMON_SELF_VARIABLE_COUNT,
};
pub use database::{
    parse_database_data, parse_database_project, DatabaseData, DatabaseProject, FieldKind,
    FieldSchema, FieldValue, SpecialSetting, TableData, TypeSchema,
};
pub use error::{FormatError, Result};
pub use map::{parse_map, EventPage, Map, MapEvent, PageCondition, Tile, EMPTY_TILE};
pub use map_tree::{
    parse_map_tree, parse_map_tree_open_status, MapTree, MapTreeNode, MapTreeOpenStatus,
};
pub use route::{CommandRoute, MoveCommand};
pub use string::{WolfString, SERDE_TAG as WOLF_STRING_SERDE_TAG};
pub use tileset::{parse_tilesets, Tileset, Tilesets, AUTOTILE_ENTRIES, AUTOTILE_SLOTS};
