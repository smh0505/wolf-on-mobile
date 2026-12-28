//! Errors returned by every parser in this crate.

/// A data file could not be parsed. Every variant carries the byte offset where parsing stopped,
/// so a bad file can be inspected with a hex viewer.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum FormatError {
    /// The data ended before a value could be read.
    #[error("unexpected end of data at offset {offset:#x}: need {needed} bytes, {available} left")]
    UnexpectedEof {
        /// Offset of the value that could not be read.
        offset: usize,
        /// Bytes the value needs.
        needed: usize,
        /// Bytes left in the input.
        available: usize,
    },

    /// A fixed byte sequence (file signature or section marker) did not match.
    #[error("bad {what} at offset {offset:#x}: expected {expected:02x?}, found {found:02x?}")]
    BadMagic {
        /// What was being checked, e.g. "map signature".
        what: &'static str,
        /// Offset of the sequence.
        offset: usize,
        /// The bytes the format requires.
        expected: &'static [u8],
        /// The bytes actually present (at most as many as expected).
        found: Vec<u8>,
    },

    /// A count or length field holds a value the format does not allow.
    #[error("invalid {what} at offset {offset:#x}: {value}")]
    InvalidValue {
        /// The field, e.g. "map width".
        what: &'static str,
        /// Offset of the field.
        offset: usize,
        /// The value read.
        value: i64,
    },

    /// The file was written by an editor version this build does not support (e.g. 3.x).
    #[error("unsupported {what} version at offset {offset:#x}: {detail}")]
    UnsupportedVersion {
        /// The file kind, e.g. "map".
        what: &'static str,
        /// Offset of the version marker.
        offset: usize,
        /// What was found, in words.
        detail: String,
    },
}

/// Result type of this crate.
pub type Result<T> = std::result::Result<T, FormatError>;
