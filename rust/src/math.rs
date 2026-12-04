//! Angle helpers (port of `src/utils/math.js`).

use std::f64::consts::{PI, TAU};

/// Wrap an angle in radians into `[0, 2π)`.
///
/// Uses `rem_euclid` instead of the JS while-loops. A tiny negative input can
/// round up to exactly `2π`, so that case is folded back to `0`.
pub fn normalize_angle_rad(angle: f64) -> f64 {
    let wrapped = angle.rem_euclid(TAU);
    if wrapped >= TAU {
        0.0
    } else {
        wrapped
    }
}

/// Degrees to radians.
pub fn deg_to_rad(degrees: f64) -> f64 {
    degrees * (PI / 180.0)
}

/// Radians to degrees.
pub fn rad_to_deg(radians: f64) -> f64 {
    radians * (180.0 / PI)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn approx(a: f64, b: f64) -> bool {
        (a - b).abs() < 1e-9
    }

    #[test]
    fn normalizes_positive_angles_into_range() {
        assert!(approx(normalize_angle_rad(0.0), 0.0));
        assert!(approx(normalize_angle_rad(TAU + 1.0), 1.0));
        assert!(approx(normalize_angle_rad(3.0 * TAU + 0.5), 0.5));
    }

    #[test]
    fn normalizes_negative_angles_into_range() {
        assert!(approx(normalize_angle_rad(-1.0), TAU - 1.0));
        assert!(approx(normalize_angle_rad(-TAU), 0.0));
    }

    #[test]
    fn never_returns_two_pi() {
        // -1e-17 is representable as a tiny negative; rem_euclid rounds it to 2π.
        let v = normalize_angle_rad(-1e-17);
        assert!((0.0..TAU).contains(&v));
    }

    #[test]
    fn converts_degrees_and_radians() {
        assert!(approx(deg_to_rad(180.0), PI));
        assert!(approx(rad_to_deg(PI / 2.0), 90.0));
        assert!(approx(rad_to_deg(deg_to_rad(37.5)), 37.5));
    }
}
