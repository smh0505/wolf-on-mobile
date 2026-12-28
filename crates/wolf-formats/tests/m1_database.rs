//! Databases with values: tests/fixtures/m1-database (see its NOTES.md).

use wolf_formats::{
    parse_database_data, parse_database_project, DatabaseData, DatabaseProject, FieldKind,
    FieldValue, SpecialSetting, WolfString,
};
use wolf_text::Encoding;

fn load(name: &str) -> (DatabaseProject, DatabaseData) {
    let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../tests/fixtures/m1-database/Data/BasicData");
    let read = |ext: &str| std::fs::read(dir.join(format!("{name}.{ext}"))).unwrap();
    (
        parse_database_project(&read("project")).unwrap(),
        parse_database_data(&read("dat")).unwrap(),
    )
}

fn text(s: &WolfString) -> String {
    s.decode(Encoding::ShiftJis).text.into_owned()
}

/// Row values as strings: strings decoded, integers formatted.
fn row(data: &DatabaseData, table: usize, row: usize) -> Vec<String> {
    data.tables[table].rows[row]
        .iter()
        .map(|v| match v {
            FieldValue::Int(i) => i.to_string(),
            FieldValue::Str(s) => text(s),
        })
        .collect()
}

#[test]
fn user_db_items_schema() {
    let (project, data) = load("DataBase");
    let names: Vec<String> = project.types.iter().map(|t| text(&t.name)).collect();
    assert_eq!(names, ["items", "shops", "plain"]);

    let items = &project.types[0];
    assert_eq!(text(&items.note), "items note");
    let fields: Vec<(String, SpecialSetting, i32)> = items
        .fields
        .iter()
        .map(|f| (text(&f.name), f.special, f.default))
        .collect();
    assert_eq!(
        fields,
        [
            ("name".into(), SpecialSetting::None, 0),
            ("price".into(), SpecialSetting::None, 50),
            ("memo".into(), SpecialSetting::None, 0),
            ("kind".into(), SpecialSetting::Choices, 0),
            ("icon".into(), SpecialSetting::FileLoad, 0),
            ("link".into(), SpecialSetting::DbReference, 0),
        ]
    );

    let kind = &items.fields[3];
    let labels: Vec<String> = kind.string_args.iter().map(text).collect();
    assert_eq!(labels, ["武器", "防具", "道具"]);
    assert_eq!(kind.int_args, [0, 1, 2]);

    let icon = &items.fields[4];
    assert_eq!(
        icon.string_args.iter().map(text).collect::<Vec<_>>(),
        ["Picture"]
    );
    assert_eq!(icon.int_args, [0]);

    // Variable DB (2), type 0.
    assert_eq!(items.fields[5].int_args, [2, 0, 0]);

    use FieldKind::{Int, Str};
    assert_eq!(
        data.tables[0].fields,
        [
            Str { index: 0 },
            Int { index: 0 },
            Str { index: 1 },
            Int { index: 1 },
            Str { index: 2 },
            Int { index: 2 }
        ]
    );
}

#[test]
fn user_db_values() {
    let (project, data) = load("DataBase");
    assert_eq!(row(&data, 0, 0), ["sword", "100", "", "0", "", "0"]);
    assert_eq!(row(&data, 0, 1), ["shield", "80", "", "1", "", "0"]);
    assert_eq!(row(&data, 0, 2), ["potion", "15", "回復薬", "2", "", "1"]);
    assert_eq!(row(&data, 1, 0), ["1"]);
    assert_eq!(row(&data, 1, 2), ["5"]);
    assert_eq!(row(&data, 2, 0), ["", "0"]);
    for (t, table) in project.types.iter().zip(&data.tables) {
        assert_eq!(t.fields.len(), table.fields.len());
        assert_eq!(t.data_names.len(), table.rows.len());
        assert_eq!(table.unknown, -2);
    }
}

#[test]
fn data_id_settings_and_row_names() {
    let (project, data) = load("DataBase");
    let settings: Vec<u32> = data.tables.iter().map(|t| t.data_id_setting).collect();
    // items: first string field; shops: user DB type 0; plain: default.
    assert_eq!(settings, [1, 20000, 0]);
    // The editor left `items`' .project row names empty; they come from the `name` column.
    assert!(project.types[0].data_names.iter().all(WolfString::is_empty));
    let names: Vec<String> = (0..3)
        .map(|i| text(data.tables[0].row_name(i).unwrap()))
        .collect();
    assert_eq!(names, ["sword", "shield", "potion"]);
    assert_eq!(data.tables[1].row_name(0), None);

    let (project, data) = load("CDataBase");
    assert_eq!(project.types.len(), 1);
    assert_eq!(text(&project.types[0].name), "party");
    assert_eq!(data.tables[0].data_id_setting, 1);
    let stored: Vec<String> = project.types[0].data_names.iter().map(text).collect();
    assert_eq!(stored, ["hero", "mage"]);
    assert_eq!(row(&data, 0, 0), ["hero", "100"]);
    assert_eq!(row(&data, 0, 1), ["mage", "60"]);
    assert_eq!(text(data.tables[0].row_name(1).unwrap()), "mage");
}
