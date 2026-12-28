//! Parses tests/fixtures/m0-hello (WOLF RPG Editor 2.2961). Expected values: its NOTES.md.

use wolf_formats::{parse_map, EMPTY_TILE};
use wolf_text::Encoding;

fn fixture(path: &str) -> Vec<u8> {
    let full = concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../tests/fixtures/m0-hello/"
    );
    std::fs::read(format!("{full}{path}")).unwrap_or_else(|e| panic!("{path}: {e}"))
}

#[test]
fn map000() {
    let map = parse_map(&fixture("Data/MapData/Map000.mps")).unwrap();

    assert_eq!((map.width, map.height), (20, 15));
    assert_eq!(map.tileset, 0);
    assert_eq!(map.header_bytes, [0x64, 0, 0, 0, 0x65]);
    assert_eq!(map.header_string.decode(Encoding::ShiftJis).text, "なし");

    // Bottom layer, compared with reference.png: grass (0) at the edge, a brick (5) frame one
    // tile in, two dirt (1) tiles on the right side of the frame.
    assert_eq!(map.tile(0, 0, 0), Some(0));
    assert_eq!(map.tile(0, 1, 1), Some(5));
    assert_eq!(map.tile(0, 18, 1), Some(5));
    assert_eq!(map.tile(0, 1, 13), Some(5));
    assert_eq!(map.tile(0, 18, 11), Some(1));
    assert_eq!(map.tile(0, 18, 12), Some(1));
    assert_eq!(map.tile(0, 10, 7), Some(0));
    assert_eq!(map.tile(0, 20, 0), None);
    assert!(map.layers[1..].iter().flatten().all(|&t| t == EMPTY_TILE));

    assert_eq!(map.events.len(), 1);
    let event = &map.events[0];
    assert_eq!((event.id, event.x, event.y), (0, 10, 7));
    assert!(event.name.is_empty());
    assert_eq!(event.pages.len(), 1);

    let page = &event.pages[0];
    assert_eq!(page.trigger, 1, "autorun");
    assert!(page.graphic.is_empty());
    assert!(page.move_route.is_empty());

    let codes: Vec<i32> = page.commands.iter().map(|c| c.code()).collect();
    assert_eq!(codes, [101, 173, 0]);
    let message = &page.commands[0];
    assert_eq!(
        message.strings[0].decode(Encoding::ShiftJis).text,
        "Hello, Wolf! こんにちは"
    );
    assert_eq!(page.commands[1].args(), &[-2, 0]);

    insta::assert_debug_snapshot!(event);
}
