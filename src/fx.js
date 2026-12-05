import { core } from './core.js';
import { getStored, setStored } from './storage.js';

export function systemPrefersReducedMotion() {
  try {
    return globalThis.matchMedia?.('(prefers-reduced-motion: reduce)').matches ?? false;
  } catch {
    return false;
  }
}

export const loadFxSettings = () =>
  JSON.parse(
    core.load_fx_settings(getStored(core.fx_settings_key()), systemPrefersReducedMotion()),
  );

export const saveFxSettings = (settings) =>
  setStored(core.fx_settings_key(), JSON.stringify(settings));

export const shouldSpawnConfetti = (settings) =>
  core.should_spawn_confetti(JSON.stringify(settings ?? null), systemPrefersReducedMotion());

export const shouldPulseLeds = (settings) =>
  core.should_pulse_leds(JSON.stringify(settings ?? null), systemPrefersReducedMotion());

/** Short result chime via Web Audio (browser-only); Rust decides whether it is enabled. */
export function playResultCue(settings, AudioCtx = globalThis.AudioContext) {
  if (
    !core.should_play_result_cue(JSON.stringify(settings ?? null)) ||
    typeof AudioCtx !== 'function'
  ) {
    return false;
  }
  try {
    const ctx = new AudioCtx();
    const osc = ctx.createOscillator();
    const gain = ctx.createGain();
    osc.type = 'sine';
    osc.frequency.value = 880;
    gain.gain.value = 0.08;
    osc.connect(gain);
    gain.connect(ctx.destination);
    osc.start();
    osc.stop(ctx.currentTime + 0.18);
    osc.addEventListener('ended', () => ctx.close?.());
    return true;
  } catch {
    return false;
  }
}
