//! Pure parsers for WOLF RPG Editor data files.
//!
//! Input is always `&[u8]`; output is typed structs. No file system, graphics or audio access.
//! Covers `BasicData/Game.dat`, `CommonEvent.dat`, the three databases (`.project`/`.dat`),
//! `TileSetData.dat`, `MapTree.dat` and `MapData/*.mps` maps (milestone M1).
