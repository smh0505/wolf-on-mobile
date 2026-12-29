//! Variable, string, condition, choice and DB commands: tests/fixtures/m1-commands-vars
//! (see its NOTES.md for the settings as entered in the editor).

use wolf_formats::{parse_map, RawCommand, WolfString};
use wolf_text::Encoding;

fn commands(event: &str) -> Vec<RawCommand> {
    let data = std::fs::read(
        std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("../../tests/fixtures/m1-commands-vars/Data/MapData/Map000.mps"),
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
fn set_variable_operators_and_targets() {
    let cmds = commands("ev_set");
    let v = ints(&cmds);
    // Normal variable 0 = 5, then every assignment operator with the constant 2. Byte 1 of the
    // flags = assignment operator: = += -= *= /= %= lower upper abs angle sin cos; angle is
    // stored with high nibble F (0xF9).
    assert_eq!(v[0], [121, 2_000_000, 5, 0, 0]);
    let assign: Vec<i32> = v[1..12].iter().map(|c| c[4] >> 8).collect();
    assert_eq!(assign, [1, 2, 3, 4, 5, 6, 7, 8, 0xF9, 0xA, 0xB]);
    // Normal variable 1 = normal variable 0 [op] 4; calculation operator in the high nibble
    // of byte 1: + - * / % & random.
    let calc: Vec<i32> = v[12..19]
        .iter()
        .map(|c| {
            assert_eq!(&c[..4], [121, 2_000_001, 2_000_000, 4]);
            c[4] >> 12
        })
        .collect();
    assert_eq!(calc, [0, 1, 2, 3, 4, 5, 6]);
    // Random 1..6: calculation operator 6.
    assert_eq!(v[19], [121, 2_000_002, 1, 6, 0x6000]);
    // This event's self variables 0 and 9, system variable 0.
    assert_eq!(v[20], [121, 1_100_000, 1, 0, 0]);
    assert_eq!(v[21], [121, 1_100_009, 1, 0, 0]);
    assert_eq!(v[22], [121, 9_000_000, 1, 0, 0]);
    // V[V[0]] = 1: flag 0x10 = "variable in variable" on the target.
    assert_eq!(v[23], [121, 2_000_000, 1, 0, 0x10]);
    assert_eq!(v[24], [0]);
}

#[test]
fn set_string() {
    let cmds = commands("ev_str");
    // Low byte of ints[2] = source (0 text, 1 string variable, 2 number as text); byte 1 =
    // operator (0 =, 1 +=).
    assert_eq!(cmds[0].ints, [122, 3_000_000, 0]);
    assert_eq!(strings(&cmds[0]), ["hello"]);
    assert_eq!(cmds[1].ints, [122, 3_000_000, 0x100]);
    assert_eq!(strings(&cmds[1]), ["!"]);
    assert_eq!(cmds[2].ints, [122, 3_000_001, 1, 3_000_000]);
    assert_eq!(cmds[3].ints, [122, 3_000_002, 2, 2_000_000]);
}

#[test]
fn set_variable_plus_character() {
    let cmds = commands("ev_plus");
    // 0x1000 = character; -2 hero, -1 this event; field 0 = X, 4 = height above ground.
    assert_eq!(cmds[0].ints, [124, 2_000_004, 0x1000, -2, 0]);
    assert_eq!(cmds[1].ints, [124, 2_000_005, 0x1000, -1, 4]);
}

#[test]
fn number_and_string_conditions() {
    let cmds = commands("ev_cond");
    let codes: Vec<(i32, u8)> = cmds.iter().map(|c| (c.code(), c.indent)).collect();
    // Branch layout: condition, 401 per branch, bodies one level deeper ending with 0,
    // 420 else, 499 end.
    assert_eq!(
        &codes[..13],
        [
            (111, 0),
            (401, 0),
            (101, 1),
            (0, 1),
            (401, 0),
            (101, 1),
            (0, 1),
            (401, 0),
            (101, 1),
            (0, 1),
            (420, 0),
            (101, 1),
            (0, 1)
        ]
    );
    assert_eq!(codes[13], (499, 0));
    // 0x13 = 3 branches + else; (variable, value, operator) per branch: > >= =.
    assert_eq!(
        cmds[0].ints,
        [111, 0x13, 2_000_000, 1, 0, 2_000_000, 2, 1, 2_000_000, 3, 2]
    );
    assert_eq!(cmds[1].ints, [401, 1]);
    assert_eq!(cmds[10].ints, [420, 0]);
    // <= < != and bitwise AND.
    assert_eq!(
        cmds[14].ints,
        [111, 3, 2_000_000, 4, 3, 2_000_000, 5, 4, 2_000_000, 6, 5]
    );
    assert_eq!(cmds[25].ints, [111, 1, 2_000_000, 7, 6]);
    // String condition: 4 branches + else; each int = variable | operator << 28
    // (0 equals, 1 not equal, 2 contains, 3 starts with).
    let s = &cmds[30];
    assert_eq!(
        s.ints,
        [
            112,
            0x14,
            3_000_000,
            0x2000_0000 | 3_000_000,
            0x1000_0000 | 3_000_000,
            0x3000_0000 | 3_000_000
        ]
    );
    assert_eq!(strings(s), ["hello", "ell", "bye", "hell"]);
}

#[test]
fn choices() {
    let cmds = commands("ev_choice");
    // Low nibble = choice count, high nibble = cancel: 0 own branch (421), 3 = choice 2.
    assert_eq!(cmds[0].ints, [102, 3]);
    assert_eq!(strings(&cmds[0]), ["A", "B", "C"]);
    let branches: Vec<Vec<i32>> = cmds
        .iter()
        .filter(|c| c.indent == 0 && matches!(c.code(), 401 | 421 | 499))
        .map(|c| c.ints.clone())
        .collect();
    // Choice branches are numbered from 2.
    assert_eq!(
        branches,
        [
            vec![401, 2],
            vec![401, 3],
            vec![401, 4],
            vec![421, 0],
            vec![499],
            vec![401, 2],
            vec![401, 3],
            vec![499]
        ]
    );
    let second = cmds.iter().find(|c| c.ints == [102, 0x32]).unwrap();
    assert_eq!(strings(second), ["X", "Y"]);
}

#[test]
fn db_management() {
    let cmds = commands("ev_db");
    // type, data, field, flags, variable. Flags byte 1: 0x02 user DB (0x00 variable DB),
    // 0x10 read into the variable; byte 2: names used for type / data / field.
    assert_eq!(cmds[0].ints, [250, 0, 1, 1, 0x1200, 2_000_006]);
    assert_eq!(cmds[1].ints, [250, 0, 0, 1, 0, 2_000_006]);
    assert_eq!(cmds[2].ints, [250, 0, 2, 1, 0x07_1200, 2_000_006]);
    assert_eq!(strings(&cmds[2]), ["", "items", "potion", "price"]);
    // Number of data in `items` into V7-0 (spare variable set 7, variable 0).
    assert_eq!(cmds[3].ints, [250, 0, -1, 0, 0x01_1200, 2_700_000]);
    assert_eq!(strings(&cmds[3]), ["", "items", "", ""]);
}
