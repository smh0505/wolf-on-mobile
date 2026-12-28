//! Text handling: Shift-JIS (CP932) decoding, message control codes and text layout.
//!
//! Encoding is a parameter, never hardcoded, so the 3.x UTF-8 variant can be added post-1.0.

use std::borrow::Cow;

/// Character encoding of strings stored in a game's data files.
///
/// Files do not record their encoding; it follows the Windows code page of the editor edition
/// that wrote them. The original (Japanese) 2.x editor writes Shift-JIS (code page 932,
/// verified with m0-hello). The Korean edition is expected to write CP949 and the English edition
/// Windows-1252; both still need a fixture. 3.x can also write UTF-8; that variant keeps the type
/// open, but 3.x data is rejected before any string is decoded (milestone M1, "2.x only until
/// 1.0").
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum Encoding {
    /// Shift-JIS as Windows writes it (CP932, including the NEC and IBM extensions).
    /// Japanese editor edition.
    #[default]
    ShiftJis,
    /// Korean as Windows writes it (CP949: EUC-KR plus the Unified Hangul Code extension).
    /// Korean editor edition (expected; not yet verified with a fixture).
    Cp949,
    /// Western European Windows code page 1252. Assumed for the English editor edition; not
    /// yet verified with a fixture.
    Windows1252,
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
            // WHATWG's "EUC-KR" decoder is windows-949, i.e. CP949 including UHC.
            Encoding::Cp949 => encoding_rs::EUC_KR,
            Encoding::Windows1252 => encoding_rs::WINDOWS_1252,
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
    fn cp949_hangul() {
        let d = Encoding::Cp949.decode(b"\xbe\xc8\xb3\xe7\xc7\xcf\xbc\xbc\xbf\xe4");
        assert_eq!(d.text, "안녕하세요");
        assert!(!d.had_errors);
    }

    #[test]
    fn cp949_uhc_extension() {
        // "똠" (0x8C63) exists only in the UHC extension, not in plain EUC-KR.
        let d = Encoding::Cp949.decode(b"\x8c\x63\xb9\xe6\xb0\xa2\xc7\xcf");
        assert_eq!(d.text, "똠방각하");
        assert!(!d.had_errors);
    }

    #[test]
    fn windows_1252_accents_and_dash() {
        let d = Encoding::Windows1252.decode(b"caf\xe9 \x97 na\xefve");
        assert_eq!(d.text, "café — naïve");
        assert!(!d.had_errors);
    }

    #[test]
    fn same_bytes_differ_by_encoding() {
        // Why the encoding must be chosen per game: 0xE9 is "é" in 1252 but half of a
        // two-byte character in Shift-JIS.
        assert_eq!(Encoding::Windows1252.decode(b"\xe9").text, "é");
        assert!(Encoding::ShiftJis.decode(b"\xe9").had_errors);
    }

    #[test]
    fn utf8() {
        let d = Encoding::Utf8.decode("こんにちは".as_bytes());
        assert_eq!(d.text, "こんにちは");
        assert!(!d.had_errors);
    }
}
