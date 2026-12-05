//! Weighted segment selection (port of `src/utils/weighted.js`).

use crate::crypto::Rng;
use std::f64::consts::PI;

pub fn normalize_weights(weights: &[f64]) -> Vec<f64> {
    weights
        .iter()
        .map(|&w| if w.is_finite() && w > 0.0 { w } else { 0.0 })
        .collect()
}

/// Pick an index with probability proportional to weight; uniform when every
/// weight is zero/invalid; `None` for an empty list (no random draw consumed).
pub fn pick_weighted_index(weights: &[f64], rng: &mut impl Rng) -> Option<usize> {
    let clean = normalize_weights(weights);
    let total: f64 = clean.iter().sum();
    if clean.is_empty() {
        return None;
    }
    let len = clean.len();
    if total <= 0.0 {
        return Some((len - 1).min((rng.next_f64() * len as f64).floor() as usize));
    }
    let mut r = rng.next_f64() * total;
    for (i, w) in clean.iter().enumerate() {
        if r < *w {
            return Some(i);
        }
        r -= w;
    }
    Some(len - 1)
}

/// Wheel rotation (radians in `[0, 2π)`) that leaves segment `index` under the
/// pointer, staying away from segment edges.
pub fn angle_for_segment_index(index: f64, count: f64, rng: &mut impl Rng) -> f64 {
    let arc = (2.0 * PI) / count;
    let f = 0.15 + rng.next_f64() * 0.7;
    let raw = -(index * arc + f * arc);
    let two_pi = 2.0 * PI;
    ((raw % two_pi) + two_pi) % two_pi
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::crypto::{CryptoRng, SeededRng};
    use crate::wheel::current_segment;

    #[test]
    fn weight_three_is_about_three_times_as_likely() {
        let mut rng = CryptoRng;
        let mut counts = [0u32; 2];
        for _ in 0..1000 {
            counts[pick_weighted_index(&[3.0, 1.0], &mut rng).unwrap()] += 1;
        }
        let ratio = f64::from(counts[0]) / f64::from(counts[1]);
        assert!(ratio > 2.2 && ratio < 4.2, "ratio {ratio}");
    }

    #[test]
    fn zero_weights_fall_back_to_uniform_in_range() {
        let mut rng = CryptoRng;
        for _ in 0..50 {
            assert!(pick_weighted_index(&[0.0, 0.0, 0.0], &mut rng).unwrap() < 3);
        }
    }

    #[test]
    fn zero_weight_segment_is_never_picked() {
        let mut rng = CryptoRng;
        for _ in 0..200 {
            assert_ne!(pick_weighted_index(&[1.0, 0.0, 1.0], &mut rng), Some(1));
        }
    }

    #[test]
    fn empty_weights_give_none() {
        assert_eq!(pick_weighted_index(&[], &mut SeededRng::new(1)), None);
    }

    #[test]
    fn invalid_weights_are_zeroed() {
        assert_eq!(
            normalize_weights(&[f64::NAN, -1.0, f64::INFINITY, 2.0]),
            vec![0.0, 0.0, 0.0, 2.0]
        );
    }

    #[test]
    fn angle_lands_chosen_segment_under_pointer() {
        let mut rng = CryptoRng;
        for count in [2usize, 5, 8, 12] {
            for idx in 0..count {
                for _ in 0..10 {
                    let a = angle_for_segment_index(idx as f64, count as f64, &mut rng);
                    assert_eq!(current_segment(count, a).0, idx);
                }
            }
        }
    }
}
