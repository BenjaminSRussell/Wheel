//! Which segment sits under the pointer (port of `Wheel.getCurrentSegment`).

use crate::math::TWO_PI;
use std::f64::consts::PI;

/// Pointer angle in wheel space (top of the wheel).
pub const POINTER_ANGLE: f64 = -PI / 2.0;

/// Returns `(index, segment_start, segment_end)` for a wheel of `count` equal
/// segments rotated by `wheel_angle`. Falls back to `(0, 0, π/4)` like the original.
pub fn current_segment(count: usize, wheel_angle: f64) -> (usize, f64, f64) {
    let seg_angle = TWO_PI / count as f64;
    for index in 0..count {
        let start_rad = index as f64 * seg_angle;
        let end_rad = (index + 1) as f64 * seg_angle;
        let start = (((start_rad + wheel_angle) % TWO_PI) + TWO_PI) % TWO_PI;
        let end = (((end_rad + wheel_angle) % TWO_PI) + TWO_PI) % TWO_PI;
        let inside = if start <= end {
            POINTER_ANGLE >= start && POINTER_ANGLE < end
        } else {
            POINTER_ANGLE >= start || POINTER_ANGLE < end
        };
        if inside {
            return (index, start, end);
        }
    }
    (0, 0.0, PI / 4.0)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn zero_segments_uses_fallback() {
        assert_eq!(current_segment(0, 1.0), (0, 0.0, PI / 4.0));
    }

    #[test]
    fn always_resolves_in_range() {
        for count in [2usize, 3, 8] {
            for k in 0..200 {
                let (i, _, _) = current_segment(count, f64::from(k) * 0.37 - 20.0);
                assert!(i < count);
            }
        }
    }
}
