//! Random helpers (port of `src/utils/crypto.js`) with injectable sources.

/// Source of uniform u32 values. `next_f64` is `u32 / 2^32`, exactly like the
/// original `crypto.getRandomValues` based helper.
pub trait Rng {
    fn next_u32(&mut self) -> u32;
    fn next_f64(&mut self) -> f64 {
        f64::from(self.next_u32()) / 4_294_967_296.0
    }
}

/// OS / browser CSPRNG (getrandom; `crypto.getRandomValues` in WASM).
#[derive(Debug, Default, Clone, Copy)]
pub struct CryptoRng;

impl Rng for CryptoRng {
    fn next_u32(&mut self) -> u32 {
        getrandom::u32().expect("system random source unavailable")
    }
}

/// mulberry32: tiny deterministic PRNG, identical to the one in `parity/gen_golden.mjs`.
#[derive(Debug, Clone)]
pub struct SeededRng(u32);

impl SeededRng {
    pub fn new(seed: u32) -> Self {
        Self(seed)
    }
}

impl Rng for SeededRng {
    fn next_u32(&mut self) -> u32 {
        self.0 = self.0.wrapping_add(0x6D2B_79F5);
        let a = self.0;
        let mut t = (a ^ (a >> 15)).wrapping_mul(a | 1);
        t = t.wrapping_add((t ^ (t >> 7)).wrapping_mul(t | 61)) ^ t;
        t ^ (t >> 14)
    }
}

/// Replays a fixed list of floats (for tests); panics when exhausted.
#[derive(Debug, Clone)]
pub struct SequenceRng {
    values: Vec<f64>,
    pos: usize,
}

impl SequenceRng {
    pub fn new(values: &[f64]) -> Self {
        Self {
            values: values.to_vec(),
            pos: 0,
        }
    }
}

impl Rng for SequenceRng {
    fn next_u32(&mut self) -> u32 {
        unreachable!("SequenceRng only provides next_f64")
    }
    fn next_f64(&mut self) -> f64 {
        let v = *self.values.get(self.pos).expect("SequenceRng exhausted");
        self.pos += 1;
        v
    }
}

/// Uniform in `[0, 1)`.
pub fn random_float(rng: &mut impl Rng) -> f64 {
    rng.next_f64()
}

pub fn random_float_range(rng: &mut impl Rng, min: f64, max: f64) -> f64 {
    min + rng.next_f64() * (max - min)
}

pub fn random_signed_range(rng: &mut impl Rng, range: f64) -> f64 {
    rng.next_f64() * range * 2.0 - range
}

/// Index of a random element of a collection of `len` items.
pub fn random_index(rng: &mut impl Rng, len: usize) -> usize {
    (rng.next_f64() * len as f64).floor() as usize
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn floats_are_in_unit_interval() {
        let mut r = CryptoRng;
        for _ in 0..1000 {
            let f = random_float(&mut r);
            assert!((0.0..1.0).contains(&f));
        }
    }

    #[test]
    fn range_stays_within_bounds() {
        let mut r = SeededRng::new(7);
        for _ in 0..1000 {
            let v = random_float_range(&mut r, 5.0, 10.0);
            assert!((5.0..10.0).contains(&v));
        }
    }

    #[test]
    fn signed_range_is_symmetric() {
        let mut r = SeededRng::new(9);
        let (mut neg, mut pos) = (false, false);
        for _ in 0..1000 {
            let v = random_signed_range(&mut r, 3.0);
            assert!((-3.0..3.0).contains(&v));
            neg |= v < 0.0;
            pos |= v > 0.0;
        }
        assert!(neg && pos);
    }

    #[test]
    fn index_is_in_bounds_and_covers_all() {
        let mut r = SeededRng::new(3);
        let mut seen = [false; 5];
        for _ in 0..500 {
            seen[random_index(&mut r, 5)] = true;
        }
        assert!(seen.iter().all(|s| *s));
    }

    #[test]
    fn seeded_is_deterministic() {
        let a: Vec<u32> = (0..5)
            .map(|_| 0)
            .scan(SeededRng::new(1), |r, _| Some(r.next_u32()))
            .collect();
        let b: Vec<u32> = (0..5)
            .map(|_| 0)
            .scan(SeededRng::new(1), |r, _| Some(r.next_u32()))
            .collect();
        assert_eq!(a, b);
    }
}
