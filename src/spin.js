import { PHYSICS_CONFIG } from './config.js';
import { core } from './core.js';

/**
 * Browser wrapper for the Rust spin state machine: owns the requestAnimationFrame
 * loop and the completion callback. All physics and randomness run in WASM.
 */
export class SpinController {
  constructor({ initialAngle = 0, friction = PHYSICS_CONFIG.friction } = {}) {
    this.inner = new core.SpinController(initialAngle, friction);
    this._onComplete = null;
    this._rafId = null;
    this._boundTick = this._tick.bind(this);
  }

  get isSpinning() {
    return this.inner.is_spinning;
  }

  setSegmentWeights(weights) {
    this.inner.set_segment_weights(
      Array.isArray(weights) ? Float64Array.from(weights) : new Float64Array(),
    );
  }

  /** @param {(finalAngleDeg: number) => void} [onComplete] @returns {boolean} */
  startSpin(onComplete) {
    if (!this.inner.start_spin()) return false;
    this._onComplete = typeof onComplete === 'function' ? onComplete : null;
    if (this._rafId !== null) cancelAnimationFrame(this._rafId);
    this._rafId = requestAnimationFrame(this._boundTick);
    return true;
  }

  update() {
    const angle = this.inner.update();
    const finalDeg = this.inner.take_completed();
    if (finalDeg !== undefined) {
      const callback = this._onComplete;
      this._onComplete = null;
      if (callback) callback(finalDeg);
    }
    return angle;
  }

  _tick() {
    this.update();
    this._rafId = this.isSpinning ? requestAnimationFrame(this._boundTick) : null;
  }
}
