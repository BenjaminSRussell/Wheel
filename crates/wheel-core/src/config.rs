//! Centralised application configuration (port of `src/config/appConfig.js`).
//! Exposed to the JS shell as one JSON document.

use crate::segment_store::load_segments;
use crate::spin::PHYSICS;
use serde_json::{Value, json};

pub fn default_wheel_segments() -> Vec<Value> {
    [
        ("Haunted House", 0x1a0a00),
        ("Pumpkin Patch", 0xff6600),
        ("Witch's Brew", 0x4b0082),
        ("Ghost Town", 0xcccccc),
        ("Blood Moon", 0x8b0000),
        ("Candy Corn", 0xffa500),
        ("Black Cat", 0x0a0a0a),
        ("Graveyard", 0x2f4f2f),
    ]
    .into_iter()
    .map(|(label, color)| json!({ "label": label, "color": color }))
    .collect()
}

pub fn physics_config() -> Value {
    json!({
        "friction": PHYSICS.friction,
        "initialVelocityMin": PHYSICS.initial_velocity_min,
        "initialVelocityMax": PHYSICS.initial_velocity_max,
        "maxVelocityMin": PHYSICS.max_velocity_min,
        "maxVelocityMax": PHYSICS.max_velocity_max,
        "accelerationRate": PHYSICS.acceleration_rate,
        "minVelocityThreshold": PHYSICS.min_velocity_threshold,
        "positionThreshold": PHYSICS.position_threshold,
        "minTurns": PHYSICS.min_turns,
        "maxTurns": PHYSICS.max_turns,
    })
}

/// Full `APP_CONFIG`. `stored_segments` is the raw `localStorage` value, if any.
pub fn app_config(stored_segments: Option<&str>) -> Value {
    let segments = load_segments(&default_wheel_segments(), stored_segments);
    let physics = physics_config();
    json!({
        "wheel": {
            "segments": segments,
            "innerRadius": 0.0,
            "outerRadius": 3.6,
            "pointerLength": 1.0,
            "pointerWidth": 0.4,
            "pointerColor": 0xff4500,
            "pointerPosition": { "x": 0, "y": 4.0, "z": 0.5 },
            "ledCount": 16,
            "ledRadius": 3.7,
            "ledSize": 0.08,
            "ledColors": [0xff6600, 0xff4500, 0xff8c00, 0xffa500],
        },
        "physics": physics,
        "confetti": {
            "particleCount": 50,
            "streamDuration": 10000,
            "burstInterval": 200,
            "colors": [0xff6600, 0x8b0000, 0x4b0082, 0x000000, 0xffa500, 0x663399],
            "particleSize": 0.1,
            "initialPosition": { "xRange": 8, "yMin": 8, "yMax": 12, "zRange": 5 },
            "velocity": { "xRange": 0.002, "zRange": 0.001, "yMin": -0.008, "yMax": -0.012 },
            "rotation": { "range": 0.05 },
            "physics": {
                "gravity": 0.0008,
                "airResistance": 0.998,
                "windEffect": 0.0002,
                "turbulence": 0.0005,
                "maxLife": 15,
                "mouseInteraction": { "radius": 2.0, "strength": 0.0008 },
            },
            "bounds": { "yMin": -10 },
        },
        "ui": {
            "title": "Decision Wheel",
            "buttonText": "SPIN THE WHEEL!",
            "buttonDisabledText": "SPINNING...",
            "buttonCooldown": 2000,
        },
        "scene": {
            "backgroundColor": 0x0a0a0a,
            "ambientLightIntensity": 0.6,
            "directionalLightIntensity": 0.8,
            "cameraPosition": { "x": 0, "y": 0, "z": 12 },
            "cameraFov": 50,
        },
        "animation": {
            "frameDelta": 0.016,
            "resizeDebounceMs": 100,
            "ledPulseSpeed": 3.0,
            "ledIntensityBase": 0.8,
        },
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn defaults_have_eight_segments() {
        let c = app_config(None);
        assert_eq!(c["wheel"]["segments"].as_array().unwrap().len(), 8);
        assert_eq!(c["wheel"]["segments"][0]["label"], "Haunted House");
        assert_eq!(c["physics"]["friction"], 0.96);
    }

    #[test]
    fn stored_segments_override_defaults() {
        let raw = r#"{"version":1,"segments":[{"label":"A","color":1},{"label":"B","color":2}]}"#;
        assert_eq!(
            app_config(Some(raw))["wheel"]["segments"]
                .as_array()
                .unwrap()
                .len(),
            2
        );
        assert_eq!(
            app_config(Some("junk"))["wheel"]["segments"]
                .as_array()
                .unwrap()
                .len(),
            8
        );
    }
}
