//! Strings as stored in WOLF RPG Editor data files.

use std::fmt;

use wolf_text::{Decoded, Encoding};

/// A string from a data file, kept as raw bytes.
///
/// Files do not say which encoding they use (2.x: Shift-JIS; 3.x may use UTF-8), so parsers keep
/// the bytes and callers decode with the game's [`Encoding`]. The terminating NUL is not part of
/// the value.
#[derive(Clone, Default, PartialEq, Eq, Hash)]
pub struct WolfString(Vec<u8>);

impl WolfString {
    /// Wraps raw bytes (without terminating NUL).
    pub fn from_bytes(bytes: impl Into<Vec<u8>>) -> Self {
        Self(bytes.into())
    }

    /// The raw bytes, without terminating NUL.
    pub fn as_bytes(&self) -> &[u8] {
        &self.0
    }

    /// `true` for the empty string.
    pub fn is_empty(&self) -> bool {
        self.0.is_empty()
    }

    /// Decodes the string. Never fails; see [`Encoding::decode`].
    pub fn decode(&self, encoding: Encoding) -> Decoded<'_> {
        encoding.decode(&self.0)
    }
}

/// Map key under which [`WolfString`] serializes its raw bytes.
///
/// Serialized output does not know the game's encoding, so a string becomes
/// `{"$wolf_string": "<hex bytes>"}`. Consumers that know the encoding (e.g. `wolf-cli dump`)
/// replace these objects with decoded text.
pub const SERDE_TAG: &str = "$wolf_string";

impl serde::Serialize for WolfString {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        use serde::ser::SerializeMap;
        let hex: String = self.0.iter().map(|b| format!("{b:02x}")).collect();
        let mut map = serializer.serialize_map(Some(1))?;
        map.serialize_entry(SERDE_TAG, &hex)?;
        map.end()
    }
}

impl fmt::Debug for WolfString {
    /// Shows the Shift-JIS reading, which is right for all 2.x data, and marks undecodable bytes.
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let d = self.decode(Encoding::ShiftJis);
        if d.had_errors {
            write!(f, "WolfString({:02x?})", self.0)
        } else {
            write!(f, "{:?}", d.text)
        }
    }
}
