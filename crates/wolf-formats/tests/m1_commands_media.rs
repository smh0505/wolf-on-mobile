//! Media and input commands: tests/fixtures/m1-commands-media (see its NOTES.md for the
//! settings as entered in the editor).

use wolf_formats::{known_command_name, parse_map, RawCommand, WolfString};
use wolf_text::Encoding;

fn commands(event: &str) -> Vec<RawCommand> {
    let data = std::fs::read(
        std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("../../tests/fixtures/m1-commands-media/Data/MapData/Map000.mps"),
    )
    .unwrap();
    let map = parse_map(&data).unwrap();
    let ev = map
        .events
        .into_iter()
        .find(|e| text(&e.name) == event)
        .unwrap();
    assert_eq!(ev.pages.len(), 1);
    ev.pages.into_iter().next().unwrap().commands
}

fn text(s: &WolfString) -> String {
    s.decode(Encoding::ShiftJis).text.into_owned()
}

fn ints(cmds: &[RawCommand]) -> Vec<Vec<i32>> {
    cmds.iter().map(|c| c.ints.clone()).collect()
}

fn strings(c: &RawCommand) -> Vec<String> {
    c.strings.iter().map(text).collect()
}

#[test]
fn transfer() {
    // Target -1 = hero, X, Y, map -1 = this map, transition dropdown position << 4.
    assert_eq!(
        ints(&commands("ev_transfer")),
        [
            vec![130, -1, 5, 6, -1, 0x10],
            vec![130, -1, 2_000_000, 2_000_001, -1, 0x20],
            vec![0],
        ]
    );
}

#[test]
fn sound() {
    let cmds = commands("ev_sound");
    // Top byte = source: 0x02 file, 0x00 system DB list, 0x01 number; then the fade.
    assert_eq!(cmds[0].ints, [140, 0x0200_0000, 22, 0, 0, 77, 111, 0]);
    assert_eq!(strings(&cmds[0])[0], "BGM/fixture_bgm.wav");
    assert_eq!(cmds[1].ints, [140, 0x0200_0021, 0, 0, 0, 66, 122]);
    assert_eq!(strings(&cmds[1])[0], "SE/fixture_se.wav");
    // A BGM with no file stops the BGM.
    assert_eq!(cmds[2].ints, [140, 0x0200_0000, 33, 0, 0, 77, 111, 0]);
    assert!(cmds[2].strings.iter().all(WolfString::is_empty));
    assert_eq!(cmds[3].ints, [140, 0x100, 33, 0, 0]);
    assert_eq!(cmds[4].ints, [140, 0x0100_0000, 33, 2, 0]);
}

#[test]
fn picture() {
    let cmds = commands("ev_picture");
    // Flags, number, frames, columns, rows, pattern, opacity, X, Y, zoom, angle.
    // Flags byte 0: 0 show, 1 move, 2 erase, 0x20 text.
    assert_eq!(
        ints(&cmds),
        [
            vec![150, 0x1100, 3, 0, 1, 1, 1, 201, 101, 52, 150, 15],
            vec![150, 0x1101, 3, 34, 0, 0, 1, 201, 202, 83, 150, 15],
            vec![150, 0x1120, 4, 34, 1, 1, 1, 201, 303, 114, 150, 15],
            vec![150, 0x1122, 3, 34],
            vec![0],
        ]
    );
    assert_eq!(strings(&cmds[0])[0], "Picture/fixture_pic.png");
    assert_eq!(strings(&cmds[2])[0], "abc");
}

#[test]
fn screen_effects() {
    assert_eq!(
        ints(&commands("ev_screen")),
        [
            // Screen color: B << 16 | G << 8 | R, frames.
            vec![151, 103 << 16 | 92 << 8 | 81, 24],
            vec![151, 0x64_6464, 36],
            // Shake: strength 5, speed 7, 26 frames.
            vec![280, 0x64, 26],
            // Top byte 0x01 = flash.
            vec![151, 0x0100_0000 | 200 << 16 | 200 << 8 | 200, 30],
            // Zoom: center (10, 7), 150 %, 32 frames.
            vec![290, 2, 32, 0, 0, 10, 7, 150],
            vec![0],
        ]
    );
}

#[test]
fn transitions_party_and_input() {
    // Type 7, 27 frames in the low 16 bits.
    assert_eq!(
        ints(&commands("ev_transition")),
        [vec![160, 7, 0x1_0000 | 27], vec![161], vec![162], vec![0]]
    );

    let party = commands("ev_party");
    // Mode (0-based), member (1-based).
    assert_eq!(party[0].ints, [270, 2, 1]);
    assert_eq!(strings(&party[0])[0], "CharaChip/fixture_hero.png");

    // Key input into V2; input control: byte 1 = dropdown position, 0x01 = confirm key.
    assert_eq!(
        ints(&commands("ev_input")),
        [
            vec![123, 2_000_002, 0x72],
            vec![126, 0x201],
            vec![126, 0x001],
            vec![126, 0x101],
            vec![0],
        ]
    );
}

#[test]
fn media_codes_are_named() {
    for code in [123, 126, 130, 140, 150, 151, 160, 161, 162, 270, 280, 290] {
        assert!(known_command_name(code).is_some(), "code {code}");
    }
}
