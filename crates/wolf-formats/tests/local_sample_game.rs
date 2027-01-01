//! Local-tier test (tests/fixtures/README.md): parses the WOLF RPG Editor sample game, which may
//! not be committed. Point `WOLF_LOCAL_SAMPLE_DATA` at its `Data` folder, e.g. the editor's
//! `Data_Sample`; without it the test does nothing.

// The skip message must reach the developer running the tests.
#![allow(clippy::print_stderr)]

use std::path::PathBuf;

fn sample_data() -> Option<PathBuf> {
    match std::env::var_os("WOLF_LOCAL_SAMPLE_DATA") {
        Some(dir) => Some(PathBuf::from(dir)),
        None => {
            eprintln!("skipped: WOLF_LOCAL_SAMPLE_DATA is not set");
            None
        }
    }
}

#[test]
fn all_maps_parse() {
    let Some(data) = sample_data() else { return };
    let dir = data.join("MapData");
    let mut parsed = 0;
    for entry in std::fs::read_dir(&dir).unwrap_or_else(|e| panic!("{}: {e}", dir.display())) {
        let path = entry.unwrap().path();
        if !path
            .extension()
            .is_some_and(|e| e.eq_ignore_ascii_case("mps"))
        {
            continue;
        }
        let bytes = std::fs::read(&path).unwrap();
        if let Err(e) = wolf_formats::parse_map(&bytes) {
            panic!("{}: {e}", path.display());
        }
        parsed += 1;
    }
    assert!(parsed > 0, "no .mps files in {}", dir.display());
}

#[test]
fn databases_parse_and_match() {
    let Some(data) = sample_data() else { return };
    for name in ["DataBase", "CDataBase", "SysDatabase"] {
        let read = |ext: &str| {
            let path = data.join("BasicData").join(format!("{name}.{ext}"));
            std::fs::read(&path).unwrap_or_else(|e| panic!("{}: {e}", path.display()))
        };
        let project = wolf_formats::parse_database_project(&read("project"))
            .unwrap_or_else(|e| panic!("{name}.project: {e}"));
        let values = wolf_formats::parse_database_data(&read("dat"))
            .unwrap_or_else(|e| panic!("{name}.dat: {e}"));
        assert_eq!(project.types.len(), values.tables.len(), "{name}");
        for (i, (t, table)) in project.types.iter().zip(&values.tables).enumerate() {
            assert_eq!(t.fields.len(), table.fields.len(), "{name} type {i}");
            assert_eq!(t.data_names.len(), table.rows.len(), "{name} type {i}");
        }
    }
}

#[test]
fn common_events_parse() {
    let Some(data) = sample_data() else { return };
    let path = data.join("BasicData").join("CommonEvent.dat");
    let bytes = std::fs::read(&path).unwrap_or_else(|e| panic!("{}: {e}", path.display()));
    let file = wolf_formats::parse_common_events(&bytes)
        .unwrap_or_else(|e| panic!("{}: {e}", path.display()));
    let commands: usize = file.events.iter().map(|e| e.commands.len()).sum();
    eprintln!(
        "CommonEvent.dat: {} common events, {commands} commands",
        file.events.len()
    );
    for (i, e) in file.events.iter().enumerate() {
        assert_eq!(e.id as usize, i);
        assert_eq!(
            e.commands.last().map(|c| c.code()),
            Some(0),
            "common event {i}"
        );
    }
}

#[test]
fn map_tree_parses_and_matches_map_settings() {
    let Some(data) = sample_data() else { return };
    let basic = data.join("BasicData");
    let read = |name: &str| std::fs::read(basic.join(name)).unwrap();
    let tree = wolf_formats::parse_map_tree(&read("MapTree.dat")).unwrap();
    let status = wolf_formats::parse_map_tree_open_status(&read("MapTreeOpenStatus.dat")).unwrap();
    // Each map appears once, and every parent is a map in the tree or -1.
    let mut maps: Vec<i32> = tree.nodes.iter().map(|n| n.map).collect();
    maps.sort_unstable();
    assert_eq!(maps, (0..tree.nodes.len() as i32).collect::<Vec<_>>());
    assert!(tree
        .nodes
        .iter()
        .all(|n| n.parent == -1 || maps.contains(&n.parent)));
    assert_eq!(status.open.len(), tree.nodes.len());
}

#[test]
fn tilesets_parse_and_match_maps() {
    let Some(data) = sample_data() else { return };
    let tilesets = wolf_formats::parse_tilesets(
        &std::fs::read(data.join("BasicData/TileSetData.dat")).unwrap(),
    )
    .unwrap();
    assert!(tilesets
        .tilesets
        .iter()
        .all(|t| t.tags.len() == t.flags.len() && t.tags.len() >= wolf_formats::AUTOTILE_ENTRIES));
    // Every map's tileset exists, and every tile value fits its tileset.
    for entry in std::fs::read_dir(data.join("MapData")).unwrap() {
        let path = entry.unwrap().path();
        if path.extension().and_then(|e| e.to_str()) != Some("mps") {
            continue;
        }
        let map = wolf_formats::parse_map(&std::fs::read(&path).unwrap()).unwrap();
        let ts = &tilesets.tilesets[map.tileset as usize];
        for &value in map.layers.iter().flatten() {
            match wolf_formats::Tile::from_value(value) {
                wolf_formats::Tile::Base(i) => assert!(
                    (i as usize) < ts.tags.len() - wolf_formats::AUTOTILE_ENTRIES,
                    "{}: base tile {i}",
                    path.display()
                ),
                wolf_formats::Tile::Autotile { slot, corners } => {
                    assert!(slot as usize <= wolf_formats::AUTOTILE_SLOTS);
                    assert!(
                        corners.iter().all(|&c| c <= 4),
                        "{}: {value}",
                        path.display()
                    );
                }
            }
        }
    }
}
