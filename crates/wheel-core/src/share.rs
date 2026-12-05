//! Shareable spin result via URL hash (`#spin=<base64url(json)>`),
//! port of `encodeSpinShare` / `decodeSpinShare` from `src/main.js`.

use base64::{
    Engine, alphabet,
    engine::{DecodePaddingMode, GeneralPurpose, GeneralPurposeConfig},
};
use serde_json::{Value, json};

/// URL-safe, no padding on encode; lenient on decode like `atob` (padding optional,
/// non-canonical trailing bits accepted).
const ENGINE: GeneralPurpose = GeneralPurpose::new(
    &alphabet::URL_SAFE,
    GeneralPurposeConfig::new()
        .with_encode_padding(false)
        .with_decode_padding_mode(DecodePaddingMode::Indifferent)
        .with_decode_allow_trailing_bits(true),
);

pub fn encode_spin_share(winner: &str, segments: &[String]) -> String {
    let json = json!({ "v": 1, "winner": winner, "segments": segments }).to_string();
    format!("#spin={}", ENGINE.encode(json))
}

/// Extract and decode the first `spin=` token after `#`, `&` or `?`.
pub fn decode_spin_share(hash: &str) -> Option<Value> {
    let token = find_token(hash)?;
    let bytes = ENGINE.decode(token).ok()?;
    let text = String::from_utf8(bytes).ok()?;
    serde_json::from_str(&text).ok()
}

fn find_token(hash: &str) -> Option<&str> {
    hash.char_indices()
        .filter(|(_, c)| matches!(c, '#' | '&' | '?'))
        .find_map(|(i, _)| {
            let rest = hash[i + 1..].strip_prefix("spin=")?;
            let end = rest
                .find(|c: char| !(c.is_ascii_alphanumeric() || c == '-' || c == '_'))
                .unwrap_or(rest.len());
            (end > 0).then(|| &rest[..end])
        })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn round_trips_unicode() {
        let segs = vec![
            "Witch's Brew".to_string(),
            "Caf\u{e9} \u{1F383}".to_string(),
        ];
        let hash = encode_spin_share("Caf\u{e9} \"x\"", &segs);
        let v = decode_spin_share(&hash).unwrap();
        assert_eq!(v["winner"], "Caf\u{e9} \"x\"");
        assert_eq!(v["segments"][1], segs[1]);
        assert_eq!(v["v"], 1);
    }

    #[test]
    fn encoded_hash_is_url_safe() {
        let h = encode_spin_share("??>>~~", &[]);
        assert!(h.starts_with("#spin="));
        assert!(!h.trim_start_matches("#spin=").contains(['+', '/', '=']));
    }

    #[test]
    fn rejects_garbage() {
        assert!(decode_spin_share("").is_none());
        assert!(decode_spin_share("#other=1").is_none());
        assert!(decode_spin_share("#spin=").is_none());
        assert!(decode_spin_share("#spin=!!!").is_none());
        assert!(decode_spin_share("#spin=Zm9v").is_none()); // "foo" is not JSON
    }

    #[test]
    fn finds_token_after_other_params() {
        let h = encode_spin_share("A", &[]);
        let tok = h.trim_start_matches("#spin=");
        assert!(decode_spin_share(&format!("?a=1&spin={tok}")).is_some());
    }
}
