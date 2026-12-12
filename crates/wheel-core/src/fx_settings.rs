//! Persisted FX / audio toggles (port of the pure parts of `src/utils/fxSettings.js`).
//! Storage access and the Web Audio chime stay in the JS shell.

use serde::{Deserialize, Serialize};
use serde_json::Value;

pub const FX_SETTINGS_KEY: &str = "wheel.fxSettings.v1";

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct FxSettings {
    pub confetti: bool,
    pub led_pulse: bool,
    pub force_reduced_motion: bool,
    pub audio: bool,
}

impl FxSettings {
    /// Defaults: confetti + LED pulse on, forced reduced motion off, audio on
    /// unless the OS prefers reduced motion.
    pub fn defaults(prefers_reduced_motion: bool) -> Self {
        Self {
            confetti: true,
            led_pulse: true,
            force_reduced_motion: false,
            audio: !prefers_reduced_motion,
        }
    }

    pub fn to_json(self) -> String {
        serde_json::to_string(&self).expect("FxSettings serialises")
    }
}

/// Load from a stored JSON string; any corruption yields defaults; only
/// boolean fields override defaults.
pub fn load_fx_settings(raw: Option<&str>, prefers_reduced_motion: bool) -> FxSettings {
    let mut out = FxSettings::defaults(prefers_reduced_motion);
    let Some(raw) = raw.filter(|r| !r.is_empty()) else {
        return out;
    };
    let Ok(parsed) = serde_json::from_str::<Value>(raw) else {
        return out;
    };
    let flag = |k: &str| parsed.get(k).and_then(Value::as_bool);
    if let Some(v) = flag("confetti") {
        out.confetti = v;
    }
    if let Some(v) = flag("ledPulse") {
        out.led_pulse = v;
    }
    if let Some(v) = flag("forceReducedMotion") {
        out.force_reduced_motion = v;
    }
    if let Some(v) = flag("audio") {
        out.audio = v;
    }
    out
}

/// Partial settings as the JS helpers accept (`Boolean(settings?.x)`).
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct PartialFx {
    pub confetti: bool,
    pub led_pulse: bool,
    pub force_reduced_motion: bool,
    pub audio: bool,
}

fn truthy(v: Option<&Value>) -> bool {
    match v {
        None | Some(Value::Null) => false,
        Some(Value::Bool(b)) => *b,
        Some(Value::Number(n)) => n.as_f64().is_some_and(|f| f != 0.0),
        Some(Value::String(s)) => !s.is_empty(),
        Some(_) => true,
    }
}

impl PartialFx {
    /// `None`/`null` JSON means "no settings" (everything falsy).
    pub fn from_json(json: &str) -> Self {
        let v: Value = serde_json::from_str(json).unwrap_or(Value::Null);
        Self {
            confetti: truthy(v.get("confetti")),
            led_pulse: truthy(v.get("ledPulse")),
            force_reduced_motion: truthy(v.get("forceReducedMotion")),
            audio: truthy(v.get("audio")),
        }
    }
}

pub fn motion_reduced(s: PartialFx, prefers_reduced_motion: bool) -> bool {
    prefers_reduced_motion || s.force_reduced_motion
}

pub fn should_spawn_confetti(s: PartialFx, prefers_reduced_motion: bool) -> bool {
    s.confetti && !motion_reduced(s, prefers_reduced_motion)
}

pub fn should_pulse_leds(s: PartialFx, prefers_reduced_motion: bool) -> bool {
    s.led_pulse && !motion_reduced(s, prefers_reduced_motion)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reduced_motion_disables_audio_by_default() {
        assert!(!FxSettings::defaults(true).audio);
        assert!(FxSettings::defaults(false).audio);
        assert!(!load_fx_settings(None, true).audio);
    }

    #[test]
    fn explicit_audio_choice_wins_under_reduced_motion() {
        let stored = FxSettings {
            audio: true,
            ..FxSettings::defaults(true)
        }
        .to_json();
        assert!(load_fx_settings(Some(&stored), true).audio);
    }

    #[test]
    fn confetti_toggle_disables_spawn() {
        let on = PartialFx::from_json(&FxSettings::defaults(false).to_json());
        let off = PartialFx {
            confetti: false,
            ..on
        };
        assert!(should_spawn_confetti(on, false));
        assert!(!should_spawn_confetti(off, false));
    }

    #[test]
    fn reduced_motion_disables_confetti_and_pulse() {
        let base = PartialFx::from_json(&FxSettings::defaults(false).to_json());
        assert!(!should_spawn_confetti(base, true));
        assert!(!should_pulse_leds(base, true));
        let forced = PartialFx {
            force_reduced_motion: true,
            ..base
        };
        assert!(!should_spawn_confetti(forced, false));
        assert!(!should_pulse_leds(forced, false));
        assert!(!should_pulse_leds(
            PartialFx {
                led_pulse: false,
                ..base
            },
            false
        ));
    }

    #[test]
    fn corrupt_storage_falls_back_to_defaults() {
        assert_eq!(
            load_fx_settings(Some("{not json"), false),
            FxSettings::defaults(false)
        );
        assert_eq!(
            load_fx_settings(Some("7"), false),
            FxSettings::defaults(false)
        );
    }

    #[test]
    fn json_key_order_matches_js() {
        assert_eq!(
            FxSettings::defaults(false).to_json(),
            r#"{"confetti":true,"ledPulse":true,"forceReducedMotion":false,"audio":true}"#
        );
    }

    #[test]
    fn audio_guard_is_falsy_without_settings() {
        assert!(!PartialFx::from_json("null").audio);
    }
}
