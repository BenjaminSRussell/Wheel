//! Native parity: wheel-core output vs goldens produced by the ORIGINAL JS
//! (`node parity/gen_golden.mjs`). Floats compare with 1e-9 relative tolerance
//! (absolute below magnitude 1): V8 and Rust libm may differ by a few ulps in
//! `pow`/trig; everything else is exact. Non-finite numbers are encoded in the
//! golden as `{"$num": "NaN" | "Infinity" | "-Infinity"}`.

use serde_json::{Value, json};
use std::f64::consts::PI;
use wheel_core::crypto::{Rng, SeededRng, SequenceRng};
use wheel_core::*;

const TOL: f64 = 1e-9;

fn golden(name: &str) -> Value {
    let p = format!(
        "{}/../../parity/golden/{name}.json",
        env!("CARGO_MANIFEST_DIR")
    );
    serde_json::from_str(&std::fs::read_to_string(&p).unwrap_or_else(|e| panic!("{p}: {e}")))
        .unwrap()
}

fn as_f(v: &Value) -> Option<f64> {
    match v {
        Value::Number(n) => n.as_f64(),
        Value::Object(o) if o.len() == 1 => {
            o.get("$num").and_then(Value::as_str).map(|s| match s {
                "NaN" => f64::NAN,
                "Infinity" => f64::INFINITY,
                _ => f64::NEG_INFINITY,
            })
        }
        _ => None,
    }
}

fn num(v: &Value) -> f64 {
    as_f(v).unwrap_or_else(|| panic!("not a number: {v}"))
}

fn nums(v: &Value) -> Vec<f64> {
    v.as_array().unwrap().iter().map(num).collect()
}

/// Deep compare (`want` = golden, `got` = Rust).
fn close(want: &Value, got: &Value, path: &str) {
    // serde_json maps non-finite f64 to null; golden NaN <-> got null counts as NaN.
    let got_f = as_f(got).or_else(|| got.is_null().then_some(f64::NAN));
    if let (Some(a), Some(b)) = (as_f(want), got_f) {
        let ok = (a.is_nan() && b.is_nan())
            || a == b
            || (a - b).abs() <= TOL * a.abs().max(b.abs()).max(1.0);
        assert!(ok, "{path}: want {a:e}, got {b:e}");
        return;
    }
    match (want, got) {
        (Value::Array(a), Value::Array(b)) => {
            assert_eq!(a.len(), b.len(), "{path}: array length");
            for (i, (x, y)) in a.iter().zip(b).enumerate() {
                close(x, y, &format!("{path}[{i}]"));
            }
        }
        (Value::Object(a), Value::Object(b)) => {
            assert_eq!(
                a.keys().collect::<Vec<_>>(),
                b.keys().collect::<Vec<_>>(),
                "{path}: keys/order"
            );
            for (k, x) in a {
                close(x, &b[k], &format!("{path}.{k}"));
            }
        }
        _ => assert_eq!(want, got, "{path}"),
    }
}

fn cases<'a>(g: &'a Value, key: &str) -> &'a Vec<Value> {
    g[key].as_array().unwrap_or_else(|| panic!("missing {key}"))
}

#[test]
fn math() {
    let g = golden("math");
    for c in cases(&g, "normalize") {
        close(
            &c["out"],
            &json!(math::normalize_angle_rad(num(&c["in"]))),
            &format!("normalize {}", c["in"]),
        );
    }
    for c in cases(&g, "degToRad") {
        close(
            &c["out"],
            &json!(math::deg_to_rad(num(&c["in"]))),
            "degToRad",
        );
    }
    for c in cases(&g, "radToDeg") {
        close(
            &c["out"],
            &json!(math::rad_to_deg(num(&c["in"]))),
            "radToDeg",
        );
    }
}

#[test]
fn crypto() {
    let g = golden("crypto");
    for c in cases(&g, "cases") {
        let seed = c["seed"].as_u64().unwrap() as u32;
        let mut rng = SeededRng::new(seed);
        let raw: Vec<Value> = (0..8).map(|_| json!(rng.next_u32())).collect();
        close(
            &c["raw"],
            &Value::Array(raw),
            &format!("raw u32 seed {seed}"),
        );
        let mut rng = SeededRng::new(seed);
        let out: Vec<Value> = c["ops"]
            .as_array()
            .unwrap()
            .iter()
            .map(|op| {
                let a = op.get(1).map_or(0.0, num);
                let b = op.get(2).map_or(0.0, num);
                json!(match op[0].as_str().unwrap() {
                    "float" => crypto::random_float(&mut rng),
                    "range" => crypto::random_float_range(&mut rng, a, b),
                    "signed" => crypto::random_signed_range(&mut rng, a),
                    _ => crypto::random_index(&mut rng, a as usize) as f64,
                })
            })
            .collect();
        close(&c["out"], &Value::Array(out), &format!("ops seed {seed}"));
    }
}

#[test]
fn weighted() {
    let g = golden("weighted");
    for c in cases(&g, "normalize") {
        close(
            &c["out"],
            &json!(weighted::normalize_weights(&nums(&c["in"]))),
            "normalize",
        );
    }
    for c in cases(&g, "pick") {
        let mut r = SequenceRng::new(&nums(&c["rands"]));
        let got =
            weighted::pick_weighted_index(&nums(&c["weights"]), &mut r).map_or(-1, |i| i as i64);
        close(
            &c["out"],
            &json!(got),
            &format!("pick {} {}", c["weights"], c["rands"]),
        );
    }
    for c in cases(&g, "angle") {
        let mut r = SequenceRng::new(&[num(&c["rand"])]);
        let got = weighted::angle_for_segment_index(num(&c["index"]), num(&c["count"]), &mut r);
        close(
            &c["out"],
            &json!(got),
            &format!("angle {} {}", c["index"], c["count"]),
        );
    }
}

#[test]
fn contrast() {
    let g = golden("contrast");
    for c in cases(&g, "luminance") {
        close(
            &c["out"],
            &json!(contrast::relative_luminance(num(&c["in"]))),
            &format!("lum {}", c["in"]),
        );
    }
    for c in cases(&g, "ratio") {
        close(
            &c["out"],
            &json!(contrast::contrast_ratio(num(&c["a"]), num(&c["b"]))),
            "ratio",
        );
    }
    for c in cases(&g, "best") {
        close(
            &c["out"],
            &json!(contrast::best_text_color(num(&c["in"]))),
            "best",
        );
    }
    for c in cases(&g, "css") {
        close(
            &c["out"],
            &json!(contrast::to_css_hex(num(&c["in"]))),
            &format!("css {}", c["in"]),
        );
    }
    for c in cases(&g, "audit") {
        let segs: Vec<(String, f64)> = c["segments"]
            .as_array()
            .unwrap()
            .iter()
            .map(|s| (s["label"].as_str().unwrap().to_string(), num(&s["color"])))
            .collect();
        let got =
            serde_json::to_value(contrast::audit_segment_contrast(&segs, num(&c["min"]))).unwrap();
        close(&c["out"], &got, &format!("audit {}", c["segments"]));
    }
}

#[test]
fn fx_settings() {
    use fx_settings::*;
    let g = golden("fx");
    for c in cases(&g, "defaults") {
        let got =
            serde_json::to_value(FxSettings::defaults(c["prefers"].as_bool().unwrap())).unwrap();
        close(&c["out"], &got, "defaults");
    }
    for c in cases(&g, "load") {
        let got = serde_json::to_value(load_fx_settings(
            c["raw"].as_str(),
            c["prefers"].as_bool().unwrap(),
        ))
        .unwrap();
        close(&c["out"], &got, &format!("load {}", c["raw"]));
    }
    for c in cases(&g, "save") {
        let s: FxSettings = serde_json::from_value(c["settings"].clone()).unwrap();
        assert_eq!(c["out"].as_str().unwrap(), s.to_json());
    }
    for c in cases(&g, "gates") {
        let p = c["prefers"].as_bool().unwrap();
        let s = PartialFx::from_json(&c["settings"].to_string());
        assert_eq!(c["motionReduced"], json!(motion_reduced(s, p)), "{c}");
        assert_eq!(c["confetti"], json!(should_spawn_confetti(s, p)), "{c}");
        assert_eq!(c["pulse"], json!(should_pulse_leds(s, p)), "{c}");
        assert_eq!(c["cue"], json!(s.audio), "{c}");
    }
}

fn seg_vec(v: &Value) -> Vec<Value> {
    v.as_array().unwrap().clone()
}

#[test]
fn segment_store() {
    use segment_store::*;
    let g = golden("segments");
    for c in cases(&g, "serialize") {
        assert_eq!(
            c["out"].as_str().unwrap(),
            serialize_segments(&seg_vec(&c["segments"]))
        );
    }
    for c in cases(&g, "deserialize") {
        let raw = c["raw"].as_str().unwrap();
        match (c["ok"].as_bool().unwrap(), deserialize_segments(raw)) {
            (true, Ok(out)) => close(&c["out"], &Value::Array(out), raw),
            (false, Err(SegmentError::Parse(_))) => assert_eq!(c["parse"], json!(true), "{raw}"),
            (false, Err(SegmentError::Invalid(m))) => {
                assert_eq!(c["parse"], json!(false), "{raw}");
                assert_eq!(c["error"].as_str().unwrap(), m, "{raw}");
            }
            (ok, r) => panic!("{raw}: golden ok={ok}, rust={r:?}"),
        }
    }
    for c in cases(&g, "load") {
        let got = load_segments(&seg_vec(&c["fallback"]), c["raw"].as_str());
        close(&c["out"], &Value::Array(got), &format!("load {}", c["raw"]));
    }
    for c in cases(&g, "save") {
        match save_segments_payload(&seg_vec(&c["segments"])) {
            Ok(p) => assert_eq!(
                (true, c["out"].as_str().unwrap()),
                (c["ok"].as_bool().unwrap(), p.as_str())
            ),
            Err(e) => assert_eq!(
                (false, c["error"].as_str().unwrap()),
                (c["ok"].as_bool().unwrap(), e.to_string().as_str())
            ),
        }
    }
}

#[test]
fn spin_history() {
    use segment_store::*;
    let g = golden("history");
    for c in cases(&g, "cases") {
        let raw = c["raw"].as_str();
        close(
            &c["loaded"],
            &Value::Array(load_spin_history(raw)),
            "loaded",
        );
        let out = push_spin_history(raw, c["label"].as_str().unwrap(), c["at"].as_str().unwrap());
        close(&c["out"], &Value::Array(out.clone()), "pushed");
        assert_eq!(c["stored"].as_str().unwrap(), Value::Array(out).to_string());
    }
}

#[test]
fn share() {
    let g = golden("share");
    for c in cases(&g, "encode") {
        let segs: Vec<String> = c["segments"]
            .as_array()
            .unwrap()
            .iter()
            .map(|s| s.as_str().unwrap().into())
            .collect();
        assert_eq!(
            c["out"].as_str().unwrap(),
            share::encode_spin_share(c["winner"].as_str().unwrap(), &segs)
        );
    }
    for c in cases(&g, "decode") {
        let got = share::decode_spin_share(c["hash"].as_str().unwrap()).unwrap_or(Value::Null);
        close(&c["out"], &got, &format!("decode {}", c["hash"]));
    }
}

#[test]
fn current_segment() {
    let g = golden("wheel");
    for c in cases(&g, "cases") {
        let (i, s, e) =
            wheel::current_segment(c["count"].as_u64().unwrap() as usize, num(&c["angle"]));
        close(
            &json!([c["index"], c["start"], c["end"]]),
            &json!([i, s, e]),
            &format!("segment {} {}", c["count"], c["angle"]),
        );
    }
}

#[test]
fn spin_simulations() {
    let g = golden("spin");
    for c in cases(&g, "cases") {
        let spec = &c["spec"];
        let seed = spec["seed"].as_u64().unwrap() as u32;
        let tag = format!("spin seed {seed}");
        let mut ctl = spin::SpinController::new(
            spec.get("initialAngle").map_or(0.0, num),
            spec.get("friction").map_or(spin::PHYSICS.friction, num),
        );
        close(
            &c["init"],
            &json!({"friction": ctl.friction, "angle": ctl.current_angle}),
            &tag,
        );
        if let Some(w) = spec["weights"].as_array() {
            ctl.set_segment_weights(&w.iter().map(num).collect::<Vec<_>>());
        }
        let mut rng = SeededRng::new(seed);
        assert_eq!(c["started"], json!(ctl.start_spin(&mut rng)), "{tag}");
        assert_eq!(c["startedAgain"], json!(ctl.start_spin(&mut rng)), "{tag}");
        let target = ctl.last_target_index.map_or(Value::Null, |i| json!(i));
        close(
            &c["afterStart"],
            &json!({"velocity": ctl.angular_velocity, "targetIndex": target}),
            &tag,
        );

        let trace = cases(c, "trace");
        let mut ti = 0;
        let mut steps = 0usize;
        while ctl.is_spinning && steps < 100_000 {
            ctl.update();
            steps += 1;
            if ti < trace.len() && trace[ti][0].as_u64().unwrap() as usize == steps {
                let got = json!([
                    steps,
                    ctl.current_angle,
                    ctl.angular_velocity,
                    u8::from(ctl.is_spinning)
                ]);
                close(&trace[ti], &got, &format!("{tag} step {steps}"));
                ti += 1;
            }
        }
        assert_eq!(ti, trace.len(), "{tag}: all sampled frames visited");
        assert_eq!(
            c["steps"].as_u64().unwrap() as usize,
            steps,
            "{tag}: step count"
        );
        close(
            &c["finalDeg"],
            &ctl.take_completed().map_or(Value::Null, |d| json!(d)),
            &tag,
        );
        close(&c["idleAngle"], &json!(ctl.update()), &tag);
    }
}

#[test]
fn app_config() {
    let g = golden("config");
    for c in cases(&g, "cases") {
        close(
            &c["out"],
            &config::app_config(c["raw"].as_str()),
            &format!("config {}", c["raw"]),
        );
    }
}

#[test]
fn pi_constant_sanity() {
    assert_eq!(math::TWO_PI, 2.0 * PI);
}
