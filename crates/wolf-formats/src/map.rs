//! Map files (`MapData/*.mps`).
//!
//! Layout: docs/formats/mps.md. Field order follows the community parser wolfrpg-map-parser 0.6.0
//! (MIT, <https://github.com/G1org1owo/wolfrpg-map-parser>) and was checked byte by byte against
//! tests/fixtures/m0-hello (WOLF RPG Editor 2.2961).

use crate::command::{read_commands, RawCommand};
use crate::error::{FormatError, Result};
use crate::reader::Reader;
use crate::route::{read_steps, MoveCommand};
use crate::string::WolfString;

const SIGNATURE: &[u8] = b"\0\0\0\0\0\0\0\0\0\0WOLFM\0\0\0\0\0";
const EVENT_SIGNATURE: &[u8] = &[0x6F, 0x39, 0x30, 0x00];
const PAGE_SIGNATURE: &[u8] = &[0x79];
const PAGE_END: &[u8] = &[0x7A];
const EVENT_END: &[u8] = &[0x70];
const MAP_END: &[u8] = &[0x66];

/// Value of an empty cell in the upper two tile layers (observed in m0-hello): "no autotile"
/// with all corners 0.
pub const EMPTY_TILE: u32 = 100_000;

/// A tile-layer value, decoded (docs/formats/mps.md, verified in m1-tileset).
#[derive(Debug, Clone, Copy, PartialEq, Eq, serde::Serialize)]
pub enum Tile {
    /// A base tile: index into the tileset's base image, left to right, top to bottom.
    Base(u32),
    /// An autotile cell. `slot` 0 = no autotile (the editor still computes corners for empty
    /// cells next to painted ones), 1–15 = the tileset's autotile slots. `corners` = block of
    /// the autotile image drawn in each 8×8 quarter, in the order top left, top right, bottom
    /// left, bottom right: `0` outer corner, `1` left/right edge, `2` top/bottom edge, `3`
    /// inner corner, `4` full.
    Autotile {
        /// Autotile slot, 0 = none.
        slot: u32,
        /// Autotile image block per quarter (0–4).
        corners: [u8; 4],
    },
}

impl Tile {
    /// Decodes a tile-layer value: below 100000 a base tile, otherwise
    /// `100000 * (slot + 1)` plus the four corner blocks as decimal digits.
    pub fn from_value(value: u32) -> Self {
        if value < EMPTY_TILE {
            return Tile::Base(value);
        }
        let digits = value % EMPTY_TILE;
        let digit = |place: u32| ((digits / place) % 10) as u8;
        Tile::Autotile {
            slot: value / EMPTY_TILE - 1,
            corners: [digit(1000), digit(100), digit(10), digit(1)],
        }
    }
}

/// A parsed map.
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize)]
pub struct Map {
    /// The 5 bytes after the signature. 2.2961 writes `64 00 00 00 65`; meaning unknown, kept
    /// for version detection.
    pub header_bytes: [u8; 5],
    /// A string in the header; `なし` ("none") in m0-hello. Meaning not yet known.
    pub header_string: WolfString,
    /// Tileset number (index into `TileSetData.dat`).
    pub tileset: u32,
    /// Width in tiles.
    pub width: u32,
    /// Height in tiles.
    pub height: u32,
    /// Tile layers, bottom to top. Each holds `width * height` values, stored column by column:
    /// the cell (x, y) is at index `x * height + y`. Use [`Map::tile`].
    pub layers: [Vec<u32>; 3],
    /// Map events, in file order.
    pub events: Vec<MapEvent>,
}

impl Map {
    /// Tile value of `layer` (0..3) at (x, y), or `None` outside the map.
    pub fn tile(&self, layer: usize, x: u32, y: u32) -> Option<u32> {
        if x >= self.width || y >= self.height {
            return None;
        }
        let i = x as usize * self.height as usize + y as usize;
        self.layers.get(layer)?.get(i).copied()
    }
}

/// An event placed on a map.
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize)]
pub struct MapEvent {
    /// Event number on this map.
    pub id: u32,
    /// Event name as typed in the editor (may be empty).
    pub name: WolfString,
    /// Position in tiles.
    pub x: u32,
    /// Position in tiles.
    pub y: u32,
    /// Field after the page count; 0 in m0-hello. Meaning unknown.
    pub unknown1: u32,
    /// Event pages (1 to 10 in the editor). The highest page whose conditions hold is active.
    pub pages: Vec<EventPage>,
}

/// One page of a map event.
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize)]
pub struct EventPage {
    /// Tileset tile used as the event's graphic, or -1 for none (then `graphic` may name a
    /// file). Verified in m1-routes (tile 6 chosen in the editor).
    pub graphic_tile: i32,
    /// Graphic file (character chip), empty for none.
    pub graphic: WolfString,
    /// Graphic direction/row byte as stored (2 in m0-hello for "no graphic"). Not yet decoded.
    pub graphic_direction: u8,
    /// Graphic animation frame/column byte as stored.
    pub graphic_frame: u8,
    /// Opacity 0..=255.
    pub opacity: u8,
    /// Blend mode: 0 normal, 1 add, 2 multiply, 3 subtract (community parser; not yet verified).
    pub blend: u8,
    /// Start condition: 0 confirm key, 1 autorun, 2 parallel, 3 player touch, 4 event touch.
    /// Autorun (1) verified in m0-hello; other values from the community parser.
    pub trigger: u8,
    /// Up to four page conditions (variable compared with a value).
    pub conditions: [PageCondition; 4],
    /// Animation speed.
    pub animation_speed: u8,
    /// Movement speed.
    pub move_speed: u8,
    /// Movement frequency.
    pub move_frequency: u8,
    /// Movement type: 0 none, 1 custom route, 2 random, 3 approach hero (community parser).
    pub move_type: u8,
    /// Option flags (community parser): 0x01 idle animation, 0x02 move animation, 0x04 fixed
    /// direction, 0x08 slip through, 0x10 above hero, 0x20 square hit box, 0x40 half step up.
    pub options: u8,
    /// Custom route options (m1-routes): 0x01 repeat, 0x02 skip if blocked. 2 (skip if
    /// blocked) is the editor default. Bit meanings inferred from one fixture.
    pub route_options: u8,
    /// Custom movement route (used when `move_type` is 1).
    pub move_route: Vec<MoveCommand>,
    /// The page's command list.
    pub commands: Vec<RawCommand>,
    /// Field after the command list; 3 in m0-hello. Meaning unknown.
    pub unknown2: u32,
    /// Shadow graphic number.
    pub shadow: u8,
    /// Extension of the touch range in x.
    pub range_x: u8,
    /// Extension of the touch range in y.
    pub range_y: u8,
}

/// One page condition, stored as three parallel arrays on disk.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, serde::Serialize)]
pub struct PageCondition {
    /// Operator byte as stored (0x20 for every unused slot in m0-hello). Not yet decoded.
    pub operator: u8,
    /// Variable number compared (1,000,000 for unused slots in m0-hello).
    pub variable: i32,
    /// Value compared with.
    pub value: i32,
}

/// Parses a `.mps` file.
pub fn parse_map(data: &[u8]) -> Result<Map> {
    let mut r = Reader::new(data);
    r.expect("map signature", SIGNATURE)?;
    let mut header_bytes = [0u8; 5];
    header_bytes.copy_from_slice(r.bytes(5)?);
    let header_string = r.string()?;
    let tileset = r.u32()?;
    let size_offset = r.offset();
    let width = r.u32()?;
    let height = r.u32()?;
    let event_count = r.count("event count", 1)?;

    let cells = (width as usize)
        .checked_mul(height as usize)
        .filter(|&n| n.saturating_mul(3 * 4) <= r.remaining())
        .ok_or(FormatError::InvalidValue {
            what: "map size",
            offset: size_offset,
            value: i64::from(width).saturating_mul(i64::from(height)),
        })?;
    let read_layer =
        |r: &mut Reader<'_>| -> Result<Vec<u32>> { (0..cells).map(|_| r.u32()).collect() };
    let layers = [
        read_layer(&mut r)?,
        read_layer(&mut r)?,
        read_layer(&mut r)?,
    ];

    let mut events = Vec::with_capacity(event_count);
    for _ in 0..event_count {
        events.push(read_event(&mut r)?);
    }
    r.expect("map end marker", MAP_END)?;
    if !r.is_at_end() {
        log::warn!(
            "{} trailing bytes after map end marker at offset {:#x}",
            r.remaining(),
            r.offset()
        );
    }
    Ok(Map {
        header_bytes,
        header_string,
        tileset,
        width,
        height,
        layers,
        events,
    })
}

fn read_event(r: &mut Reader<'_>) -> Result<MapEvent> {
    r.expect("event signature", EVENT_SIGNATURE)?;
    r.bytes(1)?; // 0x00 in m0-hello
    let id = r.u32()?;
    let name = r.string()?;
    let x = r.u32()?;
    let y = r.u32()?;
    let page_count = r.count("event page count", 1)?;
    let unknown1 = r.u32()?;
    let mut pages = Vec::with_capacity(page_count);
    for _ in 0..page_count {
        pages.push(read_page(r)?);
    }
    r.expect("event end marker", EVENT_END)?;
    Ok(MapEvent {
        id,
        name,
        x,
        y,
        unknown1,
        pages,
    })
}

fn read_page(r: &mut Reader<'_>) -> Result<EventPage> {
    r.expect("event page signature", PAGE_SIGNATURE)?;
    let graphic_tile = r.i32()?;
    let graphic = r.string()?;
    let graphic_direction = r.u8()?;
    let graphic_frame = r.u8()?;
    let opacity = r.u8()?;
    let blend = r.u8()?;
    let trigger = r.u8()?;

    let mut conditions = [PageCondition::default(); 4];
    for c in &mut conditions {
        c.operator = r.u8()?;
    }
    for c in &mut conditions {
        c.variable = r.i32()?;
    }
    for c in &mut conditions {
        c.value = r.i32()?;
    }

    let animation_speed = r.u8()?;
    let move_speed = r.u8()?;
    let move_frequency = r.u8()?;
    let move_type = r.u8()?;
    let options = r.u8()?;
    let route_options = r.u8()?;

    let move_route = read_steps(r)?;
    let command_count = r.count("command count", 8)?;
    let commands = read_commands(r, command_count)?;
    let unknown2 = r.u32()?;
    let shadow = r.u8()?;
    let range_x = r.u8()?;
    let range_y = r.u8()?;
    r.expect("event page end marker", PAGE_END)?;

    Ok(EventPage {
        graphic_tile,
        graphic,
        graphic_direction,
        graphic_frame,
        opacity,
        blend,
        trigger,
        conditions,
        animation_speed,
        move_speed,
        move_frequency,
        move_type,
        options,
        route_options,
        move_route,
        commands,
        unknown2,
        shadow,
        range_x,
        range_y,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rejects_other_files() {
        let err = parse_map(b"\0\0\0\0\0\0\0\0\0\0WOLFX").unwrap_err();
        assert!(matches!(err, FormatError::BadMagic { offset: 0, .. }));
    }

    #[test]
    fn rejects_absurd_size_without_allocating() {
        let mut data = SIGNATURE.to_vec();
        data.extend_from_slice(&[0x64, 0, 0, 0, 0x65]);
        data.extend_from_slice(&[1, 0, 0, 0, 0]); // empty string
        data.extend_from_slice(&0u32.to_le_bytes()); // tileset
        data.extend_from_slice(&u32::MAX.to_le_bytes()); // width
        data.extend_from_slice(&u32::MAX.to_le_bytes()); // height
        data.extend_from_slice(&0u32.to_le_bytes()); // events
        assert!(matches!(
            parse_map(&data),
            Err(FormatError::InvalidValue {
                what: "map size",
                ..
            })
        ));
    }

    proptest::proptest! {
        #[test]
        fn never_panics(tail: Vec<u8>) {
            let mut data = SIGNATURE.to_vec();
            data.extend_from_slice(&tail);
            let _ = parse_map(&data);
        }
    }
}
