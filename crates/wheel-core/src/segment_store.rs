//! Segment + spin-history (de)serialisation and validation
//! (port of the pure parts of `src/utils/segmentStore.js`). `localStorage`
//! access stays in the JS shell, which passes raw strings in and out.

use serde_json::{Map, Value, json};
use std::fmt;

pub const STORAGE_KEY: &str = "wheel.segments.v1";
pub const HISTORY_KEY: &str = "wheel.spinHistory.v1";
pub const MIN_SEGMENTS: usize = 2;
pub const MAX_HISTORY: usize = 50;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SegmentError {
    /// The raw string was not valid JSON (message text differs from V8's).
    Parse(String),
    Invalid(String),
}

impl fmt::Display for SegmentError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Parse(m) => write!(f, "JSON parse error: {m}"),
            Self::Invalid(m) => f.write_str(m),
        }
    }
}

impl std::error::Error for SegmentError {}

fn invalid(m: impl Into<String>) -> SegmentError {
    SegmentError::Invalid(m.into())
}

pub fn serialize_segments(segments: &[Value]) -> String {
    json!({ "version": 1, "segments": segments }).to_string()
}

pub fn deserialize_segments(raw: &str) -> Result<Vec<Value>, SegmentError> {
    let parsed: Value =
        serde_json::from_str(raw).map_err(|e| SegmentError::Parse(e.to_string()))?;
    let Some(Value::Array(segments)) = parsed.get("segments") else {
        return Err(invalid("invalid segments payload"));
    };
    if segments.len() < MIN_SEGMENTS {
        return Err(invalid(format!("need at least {MIN_SEGMENTS} segments")));
    }
    for s in segments {
        let ok = s.as_object().is_some_and(|o| {
            o.get("label").is_some_and(Value::is_string)
                && o.get("color").is_some_and(Value::is_number)
        });
        if !ok {
            return Err(invalid("segment requires label:string and color:number"));
        }
        if let Some(w) = s.get("weight")
            && !w.as_f64().is_some_and(|f| f.is_finite() && f >= 0.0)
        {
            return Err(invalid("segment weight must be a non-negative number"));
        }
    }
    Ok(segments.clone())
}

/// Stored value (or nothing/invalid) -> segments, else a copy of `fallback`.
pub fn load_segments(fallback: &[Value], raw: Option<&str>) -> Vec<Value> {
    raw.filter(|r| !r.is_empty())
        .and_then(|r| deserialize_segments(r).ok())
        .unwrap_or_else(|| fallback.to_vec())
}

/// Payload to persist, rejecting fewer than [`MIN_SEGMENTS`].
pub fn save_segments_payload(segments: &[Value]) -> Result<String, SegmentError> {
    if segments.len() < MIN_SEGMENTS {
        return Err(invalid(format!("need at least {MIN_SEGMENTS} segments")));
    }
    Ok(serialize_segments(segments))
}

pub fn export_preset(segments: &[Value]) -> String {
    serialize_segments(segments)
}

pub fn import_preset(raw: &str) -> Result<Vec<Value>, SegmentError> {
    deserialize_segments(raw)
}

fn parse_history(raw: Option<&str>) -> Vec<Value> {
    match raw
        .filter(|r| !r.is_empty())
        .map(serde_json::from_str::<Value>)
    {
        None => Vec::new(),
        Some(Ok(Value::Array(a))) => a,
        Some(_) => Vec::new(),
    }
}

/// New history (newest first, capped at [`MAX_HISTORY`]) after recording `label` at `at`.
pub fn push_spin_history(raw: Option<&str>, label: &str, at: &str) -> Vec<Value> {
    let mut hist = parse_history(raw);
    let mut entry = Map::new();
    entry.insert("label".into(), Value::String(label.into()));
    entry.insert("at".into(), Value::String(at.into()));
    hist.insert(0, Value::Object(entry));
    hist.truncate(MAX_HISTORY);
    hist
}

pub fn load_spin_history(raw: Option<&str>) -> Vec<Value> {
    parse_history(raw)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sample() -> Vec<Value> {
        vec![
            json!({"label": "A", "color": 0xff0000}),
            json!({"label": "B", "color": 0x00ff00}),
        ]
    }

    #[test]
    fn serialize_round_trip() {
        let raw = serialize_segments(&sample());
        assert_eq!(deserialize_segments(&raw).unwrap(), sample());
        assert_eq!(import_preset(&export_preset(&sample())).unwrap(), sample());
    }

    #[test]
    fn rejects_fewer_than_min_segments() {
        let raw = json!({"version": 1, "segments": [{"label": "x", "color": 1}]}).to_string();
        let err = deserialize_segments(&raw).unwrap_err();
        assert!(err.to_string().contains(&MIN_SEGMENTS.to_string()));
        assert!(save_segments_payload(&sample()[..1]).is_err());
    }

    #[test]
    fn accepts_optional_non_negative_weight() {
        let ok = serialize_segments(&[
            json!({"label": "A", "color": 1, "weight": 3}),
            json!({"label": "B", "color": 2}),
        ]);
        assert_eq!(deserialize_segments(&ok).unwrap()[0]["weight"], 3);
        let bad = serialize_segments(&[
            json!({"label": "A", "color": 1, "weight": -1}),
            json!({"label": "B", "color": 2}),
        ]);
        assert!(deserialize_segments(&bad).is_err());
        let null_w = serialize_segments(&[
            json!({"label": "A", "color": 1, "weight": null}),
            json!({"label": "B", "color": 2}),
        ]);
        assert!(deserialize_segments(&null_w).is_err());
    }

    #[test]
    fn rejects_bad_shapes() {
        assert!(matches!(
            deserialize_segments("{bad"),
            Err(SegmentError::Parse(_))
        ));
        for raw in ["null", "[]", "{}", r#"{"segments":"x"}"#] {
            assert_eq!(
                deserialize_segments(raw).unwrap_err(),
                invalid("invalid segments payload"),
                "{raw}"
            );
        }
        let bad = r#"{"segments":[{"label":"a","color":"red"},{"label":"b","color":1}]}"#;
        assert_eq!(
            deserialize_segments(bad).unwrap_err(),
            invalid("segment requires label:string and color:number")
        );
    }

    #[test]
    fn load_falls_back() {
        assert_eq!(load_segments(&sample(), None), sample());
        assert_eq!(load_segments(&sample(), Some("garbage")), sample());
        let stored = serialize_segments(&[
            json!({"label": "Z", "color": 1}),
            json!({"label": "Y", "color": 2}),
        ]);
        assert_eq!(load_segments(&sample(), Some(&stored))[0]["label"], "Z");
    }

    #[test]
    fn history_is_newest_first_and_capped() {
        let mut raw: Option<String> = None;
        for i in 0..60 {
            let h = push_spin_history(raw.as_deref(), &format!("L{i}"), "2026-01-01T00:00:00.000Z");
            raw = Some(Value::Array(h).to_string());
        }
        let h = load_spin_history(raw.as_deref());
        assert_eq!(h.len(), MAX_HISTORY);
        assert_eq!(h[0]["label"], "L59");
    }

    #[test]
    fn history_ignores_corrupt_storage() {
        assert!(load_spin_history(Some("{oops")).is_empty());
        assert!(load_spin_history(Some("{}")).is_empty());
        assert_eq!(push_spin_history(Some("5"), "x", "t").len(), 1);
    }
}
