//! Event command lists, shared by map event pages and common events.
//!
//! Layout: docs/formats/commands.md.

use crate::error::{FormatError, Result};
use crate::reader::Reader;
use crate::route::{read_command_route, CommandRoute};
use crate::string::WolfString;

/// One event command as stored on disk, before typed decoding.
///
/// Every command has the same generic shape, so lists can always be read even when a command
/// code is unknown (see CLAUDE.md, "Unknown commands").
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize)]
pub struct RawCommand {
    /// Integer arguments. `ints[0]` is the command code; never empty.
    pub ints: Vec<i32>,
    /// Nesting depth in the editor's command list (inside branches and loops).
    pub indent: u8,
    /// String arguments.
    pub strings: Vec<WolfString>,
    /// Movement route, present on "move event" commands (code 201).
    pub route: Option<CommandRoute>,
}

impl RawCommand {
    /// The command code (`ints[0]`), e.g. 101 = show message.
    pub fn code(&self) -> i32 {
        self.ints[0]
    }

    /// Integer arguments after the code.
    pub fn args(&self) -> &[i32] {
        &self.ints[1..]
    }
}

/// Name of a command code whose meaning has been verified with a fixture
/// (docs/formats/commands.md), or `None`.
pub fn known_command_name(code: i32) -> Option<&'static str> {
    Some(match code {
        0 => "end of list",
        99 => "checkpoint",
        101 => "show message",
        102 => "choices",
        103 => "comment",
        106 => "debug text",
        107 => "clear debug text",
        111 => "number condition",
        112 => "string condition",
        121 => "set variable",
        122 => "set string",
        123 => "key input",
        124 => "set variable+",
        126 => "input control",
        130 => "transfer",
        140 => "sound",
        150 => "picture",
        151 => "screen color",
        160 => "transition settings",
        161 => "prepare transition",
        162 => "run transition",
        170 => "loop",
        171 => "break loop",
        172 => "exit event",
        173 => "erase event",
        174 => "return to title",
        175 => "end game",
        176 => "continue loop",
        179 => "loop N times",
        180 => "wait",
        201 => "move event",
        202 => "wait for movement",
        210 => "call common event",
        211 => "reserve common event",
        212 => "label",
        213 => "jump to label",
        250 => "DB management",
        270 => "party graphic",
        280 => "shake",
        290 => "zoom",
        300 => "call common event by name",
        401 => "branch",
        420 => "else branch",
        421 => "cancel branch",
        498 => "loop end",
        499 => "branch end",
        _ => return None,
    })
}

/// Reads `count` commands.
///
/// Per command: `u8` int count (>= 1), that many `i32`, `u8` indent, `u8` string count, that many
/// strings, `u8` terminator. Terminator 0 ends the command; 1 means a movement route follows
/// (seen on code 201 in the editor's sample game). Any other value is an error, so unknown data
/// cannot be skipped silently.
pub(crate) fn read_commands(r: &mut Reader<'_>, count: usize) -> Result<Vec<RawCommand>> {
    // Smallest command: 1 + 4 + 1 + 1 + 1 bytes.
    let mut out = Vec::with_capacity(count.min(r.remaining() / 8));
    for _ in 0..count {
        out.push(read_command(r)?);
    }
    Ok(out)
}

fn read_command(r: &mut Reader<'_>) -> Result<RawCommand> {
    let offset = r.offset();
    let int_count = r.u8()? as usize;
    if int_count == 0 {
        return Err(FormatError::InvalidValue {
            what: "command int count",
            offset,
            value: 0,
        });
    }
    let mut ints = Vec::with_capacity(int_count);
    for _ in 0..int_count {
        ints.push(r.i32()?);
    }
    let indent = r.u8()?;
    let string_count = r.u8()? as usize;
    let mut strings = Vec::with_capacity(string_count);
    for _ in 0..string_count {
        strings.push(r.string()?);
    }
    let term_offset = r.offset();
    let route = match r.u8()? {
        0 => None,
        1 => Some(read_command_route(r)?),
        other => {
            return Err(FormatError::InvalidValue {
                what: "command terminator",
                offset: term_offset,
                value: other.into(),
            })
        }
    };
    Ok(RawCommand {
        ints,
        indent,
        strings,
        route,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn show_message() {
        let data = b"\x01\x65\0\0\0\x00\x01\x03\0\0\0hi\0\x00";
        let mut r = Reader::new(data);
        let cmds = read_commands(&mut r, 1).unwrap();
        assert_eq!(cmds[0].code(), 101);
        assert_eq!(cmds[0].args(), &[] as &[i32]);
        assert_eq!(cmds[0].strings[0].as_bytes(), b"hi");
        assert!(r.is_at_end());
    }

    #[test]
    fn zero_int_count_is_an_error() {
        let mut r = Reader::new(&[0, 0, 0, 0]);
        assert!(matches!(
            read_commands(&mut r, 1),
            Err(FormatError::InvalidValue { offset: 0, .. })
        ));
    }

    #[test]
    fn huge_count_does_not_preallocate() {
        let mut r = Reader::new(&[]);
        assert!(read_commands(&mut r, usize::MAX).is_err());
    }
}
