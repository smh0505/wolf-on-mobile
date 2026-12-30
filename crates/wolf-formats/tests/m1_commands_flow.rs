//! Flow commands: tests/fixtures/m1-commands-flow (see its NOTES.md for the commands as entered
//! in the editor).

use wolf_formats::{known_command_name, parse_map, RawCommand, WolfString};
use wolf_text::Encoding;

fn commands(event: &str) -> Vec<RawCommand> {
    let data = std::fs::read(
        std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("../../tests/fixtures/m1-commands-flow/Data/MapData/Map000.mps"),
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

/// (indent, ints, strings) per command, for compact comparisons.
fn lines(cmds: &[RawCommand]) -> Vec<(u8, Vec<i32>, Vec<String>)> {
    cmds.iter()
        .map(|c| {
            (
                c.indent,
                c.ints.clone(),
                c.strings.iter().map(text).collect(),
            )
        })
        .collect()
}

fn line(indent: u8, ints: &[i32], strings: &[&str]) -> (u8, Vec<i32>, Vec<String>) {
    (
        indent,
        ints.to_vec(),
        strings.iter().map(|s| s.to_string()).collect(),
    )
}

#[test]
fn loops() {
    let got = lines(&commands("ev_loop"));
    let expected = vec![
        line(0, &[170], &[]),
        line(1, &[121, 2_000_000, 1, 0, 0x100], &[]),
        // V0 >= 3 (operator 1): break loop.
        line(1, &[111, 1, 2_000_000, 3, 1], &[]),
        line(1, &[401, 1], &[]),
        line(2, &[171], &[]),
        line(2, &[0], &[]),
        line(1, &[499], &[]),
        // V0 = 1 (operator 2): continue loop.
        line(1, &[111, 1, 2_000_000, 1, 2], &[]),
        line(1, &[401, 1], &[]),
        line(2, &[176], &[]),
        line(2, &[0], &[]),
        line(1, &[499], &[]),
        line(1, &[101], &["loop"]),
        line(1, &[0], &[]),
        line(0, &[498], &[]),
        // Loop 4 times, then loop V1 times: the count is a constant or a variable reference.
        line(0, &[179, 4], &[]),
        line(1, &[101], &["n"]),
        line(1, &[0], &[]),
        line(0, &[498], &[]),
        line(0, &[179, 2_000_001], &[]),
        line(1, &[101], &["m"]),
        line(1, &[0], &[]),
        line(0, &[498], &[]),
        line(0, &[0], &[]),
    ];
    assert_eq!(got, expected);
}

#[test]
fn labels() {
    let got = lines(&commands("ev_label"));
    let expected = vec![
        line(0, &[212], &["L1"]),
        line(0, &[121, 2_000_000, 1, 0, 0x100], &[]),
        // V0 < 5 (operator 4): jump to L1.
        line(0, &[111, 1, 2_000_000, 5, 4], &[]),
        line(0, &[401, 1], &[]),
        line(1, &[213], &["L1"]),
        line(1, &[0], &[]),
        line(0, &[499], &[]),
        line(0, &[212], &["L2"]),
        line(0, &[0], &[]),
    ];
    assert_eq!(got, expected);
}

#[test]
fn wait_and_editor_commands() {
    let got = lines(&commands("ev_wait"));
    let expected = vec![
        line(0, &[180, 30], &[]),
        line(0, &[202], &[]),
        line(0, &[103], &["note here"]),
        line(0, &[106], &["dbg"]),
        line(0, &[107], &[]),
        // Three checkpoints: all store 0, no per-checkpoint number.
        line(0, &[99, 0], &[]),
        line(0, &[99, 0], &[]),
        line(0, &[99, 0], &[]),
        line(0, &[0], &[]),
    ];
    assert_eq!(got, expected);
}

#[test]
fn erase_exit_reserve_and_system() {
    let ints =
        |ev: &str| -> Vec<Vec<i32>> { commands(ev).iter().map(|c| c.ints.clone()).collect() };
    // Erase: target, fade frames; -2 = this event, 15 = ev_target.
    assert_eq!(
        ints("ev_erase"),
        [vec![173, -2, 0], vec![173, 15, 20], vec![0]]
    );
    assert_eq!(
        lines(&commands("ev_exit")),
        [
            line(0, &[101], &["before"]),
            line(0, &[172], &[]),
            line(0, &[101], &["after"]),
            line(0, &[0], &[]),
        ]
    );
    // Reserve common event 0 (ce_args); the editor allows no arguments.
    assert_eq!(ints("ev_reserve"), [vec![211, 500_000, 0], vec![0]]);
    assert_eq!(ints("ev_system"), [vec![174], vec![175], vec![0]]);
}

#[test]
fn flow_codes_are_named() {
    for code in [
        99, 103, 106, 107, 170, 171, 172, 173, 174, 175, 176, 179, 180, 202, 211, 212, 213, 498,
    ] {
        assert!(known_command_name(code).is_some(), "code {code}");
    }
}
