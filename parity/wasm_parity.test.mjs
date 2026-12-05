// Parity of the COMPILED WASM (wasm-pack --target nodejs, ./pkg-node) against the goldens
// generated from the original JS. Same tolerance as the native Rust tests: 1e-9 relative
// (absolute below magnitude 1). Run: node --test parity/wasm_parity.test.mjs
import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import { createRequire } from 'node:module';
import { dirname, join } from 'node:path';
import test from 'node:test';
import { fileURLToPath } from 'node:url';

const root = join(dirname(fileURLToPath(import.meta.url)), '..');
const w = createRequire(import.meta.url)(join(root, 'pkg-node', 'wheel_core.js'));
const golden = (n) => JSON.parse(readFileSync(join(root, 'parity', 'golden', `${n}.json`), 'utf8'));
const TOL = 1e-9;

const asF = (v) =>
  typeof v === 'number'
    ? v
    : v && typeof v === 'object' && '$num' in v
      ? { NaN, Infinity, '-Infinity': -Infinity }[v.$num]
      : undefined;
const num = (v) => asF(v);
const nums = (a) => a.map(num);

function close(want, got, path = '') {
  const a = asF(want);
  const b = typeof got === 'number' ? got : got === null ? NaN : undefined;
  if (a !== undefined && b !== undefined) {
    const ok =
      (Number.isNaN(a) && Number.isNaN(b)) ||
      a === b ||
      Math.abs(a - b) <= TOL * Math.max(Math.abs(a), Math.abs(b), 1);
    assert.ok(ok, `${path}: want ${a}, got ${b}`);
  } else if (Array.isArray(want)) {
    assert.ok(Array.isArray(got), `${path}: array`);
    assert.equal(got.length, want.length, `${path}: length`);
    want.forEach((x, i) => close(x, got[i], `${path}[${i}]`));
  } else if (want && typeof want === 'object') {
    assert.deepEqual(Object.keys(got), Object.keys(want), `${path}: keys/order`);
    for (const k of Object.keys(want)) close(want[k], got[k], `${path}.${k}`);
  } else {
    assert.deepEqual(got, want, path);
  }
}

test('math', () => {
  const g = golden('math');
  g.normalize.forEach((c) =>
    close(c.out, w.normalize_angle_rad(num(c.in)), `normalize ${JSON.stringify(c.in)}`),
  );
  g.degToRad.forEach((c) => close(c.out, w.deg_to_rad(c.in)));
  g.radToDeg.forEach((c) => close(c.out, w.rad_to_deg(c.in)));
});

test('crypto (seeded streams)', () => {
  for (const c of golden('crypto').cases) {
    close(c.out, Array.from(w.seeded_ops(c.seed, JSON.stringify(c.ops))), `seed ${c.seed}`);
  }
});

test('weighted', () => {
  const g = golden('weighted');
  g.normalize.forEach((c) => close(c.out, Array.from(w.normalize_weights(nums(c.in)))));
  g.pick.forEach((c) =>
    assert.equal(
      w.pick_weighted_index_with(nums(c.weights), nums(c.rands)),
      c.out,
      JSON.stringify(c),
    ),
  );
  g.angle.forEach((c) =>
    close(c.out, w.angle_for_segment_index_with(c.index, c.count, c.rand), JSON.stringify(c)),
  );
});

test('contrast', () => {
  const g = golden('contrast');
  g.luminance.forEach((c) => close(c.out, w.relative_luminance(num(c.in))));
  g.ratio.forEach((c) => close(c.out, w.contrast_ratio(num(c.a), num(c.b))));
  g.best.forEach((c) => close(c.out, w.best_text_color(num(c.in))));
  g.css.forEach((c) => assert.equal(w.to_css_hex(num(c.in)), c.out));
  g.audit.forEach((c) =>
    close(c.out, JSON.parse(w.audit_segment_contrast(JSON.stringify(c.segments), c.min))),
  );
});

test('fx settings', () => {
  const g = golden('fx');
  g.defaults.forEach((c) => close(c.out, JSON.parse(w.default_fx_settings(c.prefers))));
  g.load.forEach((c) =>
    close(c.out, JSON.parse(w.load_fx_settings(c.raw, c.prefers)), JSON.stringify(c.raw)),
  );
  // Persisted form written by the original saveFxSettings must load back identically.
  g.save.forEach((c) => close(c.settings, JSON.parse(w.load_fx_settings(c.out, false))));
  g.gates.forEach((c) => {
    const s = JSON.stringify(c.settings);
    assert.equal(w.motion_reduced(s, c.prefers), c.motionReduced);
    assert.equal(w.should_spawn_confetti(s, c.prefers), c.confetti);
    assert.equal(w.should_pulse_leds(s, c.prefers), c.pulse);
    assert.equal(w.should_play_result_cue(s), c.cue);
  });
  assert.equal(w.fx_settings_key(), 'wheel.fxSettings.v1');
});

test('segment store', () => {
  const g = golden('segments');
  g.serialize.forEach((c) => assert.equal(w.serialize_segments(JSON.stringify(c.segments)), c.out));
  for (const c of g.deserialize) {
    if (c.ok) close(c.out, JSON.parse(w.deserialize_segments(c.raw)), c.raw);
    else {
      let thrown = null;
      try {
        w.deserialize_segments(c.raw);
      } catch (e) {
        thrown = e;
      }
      assert.ok(thrown, `expected throw for ${c.raw}`);
      if (c.parse) assert.match(thrown.message, /^JSON parse error:/);
      else assert.equal(thrown.message, c.error, c.raw);
    }
  }
  g.load.forEach((c) =>
    close(
      c.out,
      JSON.parse(w.load_segments(JSON.stringify(c.fallback), c.raw)),
      JSON.stringify(c.raw),
    ),
  );
  for (const c of g.save) {
    if (c.ok) assert.equal(w.save_segments_payload(JSON.stringify(c.segments)), c.out);
    else
      assert.throws(() => w.save_segments_payload(JSON.stringify(c.segments)), {
        message: c.error,
      });
  }
  assert.equal(w.min_segments(), 2);
});

test('spin history', () => {
  for (const c of golden('history').cases) {
    close(c.loaded, JSON.parse(w.load_spin_history(c.raw)));
    const out = w.push_spin_history(c.raw, c.label, c.at);
    close(c.out, JSON.parse(out));
    assert.equal(out, c.stored);
  }
});

test('share', () => {
  const g = golden('share');
  g.encode.forEach((c) =>
    assert.equal(w.encode_spin_share(c.winner, JSON.stringify(c.segments)), c.out),
  );
  g.decode.forEach((c) => {
    const r = w.decode_spin_share(c.hash);
    close(c.out, r === undefined ? null : JSON.parse(r), c.hash);
  });
});

test('current segment', () => {
  for (const c of golden('wheel').cases) {
    close(
      [c.index, c.start, c.end],
      Array.from(w.current_segment(c.count, c.angle)),
      JSON.stringify(c),
    );
  }
});

test('spin simulations', () => {
  for (const c of golden('spin').cases) {
    const s = c.spec;
    const tag = `seed ${s.seed}`;
    const ctl = w.SpinController.seeded(
      s.initialAngle === undefined ? 0 : num(s.initialAngle),
      s.friction ?? 0.96,
      s.seed,
    );
    close(c.init, { friction: ctl.friction, angle: ctl.current_angle }, tag);
    if (s.weights) ctl.set_segment_weights(nums(s.weights));
    assert.equal(ctl.start_spin(), c.started, tag);
    assert.equal(ctl.start_spin(), c.startedAgain, tag);
    close(
      c.afterStart,
      {
        velocity: ctl.angular_velocity,
        targetIndex: ctl.last_target_index < 0 ? null : ctl.last_target_index,
      },
      tag,
    );
    let ti = 0;
    let steps = 0;
    while (ctl.is_spinning && steps < 100000) {
      ctl.update();
      steps += 1;
      if (ti < c.trace.length && c.trace[ti][0] === steps) {
        close(
          c.trace[ti],
          [steps, ctl.current_angle, ctl.angular_velocity, ctl.is_spinning ? 1 : 0],
          `${tag} step ${steps}`,
        );
        ti += 1;
      }
    }
    assert.equal(ti, c.trace.length, tag);
    assert.equal(steps, c.steps, tag);
    const done = ctl.take_completed();
    close(c.finalDeg, done === undefined ? null : done, tag);
    close(c.idleAngle, ctl.update(), tag);
    ctl.free();
  }
});

test('config', () => {
  for (const c of golden('config').cases)
    close(c.out, JSON.parse(w.app_config_json(c.raw)), `config ${c.raw}`);
});

test('CSPRNG-backed helpers work in WASM (getrandom wasm_js)', () => {
  for (let i = 0; i < 200; i += 1) {
    const f = w.random_float();
    assert.ok(f >= 0 && f < 1);
    const r = w.random_float_range(5, 10);
    assert.ok(r >= 5 && r < 10);
    assert.ok(w.random_index(7) < 7);
  }
  assert.notEqual(w.random_float(), w.random_float());
  const c = new w.SpinController(0, 0.96);
  assert.equal(c.start_spin(), true);
  let n = 0;
  while (c.is_spinning && n++ < 10000) c.update();
  assert.equal(c.is_spinning, false);
  assert.ok(c.take_completed() >= 0);
});
