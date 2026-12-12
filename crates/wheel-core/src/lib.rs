//! Decision Wheel core logic. Pure Rust, usable natively (tests) and as WASM
//! (see the `wasm` module). Randomness is always injected via [`crypto::Rng`]
//! so parity tests can be deterministic.

pub mod config;
pub mod contrast;
pub mod crypto;
pub mod fx_settings;
pub mod math;
pub mod segment_store;
pub mod share;
pub mod spin;
pub mod weighted;
pub mod wheel;

#[cfg(target_arch = "wasm32")]
mod wasm;
