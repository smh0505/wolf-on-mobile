//! Remaining database settings: tests/fixtures/m1-database-2 (see its NOTES.md for the
//! settings as entered in the editor).

use wolf_formats::{
    parse_database_data, parse_database_project, parse_map, DatabaseData, DatabaseProject,
    FieldValue, RawCommand, SpecialSetting, WolfString,
};
use wolf_text::Encoding;

fn path(rel: &str) -> std::path::PathBuf {
    std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../tests/fixtures/m1-database-2/Data")
        .join(rel)
}

fn load(name: &str) -> (DatabaseProject, DatabaseData) {
    let read = |ext: &str| std::fs::read(path(&format!("BasicData/{name}.{ext}"))).unwrap();
    (
        parse_database_project(&read("project")).unwrap(),
        parse_database_data(&read("dat")).unwrap(),
    )
}

fn text(s: &WolfString) -> String {
    s.decode(Encoding::ShiftJis).text.into_owned()
}

fn commands(event: &str) -> Vec<RawCommand> {
    let map = parse_map(&std::fs::read(path("MapData/Map000.mps")).unwrap()).unwrap();
    let ev = map
        .events
        .into_iter()
        .find(|e| text(&e.name) == event)
        .unwrap();
    ev.pages.into_iter().next().unwrap().commands
}

#[test]
fn db_references_and_file_load() {
    let (project, data) = load("DataBase");
    let names: Vec<String> = project.types.iter().map(|t| text(&t.name)).collect();
    assert_eq!(
        names,
        [
            "items",
            "shops",
            "plain",
            "refs",
            "same_prev",
            "sync_var",
            "sync_sys"
        ]
    );

    let refs = &project.types[3];
    // Typed in the type memo: the editor has no per-field memo box.
    assert_eq!(text(&refs.note), "field memo");
    let fields: Vec<(String, SpecialSetting, Vec<i32>)> = refs
        .fields
        .iter()
        .map(|f| (text(&f.name), f.special, f.int_args.clone()))
        .collect();
    // DB reference [db, type, options]: 0 system, 1 user, 3 common event; options 1 = "-1 to -3".
    // File load [1] = "skip folder name on save" ticked.
    assert_eq!(
        fields,
        [
            ("ref_sys".into(), SpecialSetting::DbReference, vec![0, 0, 0]),
            ("ref_ce".into(), SpecialSetting::DbReference, vec![3, 0, 0]),
            (
                "ref_user_opt".into(),
                SpecialSetting::DbReference,
                vec![1, 0, 1]
            ),
            ("icon2".into(), SpecialSetting::FileLoad, vec![1]),
        ]
    );
    // The ticked options store three empty labels.
    assert_eq!(refs.fields[2].string_args.len(), 3);
    assert!(refs.fields[2].string_args.iter().all(WolfString::is_empty));
    assert_eq!(
        refs.fields[3]
            .string_args
            .iter()
            .map(text)
            .collect::<Vec<_>>(),
        ["Picture"]
    );

    let row: Vec<String> = data.tables[3].rows[0]
        .iter()
        .map(|v| match v {
            FieldValue::Int(i) => i.to_string(),
            FieldValue::Str(s) => text(s),
        })
        .collect();
    assert_eq!(row, ["0", "1", "2", "hello.png"]);
    // Setting 1: row name from the first string field; here .project has it too.
    assert_eq!(text(data.tables[3].row_name(0).unwrap()), "hello.png");
    assert_eq!(text(&refs.data_names[0]), "hello.png");
}

#[test]
fn data_id_settings() {
    let (_, data) = load("DataBase");
    let settings: Vec<u32> = data.tables.iter().map(|t| t.data_id_setting).collect();
    // same_prev: 2; sync_var: user DB type 3; sync_sys: system DB type 0.
    assert_eq!(settings, [1, 20000, 0, 1, 2, 20003, 10000]);
}

#[test]
fn normal_variable_names_grow() {
    let (project, data) = load("SysDatabase");
    // Type 14 通常変数名: V0–V8 after the author added V7 and V8.
    assert_eq!(text(&project.types[14].name), "通常変数名");
    assert_eq!(project.types[14].data_names.len(), 9);
    assert_eq!(data.tables[14].rows.len(), 9);
}

#[test]
fn db_management_on_system_db() {
    let cmds = commands("ev_sysdb");
    // Flags byte 1: 0x01 system DB, 0x10 read into the variable. Type 1, data 2, field 0 into V8.
    assert_eq!(cmds[0].ints, [250, 1, 2, 0, 0x1100, 2_000_008]);
    assert!(cmds[0].strings.iter().all(WolfString::is_empty));

    let cmds = commands("ev_db");
    assert_eq!(cmds[3].ints, [250, 0, -1, 0, 0x01_1200, 2_000_007]);
}
