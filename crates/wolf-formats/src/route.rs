//! Movement routes, used by event pages (custom movement) and the "move event" command.
//!
//! Layout: docs/formats/mps.md, "Move route step" and "Move route in a command".

use crate::error::Result;
use crate::reader::Reader;

/// Trailer after every route step: `01 00` in every step of the editor's sample game (2.2961).
const STEP_TRAILER: [u8; 2] = [0x01, 0x00];

/// One step of a movement route.
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize)]
pub struct MoveCommand {
    /// Movement code, e.g. 0x16 = turn right, 0x2F = wait (community parser's table).
    pub code: u8,
    /// Arguments.
    pub args: Vec<i32>,
}

/// The movement route attached to a "move event" command (code 201).
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize)]
pub struct CommandRoute {
    /// Five bytes before the flags; `03 03 03 00 03` in the sample game. Not yet decoded
    /// (possibly animation speed, move speed, frequency).
    pub unknown: [u8; 5],
    /// Route option flags: `0x04` wait until completed, `0x01` repeat action, `0x02` skip if
    /// unable to move (m1-routes: `0x06`, verified with the author's settings).
    pub flags: u8,
    /// The steps.
    pub steps: Vec<MoveCommand>,
}

/// Reads a `u32` step count and that many steps.
pub(crate) fn read_steps(r: &mut Reader<'_>) -> Result<Vec<MoveCommand>> {
    // Smallest step: code, argument count, 2-byte trailer.
    let count = r.count("move route length", 4)?;
    let mut steps = Vec::with_capacity(count);
    for _ in 0..count {
        steps.push(read_step(r)?);
    }
    Ok(steps)
}

/// Reads the route that follows a command whose terminator is 1.
pub(crate) fn read_command_route(r: &mut Reader<'_>) -> Result<CommandRoute> {
    let mut unknown = [0u8; 5];
    unknown.copy_from_slice(r.bytes(5)?);
    let flags = r.u8()?;
    let steps = read_steps(r)?;
    Ok(CommandRoute {
        unknown,
        flags,
        steps,
    })
}

/// `u8` code, `u8` argument count, `i32` × count, then the 2-byte trailer.
fn read_step(r: &mut Reader<'_>) -> Result<MoveCommand> {
    let code = r.u8()?;
    let arg_count = r.u8()? as usize;
    let mut args = Vec::with_capacity(arg_count);
    for _ in 0..arg_count {
        args.push(r.i32()?);
    }
    let offset = r.offset();
    let trailer = r.bytes(2)?;
    if trailer != STEP_TRAILER {
        // Not an error yet: only one editor version has been observed.
        log::warn!("move step trailer at offset {offset:#x} is {trailer:02x?}, expected 01 00");
    }
    Ok(MoveCommand { code, args })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn command_route() {
        // Shape of the route in the sample game's title map: turn right, wait 2 frames.
        let data = b"\x03\x03\x03\x00\x03\x02\x02\0\0\0\x16\x00\x01\x00\x2f\x01\x02\0\0\0\x01\x00";
        let mut r = Reader::new(data);
        let route = read_command_route(&mut r).unwrap();
        assert_eq!(route.flags, 2);
        assert_eq!(
            route.steps,
            [
                MoveCommand {
                    code: 0x16,
                    args: vec![]
                },
                MoveCommand {
                    code: 0x2f,
                    args: vec![2]
                }
            ]
        );
        assert!(r.is_at_end());
    }
}
