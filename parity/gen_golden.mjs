// Generates parity/golden/*.json by running the ORIGINAL JavaScript modules.
// The originals are materialised from git (ORIG_REF, default c611045 = main before the
// Rust conversion) into parity/.orig so this keeps working after the JS is deleted.
// Non-finite numbers are encoded as {"$num":"NaN"|"Infinity"|"-Infinity"}.
import { execFileSync } from 'node:child_process';
import { mkdirSync, rmSync, writeFileSync, readFileSync } from 'node:fs';
import { dirname, join } from 'node:path';
import { fileURLToPath, pathToFileURL } from 'node:url';

const root = join(dirname(fileURLToPath(import.meta.url)), '..');
const ORIG_REF = process.env.ORIG_REF || 'c611045';
const origDir = join(root, 'parity', '.orig');
const goldenDir = join(root, 'parity', 'golden');
rmSync(origDir, { recursive: true, force: true });
mkdirSync(origDir, { recursive: true });
mkdirSync(goldenDir, { recursive: true });
const tarFile = join(origDir, 'orig.tar');
execFileSync('git', ['-C', root, 'archive', '--format=tar', '-o', tarFile, ORIG_REF, 'src']);
execFileSync('tar', ['-xf', 'orig.tar'], { cwd: origDir });
// Original modules import 'three' (Wheel.js); resolve via the repo's node_modules.
const mod = (p, q = '') => import(pathToFileURL(join(origDir, 'src', p)).href + q);

const enc = (v) =>
  JSON.stringify(v, (_k, x) =>
    typeof x === 'number' && !Number.isFinite(x)
      ? { $num: Number.isNaN(x) ? 'NaN' : x > 0 ? 'Infinity' : '-Infinity' }
      : x,
  );
const write = (name, data) => writeFileSync(join(goldenDir, `${name}.json`), enc(data) + '\n');

// ---- deterministic RNG (mulberry32), mirrored by SeededRng in wheel-core ----
function mulberry32(seed) {
  let a = seed | 0;
  return () => {
    a = (a + 0x6d2b79f5) | 0;
    let t = Math.imul(a ^ (a >>> 15), 1 | a);
    t = (t + Math.imul(t ^ (t >>> 7), 61 | t)) ^ t;
    return (t ^ (t >>> 14)) >>> 0;
  };
}
const realCrypto = globalThis.crypto;
function seedCrypto(seed) {
  const next = mulberry32(seed);
  Object.defineProperty(globalThis, 'crypto', {
    configurable: true,
    value: { getRandomValues: (arr) => ((arr[0] = next()), arr) },
  });
}
function restoreCrypto() {
  Object.defineProperty(globalThis, 'crypto', { configurable: true, value: realCrypto });
}
globalThis.requestAnimationFrame = () => 1;
globalThis.cancelAnimationFrame = () => {};

const math = await mod('utils/math.js');
const weighted = await mod('utils/weighted.js');
const cryptoMod = await mod('utils/crypto.js');
const contrast = await mod('utils/contrast.js');
const fx = await mod('utils/fxSettings.js');
const store = await mod('utils/segmentStore.js');
const { SpinController } = await mod('controllers/SpinController.js');
const { Wheel } = await mod('components/Wheel.js');

const PI = Math.PI;
const memStorage = (initial = {}) => {
  const m = new Map(Object.entries(initial));
  return { m, getItem: (k) => m.get(k) ?? null, setItem: (k, v) => m.set(k, String(v)) };
};

// ---- math ----
const angles = [
  0,
  -0,
  1,
  -1,
  PI,
  -PI,
  PI / 2,
  2 * PI,
  -2 * PI,
  4 * PI,
  7,
  -7,
  100,
  -100,
  1e-12,
  -1e-12,
  6.283185307179586,
  6.283185307179585,
  1e5,
  -1e5,
  123456.789,
  NaN,
];
write('math', {
  normalize: angles.map((a) => ({ in: a, out: math.normalizeAngleRad(a) })),
  degToRad: [0, 1, 45, 90, 180, 360, -90, 720.5, 1e-9].map((d) => ({
    in: d,
    out: math.degToRad(d),
  })),
  radToDeg: [0, 1, PI, PI / 4, 2 * PI, -PI, 12.5, 1e-9].map((r) => ({
    in: r,
    out: math.radToDeg(r),
  })),
});

// ---- crypto (seeded) ----
const ops = [
  ['float'],
  ['range', 2, 5],
  ['signed', 3],
  ['index', 6],
  ['range', -4, 4],
  ['float'],
  ['index', 1],
  ['signed', 0.05],
];
const cryptoCases = [0, 1, 42, 12345, 0xdeadbeef, 4294967295].map((seed) => {
  seedCrypto(seed);
  const arr = [0, 1, 2, 3, 4, 5];
  const out = ops.map(([k, a, b]) => {
    if (k === 'float') return cryptoMod.cryptoRandomFloat();
    if (k === 'range') return cryptoMod.cryptoRandomFloatRange(a, b);
    if (k === 'signed') return cryptoMod.cryptoRandomSignedRange(a);
    return cryptoMod.cryptoRandomArrayElement(arr.slice(0, a));
  });
  // The raw u32 stream too, so SeededRng itself is verified.
  const next = mulberry32(seed);
  const raw = Array.from({ length: 8 }, () => next());
  restoreCrypto();
  return { seed, ops, out, raw };
});
write('crypto', { cases: cryptoCases });

// ---- weighted ----
const weightSets = [
  [3, 1],
  [1, 1, 1, 1],
  [0, 0, 0],
  [1, 0, 1],
  [0, 1, 0, 0],
  [5],
  [],
  [NaN, 2, -1, Infinity, 1],
  [0.1, 0.2, 0.7],
  [1e-9, 1],
  [10, 0, 0, 0, 5],
];
const rands = [0, 0.05, 0.1, 0.25, 0.33, 0.5, 0.74, 0.75, 0.9, 0.999999, 0.9999999999];
write('weighted', {
  normalize: weightSets.map((w) => ({ in: w, out: weighted.normalizeWeights(w) })),
  pick: weightSets.flatMap((w) =>
    rands.map((r) => ({ weights: w, rands: [r], out: weighted.pickWeightedIndex(w, () => r) })),
  ),
  angle: [
    [0, 2],
    [1, 2],
    [0, 8],
    [3, 8],
    [7, 8],
    [2, 5],
    [11, 12],
    [0, 1],
    [-1, 4],
  ].flatMap(([i, c]) =>
    [0, 0.1, 0.5, 0.9, 0.999999].map((r) => ({
      index: i,
      count: c,
      rand: r,
      out: weighted.angleForSegmentIndex(i, c, () => r),
    })),
  ),
});

// ---- contrast ----
const colors = [
  0,
  0xffffff,
  0xff0000,
  0x00ff00,
  0x0000ff,
  0x777777,
  0x767676,
  0x1a0a00,
  0xff6600,
  0xcccccc,
  0x8b0000,
  0x4b0082,
  0xffa500,
  0x2f4f2f,
  0x0a0a0a,
  0x03928,
  0x1000000,
  0x1ffffff,
  0xffffffff,
  -1,
  1.9,
  255.5,
  NaN,
];
const segSets = [
  [
    { label: 'dark', color: 0 },
    { label: 'mid', color: 0x777777 },
  ],
  [
    { label: 'Witch\'s "Brew"', color: 0x4b0082 },
    { label: 'Ghost', color: 0xcccccc },
    { label: 'X', color: 0x808080 },
  ],
  [],
];
write('contrast', {
  luminance: colors.map((c) => ({ in: c, out: contrast.relativeLuminance(c) })),
  ratio: colors.flatMap((a, i) =>
    [colors[(i + 3) % colors.length], 0xffffff, 0].map((b) => ({
      a,
      b,
      out: contrast.contrastRatio(a, b),
    })),
  ),
  best: colors.map((c) => ({ in: c, out: contrast.bestTextColor(c) })),
  css: colors.map((c) => ({ in: c, out: contrast.toCssHex(c) })),
  audit: segSets.flatMap((segments) =>
    [undefined, 3, 4.5, 6, 7, 21.5].map((min) => ({
      segments,
      min: min ?? 4.5,
      out:
        min === undefined
          ? contrast.auditSegmentContrast(segments)
          : contrast.auditSegmentContrast(segments, min),
    })),
  ),
});

// ---- fx settings ----
const storedCases = [
  null,
  '',
  '{not json',
  '7',
  'null',
  '[]',
  '{}',
  '{"audio":true}',
  '{"audio":false,"confetti":false}',
  '{"confetti":"yes","ledPulse":1,"forceReducedMotion":true}',
  '{"audio":null,"ledPulse":false}',
  '{"confetti":false,"ledPulse":false,"forceReducedMotion":true,"audio":true,"extra":1}',
];
const partials = [
  null,
  undefined,
  {},
  { confetti: true },
  { confetti: true, forceReducedMotion: true },
  { ledPulse: true },
  { ledPulse: true, forceReducedMotion: true },
  { confetti: 1, ledPulse: 'x' },
  { audio: true },
  { audio: 0 },
  { confetti: false, ledPulse: false },
];
write('fx', {
  defaults: [false, true].map((p) => ({ prefers: p, out: fx.defaultFxSettings(p) })),
  load: storedCases.flatMap((raw) =>
    [false, true].map((p) => ({
      raw,
      prefers: p,
      out: fx.loadFxSettings(
        raw === null ? memStorage() : memStorage({ [fx.FX_SETTINGS_KEY]: raw }),
        p,
      ),
    })),
  ),
  save: [
    fx.defaultFxSettings(false),
    fx.defaultFxSettings(true),
    { confetti: false, ledPulse: true, forceReducedMotion: true, audio: false },
  ].map((s) => {
    const st = memStorage();
    fx.saveFxSettings(s, st);
    return { settings: s, out: st.m.get(fx.FX_SETTINGS_KEY) };
  }),
  gates: partials.flatMap((s) =>
    [false, true].map((p) => ({
      settings: s ?? null,
      prefers: p,
      motionReduced: fx.motionReduced(s, p),
      confetti: fx.shouldSpawnConfetti(s, p),
      pulse: fx.shouldPulseLeds(s, p),
      cue: fx.playResultCue(s, undefined) === false && Boolean(s?.audio),
    })),
  ),
});

// ---- segment store ----
const seg = (label, color, extra = {}) => ({ label, color, ...extra });
const A = seg('A', 0xff0000),
  B = seg('B', 0x00ff00);
const payloads = [
  store.serializeSegments([A, B]),
  store.serializeSegments([A, seg('B', 2, { weight: 3 }), seg('C', 3, { weight: 0 })]),
  store.serializeSegments([A, seg('B', 2, { weight: -1 })]),
  store.serializeSegments([A]),
  store.serializeSegments([]),
  JSON.stringify({ version: 1, segments: [A, { label: 'x', color: 'red' }] }),
  JSON.stringify({ version: 1, segments: [A, { label: 5, color: 1 }] }),
  JSON.stringify({ version: 1, segments: [A, null] }),
  JSON.stringify({ version: 1, segments: [A, B, seg('C', 1, { weight: null })] }),
  JSON.stringify({ version: 1, segments: [A, B, seg('C', 1, { weight: '3' })] }),
  JSON.stringify({
    version: 1,
    segments: [A, B, seg('C', 1.5, { extra: { n: [1, 2] }, é: '☃' })],
  }),
  JSON.stringify({ segments: [A, B] }),
  JSON.stringify({ segments: 'nope' }),
  'null',
  '[]',
  '{}',
  '[[]]',
  '"abc"',
  '12',
  '',
  '{bad',
  '{"segments":[',
];
const tryDe = (raw) => {
  try {
    return { ok: true, out: store.deserializeSegments(raw) };
  } catch (e) {
    return e instanceof SyntaxError
      ? { ok: false, parse: true }
      : { ok: false, parse: false, error: e.message };
  }
};
const fallback = [seg('F1', 1), seg('F2', 2), seg('F3', 3)];
write('segments', {
  serialize: [[A, B], [A, seg('B', 2, { weight: 3 })], [], [seg('é"\n', 0xffffff)]].map((s) => ({
    segments: s,
    out: store.serializeSegments(s),
  })),
  deserialize: payloads.map((raw) => ({ raw, ...tryDe(raw) })),
  load: [null, ...payloads].map((raw) => ({
    raw,
    fallback,
    out: store.loadSegments(
      fallback,
      raw === null ? memStorage() : memStorage({ [store.STORAGE_KEY]: raw }),
    ),
  })),
  save: [[A, B], [A], []].map((s) => {
    const st = memStorage();
    try {
      store.saveSegments(s, st);
      return { segments: s, ok: true, out: st.m.get(store.STORAGE_KEY) };
    } catch (e) {
      return { segments: s, ok: false, error: e.message };
    }
  }),
});

// ---- spin history (Date mocked for determinism) ----
const RealDate = globalThis.Date;
const histCases = [
  null,
  '[]',
  '{bad',
  '{}',
  '5',
  '[{"label":"old","at":"x"}]',
  JSON.stringify(Array.from({ length: 60 }, (_, i) => ({ label: `L${i}`, at: 't' }))),
];
globalThis.Date = class extends RealDate {
  constructor(...a) {
    super(...(a.length ? a : ['2026-03-04T05:06:07.089Z']));
  }
};
const history = histCases.map((raw) => {
  const st = memStorage(raw === null ? {} : { [store.HISTORY_KEY]: raw });
  const loaded = store.loadSpinHistory(st);
  const out = store.pushSpinHistory('Café "x"', st);
  return {
    raw,
    at: '2026-03-04T05:06:07.089Z',
    label: 'Café "x"',
    loaded,
    out,
    stored: st.m.get(store.HISTORY_KEY),
  };
});
globalThis.Date = RealDate;
write('history', { cases: history });

// ---- share (functions live inside main.js; extracted from the original source) ----
{
  const src = readFileSync(join(origDir, 'src', 'main.js'), 'utf8');
  const a = src.indexOf('function encodeSpinShare');
  const b = src.indexOf('function currentSegmentLabels');
  const { encodeSpinShare, decodeSpinShare } = new Function(
    `${src.slice(a, b)}; return { encodeSpinShare, decodeSpinShare };`,
  )();
  const payloads2 = [
    { v: 1, winner: 'Haunted House', segments: ['Haunted House', 'Pumpkin Patch'] },
    { v: 1, winner: 'Café ☃ 🎃 "q" \\ /', segments: [] },
    { v: 1, winner: '??>>~~', segments: ['a', 'b', 'c'] },
    { v: 1, winner: '', segments: [] },
  ];
  const encoded = payloads2.map((p) => ({
    winner: p.winner,
    segments: p.segments,
    out: encodeSpinShare(p),
  }));
  const tok = encoded[0].out.slice('#spin='.length);
  const hashes = [
    '',
    '#',
    '#spin=',
    '#other=1',
    '#spin=!!!',
    '#spin=Zm9v',
    '#spin=e30',
    '#spin=e30=',
    '#spin=e3',
    '#spin=e',
    '#spin=bnVsbA',
    '#spin=gA',
    `#spin=${tok}`,
    `?a=1&spin=${tok}`,
    `#x=1&spin=${tok}`,
    `x#spin=${tok}`,
    `spin=${tok}`,
    `#spin=&spin=${tok}`,
    `#spin=${tok}&other=2`,
    `#spin=${tok}==`,
    ...encoded.map((e) => e.out),
  ];
  write('share', {
    encode: encoded,
    decode: hashes.map((h) => ({ hash: h, out: decodeSpinShare(h) })),
  });
}

// ---- Wheel.getCurrentSegment (original method run on a stub `this`) ----
{
  const counts = [2, 3, 4, 5, 8, 12];
  const wangles = [
    0,
    0.1,
    PI / 4,
    PI / 2,
    PI,
    3,
    6.28,
    6.2831853,
    -1,
    -PI / 2,
    10,
    100.5,
    1e3,
    4 * PI,
    2 * PI,
    PI / 8,
    (5 * PI) / 8,
  ];
  const cases = [];
  for (const count of counts) {
    const segArc = (2 * PI) / count;
    const segments = Array.from({ length: count }, (_, i) => ({
      label: `S${i}`,
      startRad: i * segArc,
      endRad: (i + 1) * segArc,
    }));
    for (const angle of wangles) {
      const r = Wheel.prototype.getCurrentSegment.call({
        segments,
        wheelGroup: { rotation: { z: angle } },
      });
      cases.push({ count, angle, index: r.index, start: r.segmentStart, end: r.segmentEnd });
    }
  }
  const r0 = Wheel.prototype.getCurrentSegment.call({
    segments: [],
    wheelGroup: { rotation: { z: 1 } },
  });
  cases.push({ count: 0, angle: 1, index: r0.index, start: r0.segmentStart, end: r0.segmentEnd });
  write('wheel', { cases });
}

// ---- spin simulations (seeded RNG, stepped frames) ----
const spinSpecs = [
  { seed: 1, weights: null },
  { seed: 2, weights: null },
  { seed: 99, weights: null },
  { seed: 3, weights: [1, 1, 1, 1] },
  { seed: 4, weights: [0, 1, 0, 0] },
  { seed: 5, weights: [3, 1] },
  { seed: 6, weights: [0, 0, 0] },
  { seed: 7, weights: [1, 1, 1, 1, 1, 1, 1, 1], initialAngle: 2.5 },
  { seed: 8, weights: null, initialAngle: -4 },
  { seed: 9, weights: null, friction: 0.9 },
  { seed: 10, weights: null, friction: 0.99 },
  { seed: 11, weights: null, initialAngle: NaN },
  { seed: 12, weights: [2, 0, 5], initialAngle: 100.25, friction: 0.95 },
  { seed: 13, weights: null, friction: -1 },
  { seed: 14, weights: null, friction: 2 },
  { seed: 15, weights: [1, 2, 3, 4, 5] },
  { seed: 16, weights: null, initialAngle: 6.283185307179586 },
];
const spins = spinSpecs.map((spec) => {
  seedCrypto(spec.seed);
  const c = new SpinController({
    ...(spec.initialAngle !== undefined && { initialAngle: spec.initialAngle }),
    ...(spec.friction !== undefined && { friction: spec.friction }),
  });
  const init = { friction: c.friction, angle: c.currentAngle };
  if (spec.weights) c.setSegmentWeights(spec.weights);
  let done = null;
  const started = c.startSpin((deg) => (done = deg));
  const startedAgain = c.startSpin();
  const afterStart = { velocity: c.angularVelocity, targetIndex: c.lastTargetIndex };
  const trace = [];
  let steps = 0;
  while (c.isSpinning && steps < 100000) {
    c.update();
    steps += 1;
    trace.push([steps, c.currentAngle, c.angularVelocity, c.isSpinning ? 1 : 0]);
  }
  restoreCrypto();
  // Keep the first 40 frames, every 7th after, and the last 5 (full run is replayed by the tests).
  const sampled = trace.filter((t, i) => i < 40 || i % 7 === 0 || i >= trace.length - 5);
  const idleAngle = c.update();
  return {
    spec,
    init,
    started,
    startedAgain,
    afterStart,
    steps,
    trace: sampled,
    finalDeg: done,
    idleAngle,
  };
});
write('spin', { cases: spins });

// ---- config (with and without stored segments) ----
{
  const stored = store.serializeSegments([seg('One', 1), seg('Two', 2, { weight: 2 })]);
  const variants = [
    { name: 'none', raw: null },
    { name: 'valid', raw: stored },
    { name: 'invalid', raw: '{nope' },
  ];
  const out = [];
  for (const v of variants) {
    globalThis.localStorage = { getItem: (k) => (k === store.STORAGE_KEY ? v.raw : null) };
    const m = await mod('config/appConfig.js', `?v=${v.name}`);
    out.push({ raw: v.raw, out: JSON.parse(JSON.stringify(m.APP_CONFIG)) });
  }
  delete globalThis.localStorage;
  write('config', { cases: out });
}
console.log(`golden written to ${goldenDir} from ${ORIG_REF}`);
