//! Map tree, map settings and a transfer to another map: tests/fixtures/m1-maptree (see its
//! NOTES.md for the tree as the editor shows it).

use wolf_formats::{
    parse_database_data, parse_database_project, parse_map, parse_map_tree,
    parse_map_tree_open_status, FieldValue, MapTreeNode, RawCommand, WolfString,
};
use wolf_text::Encoding;

fn read(rel: &str) -> Vec<u8> {
    std::fs::read(
        std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("../../tests/fixtures/m1-maptree/Data")
            .join(rel),
    )
    .unwrap()
}

fn text(s: &WolfString) -> String {
    s.decode(Encoding::ShiftJis).text.into_owned()
}

fn event_commands(map: &str, event: &str) -> Vec<RawCommand> {
    let map = parse_map(&read(&format!("MapData/{map}.mps"))).unwrap();
    let ev = map
        .events
        .into_iter()
        .find(|e| text(&e.name) == event)
        .unwrap();
    ev.pages.into_iter().next().unwrap().commands
}

#[test]
fn tree_pairs_and_sibling_order() {
    let tree = parse_map_tree(&read("BasicData/MapTree.dat")).unwrap();
    let pairs: Vec<(i32, i32)> = tree.nodes.iter().map(|n| (n.parent, n.map)).collect();
    // Saved after moving tree_b (2) above tree_a (1).
    assert_eq!(pairs, [(-1, 0), (0, 2), (-1, 4), (0, 1), (1, 3)]);
    assert_eq!(tree.children(-1).collect::<Vec<_>>(), [0, 4]);
    assert_eq!(tree.children(0).collect::<Vec<_>>(), [2, 1]);
    assert_eq!(tree.children(1).collect::<Vec<_>>(), [3]);
    assert_eq!(tree.children(2).count(), 0);

    // Every earlier fixture has a single map.
    let one = parse_map_tree(
        &std::fs::read(
            std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
                .join("../../tests/fixtures/m0-hello/Data/BasicData/MapTree.dat"),
        )
        .unwrap(),
    )
    .unwrap();
    assert_eq!(one.nodes, [MapTreeNode { parent: -1, map: 0 }]);
}

#[test]
fn open_status() {
    let status = parse_map_tree_open_status(&read("BasicData/MapTreeOpenStatus.dat")).unwrap();
    // Map000 expanded, tree_a collapsed.
    assert_eq!(status.open, [true, false, false, false, false]);
}

#[test]
fn map_settings_in_system_db() {
    let project = parse_database_project(&read("BasicData/SysDatabase.project")).unwrap();
    let data = parse_database_data(&read("BasicData/SysDatabase.dat")).unwrap();
    let names: Vec<String> = project.types[0].data_names.iter().map(text).collect();
    assert_eq!(names, ["Map000", "tree_a", "tree_b", "tree_a1", "root2"]);

    let rows = &data.tables[0].rows;
    let file_and_bgm: Vec<(String, i32)> = rows
        .iter()
        .map(|r| match (&r[0], &r[1]) {
            (FieldValue::Str(s), FieldValue::Int(bgm)) => (text(s), *bgm),
            other => panic!("unexpected row {other:?}"),
        })
        .collect();
    assert_eq!(
        file_and_bgm,
        [
            ("MapData/Map000.mps".into(), 0),
            ("MapData/Map001.mps".into(), -1),
            ("MapData/Map002.mps".into(), -1),
            ("MapData/Map003.mps".into(), -1),
            ("MapData/Map004.mps".into(), -1),
        ]
    );
    // BGM number 0 = row 0 of the BGM list (type 1).
    assert_eq!(
        data.tables[1].rows[0][0],
        FieldValue::Str(WolfString::from_bytes(b"BGM/fixture_bgm.wav".to_vec()))
    );

    // Sizes tell the maps apart; the tree is not stored in the .mps files.
    for (i, (w, h)) in [(20, 15), (22, 17), (21, 16), (23, 18), (24, 19)]
        .into_iter()
        .enumerate()
    {
        let map = parse_map(&read(&format!("MapData/Map{i:03}.mps"))).unwrap();
        assert_eq!((map.width, map.height), (w, h), "Map{i:03}");
    }
}

#[test]
fn transfer_to_another_map() {
    // Target -1 = hero, X, Y, map number, flags 0 = no transition.
    let to = event_commands("Map000", "ev_transfer_map");
    assert_eq!(to[0].ints, [130, -1, 3, 4, 2, 0]);
    let back = event_commands("Map002", "ev_back");
    assert_eq!(back[0].ints, [130, -1, 5, 6, 0, 0]);
}
