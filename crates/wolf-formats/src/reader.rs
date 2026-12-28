//! Bounds-checked little-endian reader used by all parsers.
//!
//! Every read returns an error instead of panicking, and no length read from the file is used
//! to allocate before it has been checked against the bytes actually left, so malformed or
//! hostile files cannot crash the player or exhaust memory.

use crate::error::{FormatError, Result};
use crate::string::WolfString;

/// Cursor over a byte slice.
#[derive(Debug, Clone)]
pub(crate) struct Reader<'a> {
    data: &'a [u8],
    pos: usize,
}

impl<'a> Reader<'a> {
    pub(crate) fn new(data: &'a [u8]) -> Self {
        Self { data, pos: 0 }
    }

    /// Current offset from the start of the input.
    pub(crate) fn offset(&self) -> usize {
        self.pos
    }

    /// Bytes left to read.
    pub(crate) fn remaining(&self) -> usize {
        self.data.len() - self.pos
    }

    /// `true` when all input has been read.
    pub(crate) fn is_at_end(&self) -> bool {
        self.remaining() == 0
    }

    /// Reads `n` bytes.
    pub(crate) fn bytes(&mut self, n: usize) -> Result<&'a [u8]> {
        if n > self.remaining() {
            return Err(FormatError::UnexpectedEof {
                offset: self.pos,
                needed: n,
                available: self.remaining(),
            });
        }
        let out = &self.data[self.pos..self.pos + n];
        self.pos += n;
        Ok(out)
    }

    pub(crate) fn u8(&mut self) -> Result<u8> {
        Ok(self.bytes(1)?[0])
    }

    pub(crate) fn u32(&mut self) -> Result<u32> {
        let b = self.bytes(4)?;
        Ok(u32::from_le_bytes([b[0], b[1], b[2], b[3]]))
    }

    pub(crate) fn i32(&mut self) -> Result<i32> {
        let b = self.bytes(4)?;
        Ok(i32::from_le_bytes([b[0], b[1], b[2], b[3]]))
    }

    /// Reads a `u32` count and checks that `count * min_item_size` bytes are still available,
    /// so the count can be used for `Vec::with_capacity`.
    pub(crate) fn count(&mut self, what: &'static str, min_item_size: usize) -> Result<usize> {
        let offset = self.pos;
        let n = self.u32()? as usize;
        let needed = n.saturating_mul(min_item_size.max(1));
        if needed > self.remaining() {
            return Err(FormatError::InvalidValue {
                what,
                offset,
                value: n as i64,
            });
        }
        Ok(n)
    }

    /// Checks a fixed byte sequence.
    pub(crate) fn expect(&mut self, what: &'static str, expected: &'static [u8]) -> Result<()> {
        let offset = self.pos;
        let take = expected.len().min(self.remaining());
        let found = &self.data[self.pos..self.pos + take];
        if found != expected {
            return Err(FormatError::BadMagic {
                what,
                offset,
                expected,
                found: found.to_vec(),
            });
        }
        self.pos += expected.len();
        Ok(())
    }

    /// Reads a string: `u32` byte length (including the terminating NUL), then the bytes.
    ///
    /// Verified against tests/fixtures/m0-hello (`Map000.mps`: length 24 for a 23-byte message).
    /// A length of 0 is read as the empty string. A missing NUL is tolerated (the bytes are kept
    /// as they are) and logged, since the editor never writes one but hand-edited files might.
    pub(crate) fn string(&mut self) -> Result<WolfString> {
        let offset = self.pos;
        let len = self.u32()? as usize;
        let raw = self.bytes(len)?;
        let text = match raw.split_last() {
            Some((0, rest)) => rest,
            Some(_) => {
                log::warn!("string at offset {offset:#x} has no NUL terminator");
                raw
            }
            None => raw,
        };
        Ok(WolfString::from_bytes(text))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn integers_are_little_endian() {
        let mut r = Reader::new(&[0x14, 0, 0, 0, 0xff, 0xff, 0xff, 0xff]);
        assert_eq!(r.u32().unwrap(), 20);
        assert_eq!(r.i32().unwrap(), -1);
        assert!(r.is_at_end());
    }

    #[test]
    fn eof_reports_offset() {
        let mut r = Reader::new(&[1, 2, 3, 4, 5]);
        r.u32().unwrap();
        assert_eq!(
            r.u32(),
            Err(FormatError::UnexpectedEof {
                offset: 4,
                needed: 4,
                available: 1
            })
        );
    }

    #[test]
    fn string_strips_nul() {
        let mut r = Reader::new(b"\x03\0\0\0ab\0");
        assert_eq!(r.string().unwrap().as_bytes(), b"ab");
    }

    #[test]
    fn empty_strings() {
        let mut r = Reader::new(b"\x01\0\0\0\0\0\0\0\0");
        assert!(r.string().unwrap().is_empty());
        assert!(r.string().unwrap().is_empty());
    }

    #[test]
    fn string_without_nul_keeps_bytes() {
        let mut r = Reader::new(b"\x02\0\0\0ab");
        assert_eq!(r.string().unwrap().as_bytes(), b"ab");
    }

    #[test]
    fn huge_string_length_is_eof_not_allocation() {
        let mut r = Reader::new(b"\xff\xff\xff\x7fab");
        assert!(matches!(
            r.string(),
            Err(FormatError::UnexpectedEof { offset: 4, .. })
        ));
    }

    #[test]
    fn count_checks_remaining_bytes() {
        let mut r = Reader::new(&[3, 0, 0, 0, 1, 2, 3, 4, 5, 6, 7, 8]);
        assert_eq!(
            r.clone().count("items", 4),
            Err(FormatError::InvalidValue {
                what: "items",
                offset: 0,
                value: 3
            })
        );
        assert_eq!(r.count("items", 2).unwrap(), 3);
    }

    #[test]
    fn expect_reports_found_bytes() {
        let mut r = Reader::new(b"WOLFX");
        let err = r.expect("signature", b"WOLFM").unwrap_err();
        assert_eq!(
            err,
            FormatError::BadMagic {
                what: "signature",
                offset: 0,
                expected: b"WOLFM",
                found: b"WOLFX".to_vec()
            }
        );
    }

    proptest::proptest! {
        #[test]
        fn reads_never_panic(data: Vec<u8>, ops: Vec<u8>) {
            let mut r = Reader::new(&data);
            for op in ops {
                let _ = match op % 5 {
                    0 => r.u8().map(drop),
                    1 => r.u32().map(drop),
                    2 => r.string().map(drop),
                    3 => r.count("n", 4).map(drop),
                    _ => r.expect("m", b"WOLF"),
                };
            }
        }
    }
}
