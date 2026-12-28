//! Text handling: Shift-JIS (CP932) decoding, message control codes and text layout.
//!
//! Encoding is a parameter, never hardcoded, so the 3.x UTF-8 variant can be added post-1.0.

use std::borrow::Cow;

/// Character encoding of strings stored in a game's data files.
///
/// WOLF RPG Editor 2.x writes all strings in Shift-JIS (Windows code page 932). 3.x can also
/// write UTF-8; that variant is listed so the type stays open, but 3.x data is rejected before
/// any string is decoded (milestone M1, "2.x only until 1.0").
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum Encoding {
    /// Shift-JIS as Windows writes it (CP932, including the NEC and IBM extensions).
    #[default]
    ShiftJis,
    /// UTF-8.
    Utf8,
}

/// Result of decoding a byte string.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Decoded<'a> {
    /// The decoded text. Invalid sequences are replaced with U+FFFD.
    pub text: Cow<'a, str>,
    /// `true` if any byte sequence was invalid in the chosen encoding.
    pub had_errors: bool,
}

impl Encoding {
    /// Decodes `bytes` without a terminating NUL. Never fails: invalid sequences become U+FFFD
    /// and set [`Decoded::had_errors`], so malformed game text cannot stop loading.
    pub fn decode<'a>(self, bytes: &'a [u8]) -> Decoded<'a> {
        let encoding = match self {
            // WHATWG's Shift_JIS decoder is the CP932 superset, which is what Windows produces.
            Encoding::ShiftJis => encoding_rs::SHIFT_JIS,
            Encoding::Utf8 => encoding_rs::UTF_8,
        };
        let (text, had_errors) = encoding.decode_without_bom_handling(bytes);
        Decoded { text, had_errors }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ascii_is_borrowed() {
        let d = Encoding::ShiftJis.decode(b"Hello, Wolf!");
        assert_eq!(d.text, "Hello, Wolf!");
        assert!(matches!(d.text, Cow::Borrowed(_)));
        assert!(!d.had_errors);
    }

    #[test]
    fn shift_jis_hiragana() {
        // Bytes as stored in tests/fixtures/m0-hello/Data/MapData/Map000.mps.
        let bytes = b"Hello, Wolf! \x82\xb1\x82\xf1\x82\xc9\x82\xbf\x82\xcd";
        let d = Encoding::ShiftJis.decode(bytes);
        assert_eq!(d.text, "Hello, Wolf! こんにちは");
        assert!(!d.had_errors);
    }

    #[test]
    fn cp932_extension_characters() {
        // NEC special character "①" (0x8740) and IBM extension "纊" (0xFA5C) are CP932-only.
        let d = Encoding::ShiftJis.decode(b"\x87\x40\xfa\x5c");
        assert_eq!(d.text, "①纊");
        assert!(!d.had_errors);
    }

    #[test]
    fn invalid_bytes_are_replaced() {
        // A lead byte with no trail byte.
        let d = Encoding::ShiftJis.decode(b"a\x82");
        assert_eq!(d.text, "a\u{FFFD}");
        assert!(d.had_errors);
    }

    #[test]
    fn utf8() {
        let d = Encoding::Utf8.decode("こんにちは".as_bytes());
        assert_eq!(d.text, "こんにちは");
        assert!(!d.had_errors);
    }
}
