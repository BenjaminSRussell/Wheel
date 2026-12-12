//! Angle helpers (port of `src/utils/math.js`).

use std::f64::consts::PI;

pub const TWO_PI: f64 = 2.0 * PI;

/// Normalise to `[0, 2π)`. Like the JS original this loops, so non-finite
/// positive infinity never returns; NaN is passed through.
pub fn normalize_angle_rad(mut angle: f64) -> f64 {
    while angle < 0.0 {
        angle += TWO_PI;
    }
    while angle >= TWO_PI {
        angle -= TWO_PI;
    }
    angle
}

pub fn deg_to_rad(degrees: f64) -> f64 {
    degrees * (PI / 180.0)
}

pub fn rad_to_deg(radians: f64) -> f64 {
    radians * (180.0 / PI)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn normalises_into_range() {
        for a in [-1000.0, -TWO_PI, -0.1, 0.0, 1.0, TWO_PI, 50.0, 1e5] {
            let n = normalize_angle_rad(a);
            assert!((0.0..TWO_PI).contains(&n), "{a} -> {n}");
        }
    }

    #[test]
    fn normalise_keeps_in_range_values_and_nan() {
        assert_eq!(normalize_angle_rad(1.5), 1.5);
        assert!(normalize_angle_rad(f64::NAN).is_nan());
    }

    #[test]
    fn deg_rad_roundtrip() {
        assert!((deg_to_rad(180.0) - PI).abs() < 1e-12);
        assert!((rad_to_deg(PI) - 180.0).abs() < 1e-12);
        assert!((rad_to_deg(deg_to_rad(37.5)) - 37.5).abs() < 1e-12);
    }
}
