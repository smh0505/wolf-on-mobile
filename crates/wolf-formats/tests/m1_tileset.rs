//! Tilesets and autotiles: tests/fixtures/m1-tileset (see its NOTES.md for the settings as
//! entered in the editor and the painted shapes).

use wolf_formats::{parse_map, parse_tilesets, Map, Tile, WolfString, AUTOTILE_ENTRIES};
use wolf_text::Encoding;

fn read(rel: &str) -> Vec<u8> {
    std::fs::read(
        std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("../../tests/fixtures/m1-tileset/Data")
            .join(rel),
    )
    .unwrap()
}

fn text(s: &WolfString) -> String {
    s.decode(Encoding::ShiftJis).text.into_owned()
}

fn map(name: &str) -> Map {
    parse_map(&read(&format!("MapData/{name}.mps"))).unwrap()
}

/// Decoded tile at (x, y) of `layer`.
fn tile(m: &Map, layer: usize, x: u32, y: u32) -> Tile {
    Tile::from_value(m.tile(layer, x, y).unwrap())
}

fn auto(slot: u32, corners: [u8; 4]) -> Tile {
    Tile::Autotile { slot, corners }
}

#[test]
fn tileset_files_tags_and_flags() {
    let t = parse_tilesets(&read("BasicData/TileSetData.dat")).unwrap();
    assert_eq!((t.version_byte, t.end_byte), (0xD1, 0xCF));
    assert_eq!(t.tilesets.len(), 4);

    let ts = &t.tilesets[0];
    assert_eq!(text(&ts.base_file), "MapChip/[Base]WorldMap_custom.png");
    let autos: Vec<String> = ts.autotile_files.iter().map(text).collect();
    assert_eq!(
        autos[..4],
        [
            "MapChip/[A]fixture_auto_a.png",
            "MapChip/[A]fixture_auto_b.png",
            "MapChip/[A]fixture_auto_anim.png",
            "",
        ]
    );
    assert!(autos[3..].iter().all(String::is_empty));
    // 16 autotile entries, then the 8 x 23 base tiles of the 128 x 368 image.
    assert_eq!(ts.tags.len(), AUTOTILE_ENTRIES + 8 * 23);
    assert_eq!(ts.flags.len(), ts.tags.len());
    let base = |n: usize| AUTOTILE_ENTRIES + n - 1; // the author's "tile n", counted from 1

    // Tags: autotile slot n defaults to n; the author set slot 1 to 7 and tile 4 to 5.
    assert_eq!(ts.tags[..4], [0, 7, 2, 3]);
    assert_eq!(ts.tags[15], 15);
    assert_eq!(ts.tags[base(4)], 5);
    assert!(ts.tags[AUTOTILE_ENTRIES..]
        .iter()
        .enumerate()
        .all(|(i, &tag)| tag == 0 || i == 3));

    // Settings: tile 1 impassable, tile 2 blocked from the left, tile 3 above the hero, tile 5
    // counter, autotile slot 3 impassable.
    assert_eq!(ts.flags[base(1)], 0x0F);
    assert_eq!(ts.flags[base(2)], 0x02);
    assert_eq!(ts.flags[base(3)], 0x10);
    assert_eq!(ts.flags[base(5)], 0x80);
    assert_eq!(ts.flags[3], 0x0F);
    let set: Vec<usize> = (0..ts.flags.len()).filter(|&i| ts.flags[i] != 0).collect();
    assert_eq!(set, [3, base(1), base(2), base(3), base(5)]);

    let two = &t.tilesets[1];
    assert_eq!(text(&two.name), "ts_two");
    assert_eq!(two.base_file, ts.base_file);
    assert!(two.autotile_files.iter().all(|f| f.as_bytes().is_empty()));
    assert_eq!(two.tags.len(), ts.tags.len());

    // Unused tilesets keep 24 entries.
    assert!(t.tilesets[2..].iter().all(|u| u.tags.len() == 24));
}

#[test]
fn maps_use_their_tileset() {
    assert_eq!(map("Map002").tileset, 1);
    for name in ["Map000", "Map001", "Map003", "Map004"] {
        assert_eq!(map(name).tileset, 0, "{name}");
    }
}

#[test]
fn autotile_shapes() {
    let m = map("Map004");
    // Isolated cell: outer corner block everywhere.
    assert_eq!(tile(&m, 0, 1, 1), auto(1, [0, 0, 0, 0]));
    // Horizontal line (1..=3, 3): ends, then the top/bottom edge block in between.
    assert_eq!(tile(&m, 0, 1, 3), auto(1, [0, 2, 0, 2]));
    assert_eq!(tile(&m, 0, 2, 3), auto(1, [2, 2, 2, 2]));
    assert_eq!(tile(&m, 0, 3, 3), auto(1, [2, 0, 2, 0]));
    // Vertical line (5, 1..=3): the left/right edge block.
    assert_eq!(tile(&m, 0, 5, 1), auto(1, [0, 0, 1, 1]));
    assert_eq!(tile(&m, 0, 5, 2), auto(1, [1, 1, 1, 1]));
    assert_eq!(tile(&m, 0, 5, 3), auto(1, [1, 1, 0, 0]));
    // 3 x 3 square (7..=9, 1..=3): corners, edges, full center.
    assert_eq!(tile(&m, 0, 7, 1), auto(1, [0, 2, 1, 4]));
    assert_eq!(tile(&m, 0, 8, 1), auto(1, [2, 2, 4, 4]));
    assert_eq!(tile(&m, 0, 8, 2), auto(1, [4, 4, 4, 4]));
    assert_eq!(tile(&m, 0, 9, 3), auto(1, [4, 1, 2, 0]));
    // Ring (11..=15, 1..=5) around a 3 x 3 hole: inner corners at the ring's corners.
    assert_eq!(tile(&m, 0, 11, 1), auto(1, [0, 2, 1, 3]));
    assert_eq!(tile(&m, 0, 15, 5), auto(1, [3, 1, 2, 0]));
    assert!(matches!(tile(&m, 0, 13, 3), Tile::Autotile { slot: 0, .. }));
    // Second slot, 2 x 2.
    assert_eq!(tile(&m, 0, 1, 6), auto(2, [0, 2, 1, 4]));
    assert_eq!(tile(&m, 0, 2, 7), auto(2, [4, 1, 2, 0]));
    // Different autotiles side by side do not join.
    assert_eq!(tile(&m, 0, 5, 6), auto(1, [0, 0, 0, 0]));
    assert_eq!(tile(&m, 0, 6, 6), auto(2, [0, 0, 0, 0]));
    // Animated autotile.
    assert_eq!(tile(&m, 0, 9, 6), auto(3, [0, 0, 0, 0]));
    // Empty cells: slot 0, with corner digits next to painted cells.
    assert_eq!(tile(&m, 0, 20, 15), auto(0, [0, 0, 0, 0]));
    assert_eq!(m.tile(0, 20, 15), Some(wolf_formats::EMPTY_TILE));
    assert_eq!(tile(&m, 0, 0, 1), auto(0, [4, 1, 4, 1]));
}

#[test]
fn base_tiles_on_upper_layers() {
    let m = map("Map004");
    // The author's tile 3 on the middle layer, tile 4 on the top layer: 0-based indices.
    assert_eq!(tile(&m, 1, 1, 9), Tile::Base(2));
    assert_eq!(tile(&m, 2, 2, 9), Tile::Base(3));
    assert_eq!(tile(&m, 1, 20, 15), auto(0, [0, 0, 0, 0]));
}

#[test]
fn map000_floor_repainted() {
    // Tile 1 (value 0) became impassable, so the author repainted Map000's floor with tile 4
    // (value 3); the wall ring of tile 6 (value 5) gained the two cells that held tile 2.
    let m = map("Map000");
    let count = |v: u32| m.layers[0].iter().filter(|&&t| t == v).count();
    assert_eq!((count(3), count(5)), (242, 58));
    assert_eq!(count(3) + count(5), m.layers[0].len());
}
