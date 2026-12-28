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

fn decode(s: &wolf_formats::WolfString) -> String {
    s.decode(Encoding::ShiftJis).text.into_owned()
}

#[test]
fn empty_user_and_variable_databases() {
    for name in ["DataBase", "CDataBase"] {
        let project = wolf_formats::parse_database_project(&fixture(&format!(
            "Data/BasicData/{name}.project"
        )))
        .unwrap();
        let data =
            wolf_formats::parse_database_data(&fixture(&format!("Data/BasicData/{name}.dat")))
                .unwrap();
        // The author deleted every default type except one, then all its fields.
        assert_eq!(project.types.len(), 1, "{name}");
        let t = &project.types[0];
        assert!(t.name.is_empty() && t.fields.is_empty(), "{name}");
        assert_eq!(t.data_names.len(), 1, "{name}");
        assert_eq!(t.field_flags.len(), 100, "{name}");

        assert_eq!(data.version_byte, 0xC1);
        assert_eq!(data.tables.len(), 1);
        assert_eq!(data.tables[0].unknown, -2);
        assert!(data.tables[0].fields.is_empty());
        assert_eq!(data.tables[0].rows, [Vec::new()]);
    }
}

#[test]
fn system_database() {
    use wolf_formats::FieldValue;
    let project =
        wolf_formats::parse_database_project(&fixture("Data/BasicData/SysDatabase.project"))
            .unwrap();
    let data =
        wolf_formats::parse_database_data(&fixture("Data/BasicData/SysDatabase.dat")).unwrap();
    assert_eq!(project.types.len(), 28);
    assert_eq!(data.tables.len(), 28);
    for (t, table) in project.types.iter().zip(&data.tables) {
        assert_eq!(t.fields.len(), table.fields.len());
        assert_eq!(t.data_names.len(), table.rows.len());
    }

    let str_at = |ty: usize, row: usize, col: usize| match &data.tables[ty].rows[row][col] {
        FieldValue::Str(s) => decode(s),
        other => panic!("not a string: {other:?}"),
    };
    // Type 0: map settings, row 0 = the start map.
    assert_eq!(decode(&project.types[0].name), "マップ設定");
    assert_eq!(str_at(0, 0, 0), "MapData/Map000.mps");
    // Type 10: window graphics (see NOTES.md, "System graphics").
    assert_eq!(str_at(10, 0, 0), "SystemGraphic/Text_Pause.png");
    assert_eq!(str_at(10, 1, 0), "SystemGraphic/WindowBase.png");
    assert_eq!(str_at(10, 2, 0), "SystemGraphic/CursorBase.png");
    // Type 8, row 2: the template's dangling hero graphic, kept on purpose.
    assert_eq!(str_at(8, 2, 0), "CharaChip\\tesT.png");
}
