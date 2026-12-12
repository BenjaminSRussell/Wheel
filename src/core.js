// Loads the Rust/WASM core (crates/wheel-core, built by `npm run build:wasm`).
// All game logic lives there; this shell only wires it to the browser.
import init from '../pkg/wheel_core.js';

export * as core from '../pkg/wheel_core.js';

await init();
