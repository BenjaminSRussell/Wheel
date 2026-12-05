import { core } from './core.js';
import { getStored } from './storage.js';

/** Application configuration, defined in Rust (crates/wheel-core/src/config.rs). */
export const APP_CONFIG = JSON.parse(core.app_config_json(getStored(core.segments_key())));

export const {
  wheel: WHEEL_CONFIG,
  physics: PHYSICS_CONFIG,
  confetti: CONFETTI_CONFIG,
} = APP_CONFIG;
