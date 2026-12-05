//! wasm-bindgen surface. Thin: every function delegates to the pure modules.
//! JSON strings carry structured data across the boundary.

use crate::crypto::{CryptoRng, Rng, SeededRng, SequenceRng};
use crate::{
    config, contrast, crypto, fx_settings, math, segment_store, share, spin, weighted, wheel,
};
use serde_json::Value;
use wasm_bindgen::prelude::*;

fn js_err(e: impl std::fmt::Display) -> JsError {
    JsError::new(&e.to_string())
}

fn parse_segments(json: &str) -> Result<Vec<Value>, JsError> {
    match serde_json::from_str::<Value>(json).map_err(js_err)? {
        Value::Array(a) => Ok(a),
        _ => Err(js_err("segments must be a JSON array")),
    }
}

fn to_json(v: Vec<Value>) -> String {
    Value::Array(v).to_string()
}

// math
#[wasm_bindgen]
pub fn normalize_angle_rad(angle: f64) -> f64 {
    math::normalize_angle_rad(angle)
}
#[wasm_bindgen]
pub fn deg_to_rad(d: f64) -> f64 {
    math::deg_to_rad(d)
}
#[wasm_bindgen]
pub fn rad_to_deg(r: f64) -> f64 {
    math::rad_to_deg(r)
}

// crypto / random
#[wasm_bindgen]
pub fn random_float() -> f64 {
    crypto::random_float(&mut CryptoRng)
}
#[wasm_bindgen]
pub fn random_float_range(min: f64, max: f64) -> f64 {
    crypto::random_float_range(&mut CryptoRng, min, max)
}
#[wasm_bindgen]
pub fn random_signed_range(range: f64) -> f64 {
    crypto::random_signed_range(&mut CryptoRng, range)
}
#[wasm_bindgen]
pub fn random_index(len: usize) -> usize {
    crypto::random_index(&mut CryptoRng, len)
}

/// Deterministic stream for parity tests: ops are `[kind, a, b]` triples flattened
/// as strings in JSON, e.g. `[["float"],["range",2,5],["signed",3],["index",6]]`.
#[wasm_bindgen]
pub fn seeded_ops(seed: u32, ops_json: &str) -> Result<Vec<f64>, JsError> {
    let ops: Vec<Vec<Value>> = serde_json::from_str(ops_json).map_err(js_err)?;
    let mut rng = SeededRng::new(seed);
    let num = |op: &[Value], i: usize| op.get(i).and_then(Value::as_f64).unwrap_or(0.0);
    ops.iter()
        .map(|op| match op.first().and_then(Value::as_str) {
            Some("float") => Ok(rng.next_f64()),
            Some("range") => Ok(crypto::random_float_range(&mut rng, num(op, 1), num(op, 2))),
            Some("signed") => Ok(crypto::random_signed_range(&mut rng, num(op, 1))),
            Some("index") => Ok(crypto::random_index(&mut rng, num(op, 1) as usize) as f64),
            _ => Err(js_err("unknown op")),
        })
        .collect()
}

// weighted
#[wasm_bindgen]
pub fn normalize_weights(weights: &[f64]) -> Vec<f64> {
    weighted::normalize_weights(weights)
}
#[wasm_bindgen]
pub fn pick_weighted_index(weights: &[f64]) -> i32 {
    weighted::pick_weighted_index(weights, &mut CryptoRng).map_or(-1, |i| i as i32)
}
/// Deterministic variant: `rands` supplies the random floats in draw order.
#[wasm_bindgen]
pub fn pick_weighted_index_with(weights: &[f64], rands: &[f64]) -> i32 {
    weighted::pick_weighted_index(weights, &mut SequenceRng::new(rands)).map_or(-1, |i| i as i32)
}
#[wasm_bindgen]
pub fn angle_for_segment_index(index: f64, count: f64) -> f64 {
    weighted::angle_for_segment_index(index, count, &mut CryptoRng)
}
#[wasm_bindgen]
pub fn angle_for_segment_index_with(index: f64, count: f64, rand: f64) -> f64 {
    weighted::angle_for_segment_index(index, count, &mut SequenceRng::new(&[rand]))
}

// contrast
#[wasm_bindgen]
pub fn relative_luminance(c: f64) -> f64 {
    contrast::relative_luminance(c)
}
#[wasm_bindgen]
pub fn contrast_ratio(a: f64, b: f64) -> f64 {
    contrast::contrast_ratio(a, b)
}
#[wasm_bindgen]
pub fn best_text_color(c: f64) -> f64 {
    contrast::best_text_color(c)
}
#[wasm_bindgen]
pub fn to_css_hex(c: f64) -> String {
    contrast::to_css_hex(c)
}
/// `segments_json`: `[{label, color}]`; returns the warnings as a JSON array.
#[wasm_bindgen]
pub fn audit_segment_contrast(segments_json: &str, min_ratio: f64) -> Result<String, JsError> {
    let segs: Vec<(String, f64)> = parse_segments(segments_json)?
        .iter()
        .map(|s| {
            (
                s["label"].as_str().unwrap_or_default().to_string(),
                s["color"].as_f64().unwrap_or(0.0),
            )
        })
        .collect();
    serde_json::to_string(&contrast::audit_segment_contrast(&segs, min_ratio)).map_err(js_err)
}

// fx settings
#[wasm_bindgen]
pub fn fx_settings_key() -> String {
    fx_settings::FX_SETTINGS_KEY.into()
}
#[wasm_bindgen]
pub fn default_fx_settings(prefers: bool) -> String {
    fx_settings::FxSettings::defaults(prefers).to_json()
}
#[wasm_bindgen]
pub fn load_fx_settings(raw: Option<String>, prefers: bool) -> String {
    fx_settings::load_fx_settings(raw.as_deref(), prefers).to_json()
}
#[wasm_bindgen]
pub fn motion_reduced(settings_json: &str, prefers: bool) -> bool {
    fx_settings::motion_reduced(fx_settings::PartialFx::from_json(settings_json), prefers)
}
#[wasm_bindgen]
pub fn should_spawn_confetti(settings_json: &str, prefers: bool) -> bool {
    fx_settings::should_spawn_confetti(fx_settings::PartialFx::from_json(settings_json), prefers)
}
#[wasm_bindgen]
pub fn should_pulse_leds(settings_json: &str, prefers: bool) -> bool {
    fx_settings::should_pulse_leds(fx_settings::PartialFx::from_json(settings_json), prefers)
}
/// Guard for the Web Audio chime (the audio call itself stays in JS).
#[wasm_bindgen]
pub fn should_play_result_cue(settings_json: &str) -> bool {
    fx_settings::PartialFx::from_json(settings_json).audio
}

// segment store
#[wasm_bindgen]
pub fn segments_key() -> String {
    segment_store::STORAGE_KEY.into()
}
#[wasm_bindgen]
pub fn history_key() -> String {
    segment_store::HISTORY_KEY.into()
}
#[wasm_bindgen]
pub fn min_segments() -> usize {
    segment_store::MIN_SEGMENTS
}
#[wasm_bindgen]
pub fn serialize_segments(segments_json: &str) -> Result<String, JsError> {
    Ok(segment_store::serialize_segments(&parse_segments(
        segments_json,
    )?))
}
/// Validate and return the segments as a JSON array; throws on invalid input.
#[wasm_bindgen]
pub fn deserialize_segments(raw: &str) -> Result<String, JsError> {
    segment_store::deserialize_segments(raw)
        .map(to_json)
        .map_err(js_err)
}
#[wasm_bindgen]
pub fn load_segments(fallback_json: &str, raw: Option<String>) -> Result<String, JsError> {
    Ok(to_json(segment_store::load_segments(
        &parse_segments(fallback_json)?,
        raw.as_deref(),
    )))
}
/// Payload to store; throws when fewer than the minimum number of segments.
#[wasm_bindgen]
pub fn save_segments_payload(segments_json: &str) -> Result<String, JsError> {
    segment_store::save_segments_payload(&parse_segments(segments_json)?).map_err(js_err)
}
#[wasm_bindgen]
pub fn export_preset(segments_json: &str) -> Result<String, JsError> {
    serialize_segments(segments_json)
}
#[wasm_bindgen]
pub fn import_preset(raw: &str) -> Result<String, JsError> {
    deserialize_segments(raw)
}
/// Returns the new history as JSON (the caller persists it); `at` is an ISO timestamp.
#[wasm_bindgen]
pub fn push_spin_history(raw: Option<String>, label: &str, at: &str) -> String {
    to_json(segment_store::push_spin_history(raw.as_deref(), label, at))
}
#[wasm_bindgen]
pub fn load_spin_history(raw: Option<String>) -> String {
    to_json(segment_store::load_spin_history(raw.as_deref()))
}

// share
#[wasm_bindgen]
pub fn encode_spin_share(winner: &str, segments_json: &str) -> Result<String, JsError> {
    let labels: Vec<String> = serde_json::from_str(segments_json).map_err(js_err)?;
    Ok(share::encode_spin_share(winner, &labels))
}
/// Decoded payload as JSON, or `undefined` when the hash holds no valid share.
#[wasm_bindgen]
pub fn decode_spin_share(hash: &str) -> Option<String> {
    share::decode_spin_share(hash).map(|v| v.to_string())
}

// wheel geometry
/// `[index, segmentStart, segmentEnd]` for the segment under the pointer.
#[wasm_bindgen]
pub fn current_segment(count: usize, wheel_angle: f64) -> Vec<f64> {
    let (i, s, e) = wheel::current_segment(count, wheel_angle);
    vec![i as f64, s, e]
}

#[wasm_bindgen]
pub fn pointer_angle() -> f64 {
    wheel::POINTER_ANGLE
}

// config
#[wasm_bindgen]
pub fn app_config_json(stored_segments: Option<String>) -> String {
    config::app_config(stored_segments.as_deref()).to_string()
}

/// Spin controller; the JS shell owns the frame loop and completion callback.
#[wasm_bindgen]
pub struct SpinController {
    inner: spin::SpinController,
    seeded: Option<SeededRng>,
}

#[wasm_bindgen]
impl SpinController {
    #[wasm_bindgen(constructor)]
    pub fn new(initial_angle: f64, friction: f64) -> Self {
        Self {
            inner: spin::SpinController::new(initial_angle, friction),
            seeded: None,
        }
    }
    /// Deterministic controller (parity tests only).
    pub fn seeded(initial_angle: f64, friction: f64, seed: u32) -> Self {
        Self {
            inner: spin::SpinController::new(initial_angle, friction),
            seeded: Some(SeededRng::new(seed)),
        }
    }
    pub fn set_segment_weights(&mut self, weights: &[f64]) {
        self.inner.set_segment_weights(weights);
    }
    pub fn start_spin(&mut self) -> bool {
        match &mut self.seeded {
            Some(r) => self.inner.start_spin(r),
            None => self.inner.start_spin(&mut CryptoRng),
        }
    }
    pub fn update(&mut self) -> f64 {
        self.inner.update()
    }
    /// Final angle in degrees the first time it is called after a spin ends, else `undefined`.
    pub fn take_completed(&mut self) -> Option<f64> {
        self.inner.take_completed()
    }
    #[wasm_bindgen(getter)]
    pub fn is_spinning(&self) -> bool {
        self.inner.is_spinning
    }
    #[wasm_bindgen(getter)]
    pub fn angular_velocity(&self) -> f64 {
        self.inner.angular_velocity
    }
    #[wasm_bindgen(getter)]
    pub fn current_angle(&self) -> f64 {
        self.inner.current_angle
    }
    #[wasm_bindgen(getter)]
    pub fn friction(&self) -> f64 {
        self.inner.friction
    }
    #[wasm_bindgen(getter)]
    pub fn is_accelerating(&self) -> bool {
        self.inner.is_accelerating()
    }
    /// Index chosen by the last weighted spin, or -1.
    #[wasm_bindgen(getter)]
    pub fn last_target_index(&self) -> i32 {
        self.inner.last_target_index.map_or(-1, |i| i as i32)
    }
}
