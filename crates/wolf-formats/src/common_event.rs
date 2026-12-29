//! Common events (`BasicData/CommonEvent.dat`).
//!
//! Layout: docs/formats/common-event.md. Field order follows the community format description
//! djytw/wolf-rpg-formats `commonevent_dat.ksy` (MIT,
//! <https://github.com/djytw/wolf-rpg-formats>), checked against tests/fixtures/m0-hello and the
//! editor's sample game (2.2961). WodiLib (MIT, <https://github.com/kameske/WodiLib>) shows the
//! two strings after the commands and the 1.x difference noted in the format doc.

use crate::command::{read_commands, RawCommand};
use crate::error::{FormatError, Result};
use crate::reader::Reader;
use crate::string::WolfString;

/// File signature, before and after the version marker byte.
const SIGNATURE_HEAD: &[u8] = &[0x00, 0x57, 0x00, 0x00, 0x4F, 0x4C];
const SIGNATURE_TAIL: &[u8] = &[0x46, 0x43, 0x00];

/// Number of common self variables (コモンセルフ変数) per common event; each has a name.
pub const COMMON_SELF_VARIABLE_COUNT: usize = 100;

/// All common events of a game.
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize)]
pub struct CommonEvents {
    /// Byte after the signature; `0x8F` in 2.2961. Also the file's last byte.
    pub version_byte: u8,
    /// Common events in ID order; the editor writes empty slots too.
    pub events: Vec<CommonEvent>,
}

/// One common event.
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize)]
pub struct CommonEvent {
    /// Common event ID (its position in the list).
    pub id: u32,
    /// Start condition (起動条件), low nibble of the trigger byte: `0` triggered (call only),
    /// `1` autorun, `2` parallel, `3` parallel always (verified: 0, 2, 3 in m1-common-events).
    /// With `3` the editor greys out the condition but keeps the stored operator, and the game
    /// ignores the condition (observed by the author with different operators).
    pub trigger: u8,
    /// Comparison operator of the start condition, high nibble of the trigger byte; same codes
    /// as map page conditions (`1` = ≥ verified; `2` when unused).
    pub condition_operator: u8,
    /// Variable tested by the start condition (`2000000` = normal variable 0, as in map pages).
    pub condition_variable: i32,
    /// Value the variable is compared with.
    pub condition_value: i32,
    /// Number of integer input arguments the event takes.
    pub int_arg_count: u8,
    /// Number of string input arguments.
    pub str_arg_count: u8,
    /// Common event name.
    pub name: WolfString,
    /// Event commands, ending with code 0.
    pub commands: Vec<RawCommand>,
    /// First string after the commands; WodiLib calls it the description (説明). Always empty
    /// so far; the 2.2961 editor has no box for it.
    pub description: WolfString,
    /// Second string after the commands: the memo (メモ) (verified in m1-common-events).
    pub memo: WolfString,
    /// Input argument names; 10 slots: 0–4 integer arguments, 5–9 string arguments (the same
    /// numbers as common self variables 0–9).
    pub arg_names: Vec<WolfString>,
    /// Input argument special settings, one byte per slot: `0` none, `1` DB reference, `2`
    /// manual choices (verified; note these differ from the database field codes).
    pub arg_special: Vec<u8>,
    /// String arguments per slot (choice labels, or the `-1`..`-3` option labels of a DB
    /// reference).
    pub arg_string_args: Vec<Vec<WolfString>>,
    /// Integer arguments per slot (choice values, or `[db, type, extra options]` of a DB
    /// reference: `db` `1` = user DB verified, `extra options` `1` = `-1`..`-3` offered).
    pub arg_int_args: Vec<Vec<i32>>,
    /// Default values of the 5 integer argument slots; string arguments have no default.
    pub arg_defaults: Vec<i32>,
    /// Color of the event in the editor's list: 0 black, 1 red, 2 blue, 3 green, 4 purple,
    /// 5 yellow, 6 grey (editor's list; 0, 1, 2, 4 verified).
    pub color: u32,
    /// Names of the 100 common self variables (empty when unnamed). The editor fills empty
    /// names from the argument and return value names.
    pub self_var_names: Vec<WolfString>,
    /// String after the self variable names; WodiLib calls it the footer string. Always empty so
    /// far; meaning unknown.
    pub footer: WolfString,
    /// Name of the return value.
    pub return_name: WolfString,
    /// Common self variable that holds the return value (`-1` = none; verified with 10).
    pub return_variable: i32,
}

/// Parses `CommonEvent.dat`.
pub fn parse_common_events(data: &[u8]) -> Result<CommonEvents> {
    let mut r = Reader::new(data);
    r.expect("common event signature", SIGNATURE_HEAD)?;
    let marker_offset = r.offset();
    let marker = r.u8()?;
    if marker != 0 {
        return Err(FormatError::UnsupportedVersion {
            what: "common event file",
            offset: marker_offset,
            detail: format!("version marker {marker:#04x}; 0x00 is 2.x (0x55 is 3.x)"),
        });
    }
    r.expect("common event signature", SIGNATURE_TAIL)?;
    let version_byte = r.u8()?;
    let count = r.count("common event count", 64)?;
    let mut events = Vec::with_capacity(count);
    for _ in 0..count {
        events.push(read_common_event(&mut r)?);
    }
    let end_offset = r.offset();
    let end = r.u8()?;
    if end != version_byte {
        log::warn!(
            "common event file end byte at {end_offset:#x} is {end:#04x}, header has {version_byte:#04x}"
        );
    }
    if !r.is_at_end() {
        log::warn!(
            "{} trailing bytes in common event file at offset {:#x}",
            r.remaining(),
            r.offset()
        );
    }
    Ok(CommonEvents {
        version_byte,
        events,
    })
}

fn expect_marker(r: &mut Reader<'_>, what: &'static str, marker: u8) -> Result<()> {
    let offset = r.offset();
    let found = r.u8()?;
    if found != marker {
        return Err(FormatError::InvalidValue {
            what,
            offset,
            value: found.into(),
        });
    }
    Ok(())
}

fn read_strings(r: &mut Reader<'_>, what: &'static str) -> Result<Vec<WolfString>> {
    let n = r.count(what, 4)?;
    (0..n).map(|_| r.string()).collect()
}

fn read_i32s(r: &mut Reader<'_>, what: &'static str) -> Result<Vec<i32>> {
    let n = r.count(what, 4)?;
    (0..n).map(|_| r.i32()).collect()
}

fn read_common_event(r: &mut Reader<'_>) -> Result<CommonEvent> {
    expect_marker(r, "common event start marker", 0x8E)?;
    let id = r.u32()?;
    let trigger_byte = r.u8()?;
    let condition_variable = r.i32()?;
    let condition_value = r.i32()?;
    let int_arg_count = r.u8()?;
    let str_arg_count = r.u8()?;
    let name = r.string()?;
    let command_count = r.count("common event command count", 7)?;
    let commands = read_commands(r, command_count)?;
    let description = r.string()?;
    let memo = r.string()?;
    expect_marker(r, "common event argument marker", 0x8F)?;

    let arg_names = read_strings(r, "argument name count")?;
    let special_count = r.count("argument special setting count", 1)?;
    let arg_special = r.bytes(special_count)?.to_vec();
    let n = r.count("argument string list count", 4)?;
    let arg_string_args = (0..n)
        .map(|_| read_strings(r, "argument string count"))
        .collect::<Result<Vec<_>>>()?;
    let n = r.count("argument int list count", 4)?;
    let arg_int_args = (0..n)
        .map(|_| read_i32s(r, "argument int count"))
        .collect::<Result<Vec<_>>>()?;
    let arg_defaults = read_i32s(r, "argument default count")?;
    expect_marker(r, "common event color marker", 0x90)?;

    let color = r.u32()?;
    let self_var_names = (0..COMMON_SELF_VARIABLE_COUNT)
        .map(|_| r.string())
        .collect::<Result<Vec<_>>>()?;
    expect_marker(r, "common event self variable marker", 0x91)?;
    let footer = r.string()?;
    expect_marker(r, "common event return marker", 0x92)?;
    let return_name = r.string()?;
    let return_variable = r.i32()?;
    expect_marker(r, "common event end marker", 0x92)?;

    Ok(CommonEvent {
        id,
        trigger: trigger_byte & 0x0F,
        condition_operator: trigger_byte >> 4,
        condition_variable,
        condition_value,
        int_arg_count,
        str_arg_count,
        name,
        commands,
        description,
        memo,
        arg_names,
        arg_special,
        arg_string_args,
        arg_int_args,
        arg_defaults,
        color,
        self_var_names,
        footer,
        return_name,
        return_variable,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    proptest::proptest! {
        #[test]
        fn never_panics(tail: Vec<u8>) {
            let mut data = SIGNATURE_HEAD.to_vec();
            data.push(0);
            data.extend_from_slice(SIGNATURE_TAIL);
            data.extend_from_slice(&tail);
            let _ = parse_common_events(&data);
        }
    }

    #[test]
    fn reports_3x_marker() {
        let mut data = SIGNATURE_HEAD.to_vec();
        data.push(0x55);
        data.extend_from_slice(SIGNATURE_TAIL);
        data.extend_from_slice(&[0x8F, 0, 0, 0, 0]);
        assert!(matches!(
            parse_common_events(&data),
            Err(FormatError::UnsupportedVersion { offset: 6, .. })
        ));
    }
}
