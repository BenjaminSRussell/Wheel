# Rust Migration Plan

## Current stack

The app is a browser-only 2D spinning wheel:

- **Rendering:** Three.js (WebGL) in `src/components/Wheel.js`, `src/effects/ConfettiSystem.js`, `index.html`.
- **Logic:** plain ES modules in `src/controllers/`, `src/utils/`, `src/config/`. About 1,700 lines of JavaScript across `src/` and `tests/`.
- **Tooling:** npm, Jest tests, ESLint, Prettier, Husky, a Node dev server (`start-server.js`, `run.sh`), GitHub Actions for quality checks on Node 18 and 20.

## What converts to Rust, and why

The pure, numeric, and side-effect-free modules are the candidates. They have no DOM or WebGL dependency, so they compile to a native library, a WASM module, or both.

| JS module | Role | Rust port |
| --- | --- | --- |
| `src/utils/weighted.js` | Weighted segment pick, landing angle for a chosen segment | `rust/src/weighted.rs` (done) |
| `src/utils/math.js` | Angle wrap, degree/radian conversion | `rust/src/math.rs` (done) |
| `src/utils/contrast.js` | WCAG luminance, contrast ratio, segment audit | `rust/src/contrast.rs` (done) |
| `src/controllers/SpinController.js` | Spin physics (acceleration, friction, stop condition) | Phase 2 |
| `src/utils/segmentStore.js`, `src/utils/fxSettings.js` | Config loading and validation | Phase 2 |
| `src/utils/crypto.js` | CSPRNG floats | Replaced by `rand` in `random_unit()` |

Why these: they are deterministic math and branching logic, which is where Rust gives memory safety, exhaustive checking through `Option` and `Result`, and fast tests with no browser. The `rand` closure parameter keeps randomness injectable, so tests are reproducible.

## What stays in JavaScript, and why

- **Three.js rendering** (`Wheel.js`, `ConfettiSystem.js`, `index.html`). The rendering stack is WebGL through a JS library. Rewriting it in Rust would mean a Rust WebGL or wgpu renderer with no benefit to the user. A Rust-to-WASM build can still feed it data through `wasm-bindgen`.
- **DOM and event wiring** (`src/main.js`).
- **The `requestAnimationFrame` loop.** It is browser-owned. Phase 2 moves only the physics step into Rust, and the loop stays in JS.
- **The JS test suite and lint tooling.** It stays until the ported logic has parity coverage, then can be trimmed.

## Phase 1 (this branch)

Delivered in `rust/`, a standalone crate named `wheel-core`:

- `weighted`: `normalize_weights`, `pick_weighted_index`, `angle_for_segment_index`.
- `math`: `normalize_angle_rad`, `deg_to_rad`, `rad_to_deg`.
- `contrast`: `relative_luminance`, `contrast_ratio`, `best_text_color`, `to_css_hex`, `audit_segment_contrast`.
- 20 unit tests that mirror the Jest tests in `tests/weighted.test.js`, `src/utils/__tests__/contrast.test.js`, and `src/utils/__tests__/math.test.js`.
- Additive only. No existing JS, config, or workflow file is changed. `.gitignore` gains a `target/` entry.

Intentional differences from the JS:

- `pick_weighted_index` returns `Option<usize>` where JS returns `-1` for an empty list.
- The floating-point fallback in `pick_weighted_index` returns the last positive-weight index, not the last index. This keeps a zero-weight segment from being picked.
- `normalize_angle_rad` uses `rem_euclid` rather than a loop, and never returns exactly `2π`.

## Phase 2

1. Port `SpinController` physics into a pure `Spinner` struct with a `step(dt)` method, keeping `startSpin`/`update` semantics. Test it against the JS constants in `src/config/appConfig.js`.
2. Port `segmentStore` and `fxSettings` validation, using `serde` for parsing and `thiserror` for errors.
3. Build `wheel-core` to WASM with `wasm-bindgen` and `wasm-pack`, and wire the JS controller to it behind a feature flag. Compare outputs against the JS implementation on the same seeded sequence.

## Phase 3 (optional)

- Evaluate a Rust renderer (wgpu or bevy) only if the project needs native builds. The current browser target does not require it.

## How to build and test

```sh
cd rust
cargo test          # unit tests
cargo clippy --all-targets
cargo fmt --check
```

The JS quality checks are unchanged:

```sh
npm run check:quality
```

## Crate choices

- `rand` 0.9: uniform randomness through `rand::random::<f64>()`, backed by a CSPRNG. Pure logic takes an injected `FnMut() -> f64` so tests do not depend on it.
- Standard library only otherwise (`f64::rem_euclid`, `powf`, `std::f64::consts::TAU`).
- Planned for Phase 2: `serde` and `serde_json` (config parsing), `thiserror` (error types), `wasm-bindgen` (WASM bridge).

## Risks

- **Floating-point parity.** Rust and V8 both use IEEE 754 doubles, but `powf` and `sin`/`cos` can differ in the last bit across platforms. Contrast ratios are rounded to two decimals in the audit output, so this is not expected to matter. The angle tests use tolerances.
- **Randomness semantics.** JS uses `crypto.getRandomValues` with 32-bit resolution. `rand::random::<f64>()` yields 53-bit resolution. The distribution is still uniform on `[0, 1)`. The change is not visible to users.
- **Two implementations to keep in sync** until Phase 2 is complete. Changes to `src/config/appConfig.js` (segments, physics) must be mirrored in the Rust tests. The default palette test in `rust/src/contrast.rs` hardcodes the current values and will need updating if the palette changes.
- **WASM bundle size and loading** in Phase 2. Measure before shipping.
