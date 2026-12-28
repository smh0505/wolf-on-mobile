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
