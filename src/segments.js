import { core } from './core.js';
import { getStored, setStored } from './storage.js';

export const MIN_SEGMENTS = core.min_segments();

/** Validate in Rust, then persist. Throws with the Rust error message. */
export function saveSegments(segments) {
  setStored(core.segments_key(), core.save_segments_payload(JSON.stringify(segments)));
}

export const exportPreset = (segments) => core.export_preset(JSON.stringify(segments));

export const importPreset = (raw) => JSON.parse(core.import_preset(raw));

export function pushSpinHistory(label) {
  const next = core.push_spin_history(
    getStored(core.history_key()),
    label,
    new Date().toISOString(),
  );
  setStored(core.history_key(), next);
  return JSON.parse(next);
}
