//! Parses tests/fixtures/m1-routes (WOLF RPG Editor 2.2961). Expected values: its NOTES.md.

use wolf_formats::{parse_map, MapEvent, MoveCommand};
use wolf_text::Encoding;

fn map() -> wolf_formats::Map {
    let path = concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../tests/fixtures/m1-routes/Data/MapData/Map000.mps"
    );
    let data = std::fs::read(path).unwrap_or_else(|e| panic!("{path}: {e}"));
    parse_map(&data).unwrap()
}

fn event<'a>(map: &'a wolf_formats::Map, name: &str) -> &'a MapEvent {
    map.events
        .iter()
        .find(|e| e.name.decode(Encoding::ShiftJis).text == name)
        .unwrap_or_else(|| panic!("no event {name}"))
}

fn step(code: u8, args: &[i32]) -> MoveCommand {
    MoveCommand {
        code,
        args: args.to_vec(),
    }
}

#[test]
fn events() {
    let map = map();
    let names: Vec<_> = map
        .events
        .iter()
        .map(|e| {
            (
                e.id,
                e.name.decode(Encoding::ShiftJis).text.into_owned(),
                e.x,
                e.y,
            )
        })
        .collect();
    assert_eq!(
        names,
        [
            (0, "ev_hello_world".to_owned(), 10, 7),
            (1, "ev_tile_graphic".to_owned(), 2, 1),
            (2, "ev_move_cmd".to_owned(), 0, 0),
            (3, "ev_two_page".to_owned(), 1, 0),
        ]
    );
}

#[test]
fn tile_graphic_and_custom_route() {
    let map = map();
    let page = &event(&map, "ev_tile_graphic").pages[0];
    assert_eq!(page.graphic_tile, 6);
    assert!(page.graphic.is_empty());
    assert_eq!(page.move_type, 1, "custom route");
    assert_eq!(page.route_options, 3, "repeat + skip if blocked");
    assert_eq!(
        page.move_route,
        [
            step(0x00, &[]),     // move down
            step(0x00, &[]),     // move down
            step(0x2F, &[10]),   // wait 10 frames
            step(0x15, &[1, 0]), // jump (+1, 0)
            step(0x0A, &[]),     // face right
        ]
    );
}

#[test]
fn move_event_command_and_variable() {
    let map = map();
    let cmds = &event(&map, "ev_move_cmd").pages[0].commands;
    let codes: Vec<i32> = cmds.iter().map(|c| c.code()).collect();
    assert_eq!(codes, [201, 121, 0]);

    let mv = &cmds[0];
    assert_eq!(mv.args(), &[-2], "hero");
    let route = mv.route.as_ref().unwrap();
    assert_eq!(route.unknown, [3, 3, 3, 0, 3]);
    assert_eq!(route.flags, 0x06);
    assert_eq!(
        route.steps,
        [step(0x03, &[]), step(0x01, &[]), step(0x2F, &[5])] // up, left, wait 5
    );

    assert_eq!(
        cmds[1].args(),
        &[2_000_000, 1, 0, 0],
        "normal variable 0 = 1"
    );
    assert!(cmds[1].route.is_none());
}

#[test]
fn page_condition() {
    let map = map();
    let ev = event(&map, "ev_two_page");
    assert_eq!(ev.pages.len(), 2);
    let text = |p: usize| {
        ev.pages[p].commands[0].strings[0]
            .decode(Encoding::ShiftJis)
            .text
    };
    assert_eq!(text(0), "Page 1");
    assert_eq!(text(1), "Page 2");
    assert_eq!((ev.pages[0].graphic_tile, ev.pages[1].graphic_tile), (5, 3));

    let unused = (0x20, 1_000_000, 0);
    let c = |p: usize, i: usize| {
        let c = ev.pages[p].conditions[i];
        (c.operator, c.variable, c.value)
    };
    assert!((0..4).all(|i| c(0, i) == unused));
    assert_eq!(c(1, 0), (0x11, 2_000_000, 1), "normal variable 0 >= 1");
    assert!((1..4).all(|i| c(1, i) == unused));
}
