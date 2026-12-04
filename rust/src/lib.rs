//! Rust port of the pure logic behind the 2D Tech Wheel app.
//!
//! Ported from the JavaScript modules:
//! - `src/utils/weighted.js`  -> [`weighted`]
//! - `src/utils/math.js`      -> [`math`]
//! - `src/utils/contrast.js`  -> [`contrast`]
//!
//! Randomness is injected as a closure returning uniform values in `[0, 1)`,
//! mirroring the JS `rand` parameters. [`random_unit`] is the default source.

pub mod contrast;
pub mod math;
pub mod weighted;

/// Default uniform source in `[0, 1)`, backed by `rand`'s thread-local CSPRNG
/// (the equivalent of `crypto.getRandomValues` in the JS version).
pub fn random_unit() -> f64 {
    rand::random::<f64>()
}
