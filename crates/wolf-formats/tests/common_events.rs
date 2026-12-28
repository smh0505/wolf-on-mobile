//! `CommonEvent.dat` from the authored fixtures.

use wolf_formats::{parse_common_events, COMMON_SELF_VARIABLE_COUNT};

#[test]
fn m0_hello_empty_common_events() {
    let data = std::fs::read(
        std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("../../tests/fixtures/m0-hello/Data/BasicData/CommonEvent.dat"),
    )
    .unwrap();
    let file = parse_common_events(&data).unwrap();
    assert_eq!(file.version_byte, 0x8F);
    // The author deleted every default common event; the editor keeps 11 empty slots.
    assert_eq!(file.events.len(), 11);
    for (i, e) in file.events.iter().enumerate() {
        assert_eq!(e.id as usize, i);
        assert!(e.name.is_empty() && e.memo.is_empty());
        assert_eq!(e.trigger, 0);
        assert_eq!(e.condition_variable, 2_000_000);
        assert_eq!((e.int_arg_count, e.str_arg_count), (0, 0));
        assert_eq!(e.commands.len(), 1);
        assert_eq!(e.commands[0].code(), 0);
        assert_eq!(e.arg_names.len(), 10);
        assert_eq!(e.arg_special, [0; 10]);
        assert_eq!(e.arg_defaults, [0; 5]);
        assert_eq!(e.self_var_names.len(), COMMON_SELF_VARIABLE_COUNT);
        assert!(e.self_var_names.iter().all(|n| n.is_empty()));
        assert_eq!(e.return_variable, -1);
    }
}

// --- tests/fixtures/m1-common-events (see its NOTES.md) ---

fn m1_dir() -> std::path::PathBuf {
    std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../tests/fixtures/m1-common-events/Data")
}

fn m1_common_events() -> Vec<wolf_formats::CommonEvent> {
    let data = std::fs::read(m1_dir().join("BasicData/CommonEvent.dat")).unwrap();
    parse_common_events(&data).unwrap().events
}

fn text(s: &wolf_formats::WolfString) -> String {
    s.decode(wolf_text::Encoding::ShiftJis).text.into_owned()
}

fn texts(v: &[wolf_formats::WolfString]) -> Vec<String> {
    v.iter().map(text).collect()
}

#[test]
fn m1_ce_args_arguments_and_return_value() {
    let events = m1_common_events();
    assert_eq!(events.len(), 11);
    let e = &events[0];
    assert_eq!(text(&e.name), "ce_args");
    assert_eq!(e.trigger, 0); // triggered (call only)
    assert_eq!((e.int_arg_count, e.str_arg_count), (3, 1));
    // Slots 0-4 are integer arguments, 5-9 string arguments.
    assert_eq!(
        texts(&e.arg_names),
        ["count", "kind", "item", "", "", "label", "", "", "", ""]
    );
    // 0 none, 2 manual choices, 1 DB reference.
    assert_eq!(e.arg_special, [0, 2, 1, 0, 0, 0, 0, 0, 0, 0]);
    assert_eq!(texts(&e.arg_string_args[1]), ["赤", "青"]);
    assert_eq!(e.arg_int_args[1], [0, 1]);
    // DB reference: user DB (1), type 0, -1..-3 options on; their labels.
    assert_eq!(e.arg_int_args[2], [1, 0, 1]);
    assert_eq!(texts(&e.arg_string_args[2]), ["none", "", ""]);
    // Only integer arguments have defaults.
    assert_eq!(e.arg_defaults, [7, 1, 0, 0, 0]);
    assert_eq!(e.color, 1); // red
    assert_eq!(text(&e.memo), "memo text");
    assert!(e.description.is_empty() && e.footer.is_empty());
    assert_eq!(text(&e.return_name), "result");
    assert_eq!(e.return_variable, 10);
    // Self variables 1, 2, 5 were filled in by the editor from the argument names.
    let named: Vec<(usize, String)> = e
        .self_var_names
        .iter()
        .enumerate()
        .filter(|(_, n)| !n.is_empty())
        .map(|(i, n)| (i, text(n)))
        .collect();
    assert_eq!(
        named,
        [
            (0, "first".to_string()),
            (1, "kind".to_string()),
            (2, "item".to_string()),
            (5, "label".to_string()),
            (10, "result_var".to_string()),
        ]
    );
    // Common self variable n is 1600000 + n (operation fields not decoded yet).
    assert_eq!(e.commands[0].ints, [121, 1_600_010, 1_600_000, 1, 0]);
}

#[test]
fn m1_start_conditions_and_colors() {
    let events = m1_common_events();
    let auto = &events[1];
    assert_eq!(text(&auto.name), "ce_auto");
    assert_eq!(auto.trigger, 2); // parallel
    assert_eq!(auto.condition_operator, 1); // >=
    assert_eq!(
        (auto.condition_variable, auto.condition_value),
        (2_000_000, 1)
    );
    assert_eq!(auto.color, 2); // blue
    assert_eq!(auto.return_variable, -1);

    let always = &events[2];
    assert_eq!(text(&always.name), "ce_always");
    assert_eq!(always.trigger, 3); // parallel always: condition greyed out, left at defaults
    assert_eq!(always.condition_operator, 2);
    assert_eq!(
        (always.condition_variable, always.condition_value),
        (2_000_000, 0)
    );
    assert_eq!(always.color, 0); // black
}

#[test]
fn m1_map_event_calls_common_event() {
    let data = std::fs::read(m1_dir().join("MapData/Map000.mps")).unwrap();
    let map = wolf_formats::parse_map(&data).unwrap();
    let ev = map
        .events
        .iter()
        .find(|e| text(&e.name) == "ev_call")
        .unwrap();
    let cmds = &ev.pages[0].commands;
    // 300: call by name; the name is the first string, ints[1] unused (0).
    assert_eq!(cmds[0].ints, [300, 0, 0x0100_1013, 3, 0, 0, 0, 2_000_001]);
    assert_eq!(texts(&cmds[0].strings), ["ce_args", "abc"]);
    // 210: call by number; common event 0 is 500000 + 0, name string empty.
    assert_eq!(
        cmds[1].ints,
        [210, 500_000, 0x0100_1013, 3, 0, 0, 0, 2_000_001]
    );
    assert_eq!(texts(&cmds[1].strings), ["", "abc"]);
}
