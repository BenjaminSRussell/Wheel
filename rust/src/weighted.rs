//! Weighted segment selection (port of `src/utils/weighted.js`, issue #24).

use std::f64::consts::TAU;

/// Replace non-finite and non-positive weights with `0.0`.
pub fn normalize_weights(weights: &[f64]) -> Vec<f64> {
    weights
        .iter()
        .map(|&w| if w.is_finite() && w > 0.0 { w } else { 0.0 })
        .collect()
}

/// Pick an index with probability proportional to its weight.
///
/// Returns `None` for an empty slice (the JS version returns `-1`). When every
/// weight is zero or invalid, falls back to a uniform pick.
///
/// `rand` must return values in `[0, 1)`.
pub fn pick_weighted_index<R: FnMut() -> f64>(weights: &[f64], mut rand: R) -> Option<usize> {
    if weights.is_empty() {
        return None;
    }
    let clean = normalize_weights(weights);
    let total: f64 = clean.iter().sum();
    let len = clean.len();

    if total <= 0.0 {
        let idx = (rand() * len as f64).floor() as usize;
        return Some(idx.min(len - 1));
    }

    let mut r = rand() * total;
    for (i, &w) in clean.iter().enumerate() {
        if r < w {
            return Some(i);
        }
        r -= w;
    }

    // Floating-point drift can leave `r` just past the last bucket. Fall back to
    // the last segment that has a positive weight so a zero-weight segment is
    // never returned.
    clean.iter().rposition(|&w| w > 0.0)
}

/// Wheel rotation (radians, in `[0, 2π)`) that leaves segment `index` under the
/// pointer.
///
/// The landing point is `f` of the way through the arc, with `f` drawn from
/// `[0.15, 0.85)` so the pointer never sits on a segment boundary.
///
/// # Panics
/// Panics if `count` is zero.
pub fn angle_for_segment_index<R: FnMut() -> f64>(index: usize, count: usize, mut rand: R) -> f64 {
    assert!(count > 0, "count must be positive");
    let arc = TAU / count as f64;
    let f = 0.15 + rand() * 0.7;
    let raw = -(index as f64 * arc + f * arc);
    let wrapped = raw.rem_euclid(TAU);
    if wrapped >= TAU {
        0.0
    } else {
        wrapped
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::random_unit;

    /// Mirrors `Wheel.getCurrentSegment()`: the segment whose arc straddles 0.
    fn segment_under_pointer(angle: f64, count: usize) -> usize {
        let arc = TAU / count as f64;
        for i in 0..count {
            let s = (i as f64 * arc + angle).rem_euclid(TAU);
            let e = ((i + 1) as f64 * arc + angle).rem_euclid(TAU);
            if s > e {
                return i;
            }
        }
        panic!("no segment under pointer for angle {angle}");
    }

    /// Deterministic sequence source for reproducible tests.
    fn sequence(values: &[f64]) -> impl FnMut() -> f64 + '_ {
        let mut i = 0;
        move || {
            let v = values[i % values.len()];
            i += 1;
            v
        }
    }

    #[test]
    fn normalize_weights_clamps_invalid_values() {
        assert_eq!(
            normalize_weights(&[3.0, -1.0, f64::NAN, f64::INFINITY, 0.0]),
            vec![3.0, 0.0, 0.0, 0.0, 0.0]
        );
    }

    #[test]
    fn empty_weights_return_none() {
        assert_eq!(pick_weighted_index(&[], random_unit), None);
    }

    #[test]
    fn weight_three_is_about_three_times_as_likely() {
        let mut counts = [0usize; 2];
        for _ in 0..20_000 {
            counts[pick_weighted_index(&[3.0, 1.0], random_unit).unwrap()] += 1;
        }
        let ratio = counts[0] as f64 / counts[1] as f64;
        assert!(ratio > 2.2 && ratio < 4.2, "ratio was {ratio}");
    }

    #[test]
    fn zero_weights_fall_back_to_uniform_in_range() {
        for _ in 0..200 {
            let idx = pick_weighted_index(&[0.0, 0.0, 0.0], random_unit).unwrap();
            assert!(idx < 3);
        }
    }

    #[test]
    fn zero_weight_segment_is_never_picked() {
        for _ in 0..2_000 {
            assert_ne!(pick_weighted_index(&[1.0, 0.0, 1.0], random_unit), Some(1));
        }
    }

    #[test]
    fn pick_is_deterministic_for_fixed_sequence() {
        // r = 0.0 * 4 = 0 -> index 0; r = 0.99 * 4 = 3.96 -> index 1 (3 < 3.96 < 4).
        let seq = [0.0, 0.99];
        let mut rng = sequence(&seq);
        assert_eq!(pick_weighted_index(&[3.0, 1.0], &mut rng), Some(0));
        assert_eq!(pick_weighted_index(&[3.0, 1.0], &mut rng), Some(1));
    }

    #[test]
    fn angle_lands_chosen_segment_under_pointer() {
        for &count in &[2usize, 5, 8, 12] {
            for idx in 0..count {
                for _ in 0..10 {
                    let angle = angle_for_segment_index(idx, count, random_unit);
                    assert!((0.0..TAU).contains(&angle));
                    assert_eq!(segment_under_pointer(angle, count), idx);
                }
            }
        }
    }

    #[test]
    fn angle_uses_fraction_range_bounds() {
        // rand = 0 -> f = 0.15; rand -> 1 approaches f = 0.85 (never reaches it).
        let lo = angle_for_segment_index(0, 4, || 0.0);
        let hi = angle_for_segment_index(0, 4, || 0.999_999_9);
        let arc = TAU / 4.0;
        assert!((lo - (TAU - 0.15 * arc)).abs() < 1e-9);
        assert!((hi - (TAU - 0.85 * arc)).abs() < 1e-6);
    }

    #[test]
    #[should_panic(expected = "count must be positive")]
    fn zero_count_panics() {
        angle_for_segment_index(0, 0, random_unit);
    }
}
