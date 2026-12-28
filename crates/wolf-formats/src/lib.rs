//! Pure parsers for WOLF RPG Editor data files.
//!
//! Input is always `&[u8]`; output is typed structs. No file system, graphics or audio access.
//! Covers `BasicData/Game.dat`, `CommonEvent.dat`, the three databases (`.project`/`.dat`),
//! `TileSetData.dat`, `MapTree.dat` and `MapData/*.mps` maps (milestone M1).
//!
//! Strings are kept as raw bytes ([`WolfString`]) and decoded by the caller with the game's
//! [`wolf_text::Encoding`]. Parsers never panic on malformed input; they return [`FormatError`].

mod command;
mod error;
mod map;
mod reader;
mod route;
mod string;

pub use command::{known_command_name, RawCommand};
pub use error::{FormatError, Result};
pub use map::{parse_map, EventPage, Map, MapEvent, PageCondition, EMPTY_TILE};
pub use route::{CommandRoute, MoveCommand};
pub use string::{WolfString, SERDE_TAG as WOLF_STRING_SERDE_TAG};
