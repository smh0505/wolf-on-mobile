//! Replaces serialized `WolfString`s with decoded text.

use serde_json::Value;
use wolf_formats::WOLF_STRING_SERDE_TAG;
use wolf_text::Encoding;

/// Walks `value` and turns every `{"$wolf_string": "<hex>"}` object into a JSON string decoded
/// with `encoding`. Strings with invalid bytes keep the decoded text (with U+FFFD) and gain a
/// sibling object `{"text": ..., "raw_hex": ..., "invalid": true}` so nothing is hidden.
pub(crate) fn decode_strings(value: &mut Value, encoding: Encoding) {
    match value {
        Value::Object(map) => {
            if map.len() == 1 {
                if let Some(Value::String(hex)) = map.get(WOLF_STRING_SERDE_TAG) {
                    *value = decode_hex_string(hex, encoding);
                    return;
                }
            }
            for v in map.values_mut() {
                decode_strings(v, encoding);
            }
        }
        Value::Array(items) => {
            for v in items {
                decode_strings(v, encoding);
            }
        }
        _ => {}
    }
}

fn decode_hex_string(hex: &str, encoding: Encoding) -> Value {
    let bytes: Option<Vec<u8>> = (0..hex.len())
        .step_by(2)
        .map(|i| {
            hex.get(i..i + 2)
                .and_then(|h| u8::from_str_radix(h, 16).ok())
        })
        .collect();
    let Some(bytes) = bytes else {
        return Value::String(format!("<bad hex {hex}>"));
    };
    let decoded = encoding.decode(&bytes);
    if decoded.had_errors {
        serde_json::json!({
            "text": decoded.text,
            "raw_hex": hex,
            "invalid": true,
        })
    } else {
        Value::String(decoded.text.into_owned())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;
    use wolf_formats::WolfString;

    #[test]
    fn decodes_nested_strings() {
        let s = WolfString::from_bytes(b"\x82\xb1\x82\xf1".to_vec());
        let mut v = json!({ "a": [serde_json::to_value(&s).unwrap()], "n": 1 });
        decode_strings(&mut v, Encoding::ShiftJis);
        assert_eq!(v, json!({ "a": ["こん"], "n": 1 }));
    }

    #[test]
    fn invalid_bytes_stay_visible() {
        let s = WolfString::from_bytes(b"a\x82".to_vec());
        let mut v = serde_json::to_value(&s).unwrap();
        decode_strings(&mut v, Encoding::ShiftJis);
        assert_eq!(
            v,
            json!({ "text": "a\u{FFFD}", "raw_hex": "6182", "invalid": true })
        );
    }
}
