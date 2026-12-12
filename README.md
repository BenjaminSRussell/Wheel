# 2D Tech Wheel

> A modern, customizable 2D spinning wheel built with Three.js and a physics-based spin controller. Features tech-themed segments with smooth animations, LED effects, and confetti celebrations.

![Spinning Wheel Demo](./visual.png)

---

## Features

- **Tech-Themed Segments**: 8 programming languages and technologies (JavaScript, Python, TypeScript, React, Node.js, Go, Rust, Swift)
- **Physics-Based Spinning**: Custom spin controller with realistic deceleration and momentum
- **LED Rim Effects**: Animated LED lights around the wheel perimeter with pulsing colors
- **Confetti System**: Particle-based confetti celebration when the wheel stops
- **Smooth Animations**: 60fps rendering with optimized Three.js performance
- **Responsive Design**: Adapts to different screen sizes and orientations
- **Customizable**: Easy to modify segments, colors, and wheel configuration
- **Modern Architecture**: Clean ES6+ modules with separation of concerns

---

## Technologies Used

- **Graphics**: [Three.js](https://threejs.org/) - 3D graphics library for WebGL
- **Physics**: Custom physics-based spin controller with realistic deceleration
- **Particle Effects**: Custom confetti system using Three.js geometries
- **Module System**: Native ES6 modules with modern import/export syntax
- **Code Quality**: ESLint with modern rules, Prettier for formatting

---

## Code Architecture

The project follows a modular architecture with clear separation of concerns:

```mermaid
graph TD
    A[main.js] --> B[Wheel Component]
    A --> C[SpinController]
    A --> D[ConfettiSystem]
    A --> E[Scene Config]

    B --> F[Wheel Geometry]
    B --> G[LED Lights]
    B --> H[Pointer]
    B --> I[Text Labels]

    C --> J[Physics Engine]
    C --> K[Animation Loop]

    D --> L[Particle System]
    D --> M[Confetti Particles]

    N[Utils] --> O[Crypto Utils]
    N --> P[Math Utils]

    Q[Config] --> R[Constants]
    Q --> S[Wheel Config]
    Q --> T[Physics Config]
    Q --> U[Scene Config]

    B --> N
    C --> N
    D --> N
    A --> Q

    E --> M[WebGL Renderer]
    F --> N[Segment Colors]
    F --> O[Tech Labels]

    style A fill:#e1f5fe
    style B fill:#f3e5f5
    style C fill:#e8f5e8
    style D fill:#fff3e0
```

---

## Getting Started

### Prerequisites

- Node.js 18.0.0 or higher
- A modern web browser that supports WebGL and ES Modules

### Installation

1. **Clone the repository:**

   ```bash
   git clone https://github.com/your-username/2d-tech-wheel.git
   cd 2d-tech-wheel
   ```

2. **Install prerequisites:** Node 20+, Rust (stable, edition 2024) with the `wasm32-unknown-unknown` target, and `wasm-pack`
   (`rustup target add wasm32-unknown-unknown && cargo install wasm-pack`). Then:
   ```bash
   npm install
   ```

### Architecture

All logic is Rust, in `crates/wheel-core` (math, weighted selection, contrast, FX settings, segment
store validation, spin physics state machine, config, share links, randomness). It builds natively
(for `cargo test`) and to WASM via `wasm-bindgen`/`wasm-pack`. The JS left in `src/` is the browser
shell: Three.js rendering (`components/Wheel.js`, `effects/ConfettiSystem.js`), DOM wiring
(`main.js`), `localStorage`/Web Audio/rAF glue, and `core.js`, which loads the WASM.
`crates/wheel-server` is a small Rust static server (replaces `start-server.js`/live-server).

### Running the Project

```bash
npm run build   # wasm-pack (web target) + copy shell, three.js and wasm into ./dist
npm start       # cargo run --release -p wheel-server -- dist  ->  http://127.0.0.1:8080
```

`PORT` (default `8080`) and `HOST` (default `127.0.0.1`) select the listen address; the server sends
`Access-Control-Allow-Origin: *` (as the previous `live-server --cors` did) and `X-Content-Type-Options: nosniff`.

---

## Code Quality Checks

- `cargo fmt --all --check`, `cargo clippy --workspace --all-targets -- -D warnings`, `cargo test --workspace`
- `npm run parity:wasm` - builds the WASM (nodejs target) and runs `parity/wasm_parity.test.mjs` against the goldens
- `npm run lint:ci` / `npm run format:check` - ESLint and Prettier for the remaining JS shell
- `npm run test:e2e` - Playwright smoke test (needs `npm run build` and `npx playwright install chromium`)
- `cargo audit` and `npm run audit:ci` - dependency audits

### Pre-commit Hooks

The project uses Husky and lint-staged to automatically run quality checks before each commit:

- ESLint with auto-fix on staged JavaScript files
- Prettier formatting on all staged files
- rustfmt on staged Rust files

Install hooks after cloning: `npm install` (runs `npm run prepare` automatically)

CI (`.github/workflows/rust-ci.yml`) runs all of the above. Local runs are recorded in `LOCAL_EVIDENCE.md`.

---

## Testing and parity

The original Jest tests were ported to Rust unit tests (`cargo test`, next to each module in
`crates/wheel-core/src`). Behaviour is pinned to the original JavaScript by golden files:

```bash
node parity/gen_golden.mjs   # re-generate parity/golden/*.json from the ORIGINAL JS (git ref c611045)
cargo test -p wheel-core --test parity   # native Rust vs goldens
npm run parity:wasm                      # compiled WASM (Node) vs goldens
```

Floats compare with a 1e-9 relative tolerance (absolute below magnitude 1) because V8 and Rust's libm may differ in the last
ulp for `pow`; seeded spin simulations (mulberry32 RNG injected into both implementations) match step for step.
Randomness is injectable (`Rng` trait): `CryptoRng` (getrandom -> `crypto.getRandomValues` in WASM), `SeededRng`, `SequenceRng`.

---

## How to Customize

All runtime configuration lives in **`crates/wheel-core/src/config.rs`** (rebuild with `npm run build`). It is the single source of truth: components such as `Wheel.js` read from it and hold no defaults of their own.

### Changing Wheel Segments (Labels and Colors)

1. **Open `crates/wheel-core/src/config.rs`**.
2. Edit `default_wheel_segments()` (`("Haunted House", 0x1a0a00), ...`).

3. `label` is the text and `color` is a `0xRRGGBB` number. An optional `weight` biases landing odds (see below).
4. Add or remove entries freely. The wheel recomputes segment angles automatically.
5. Segments saved in the in-app editor (localStorage) override these defaults until cleared.

Physics, confetti, LEDs and UI text are all in the same file.

### Weighted Segments & Effects Settings

- **Weights (#24):** any segment may carry an optional `weight` (default `1`), e.g.
  `{ "label": "Pizza", "color": 16711680, "weight": 3 }` in the segment editor JSON.
  A weight-3 segment lands ~3x as often as a weight-1 segment; `0` means never.
- **Effects panel:** toggles for _Confetti_, _LED pulse_, _Reduce motion_ (forces the
  reduced-motion path even if the OS doesn't ask for it) and _Sound cue_. Choices persist
  in `localStorage` (`wheel.fxSettings.v1`).
- **Audio & reduced motion (#27):** the result chime defaults **off** when the OS reports
  `prefers-reduced-motion: reduce`; you can still switch it on explicitly and that choice is
  remembered. With reduced motion (OS or forced), confetti and LED pulsing stay off.

### Customizing LED Effects

You can modify the LED rim effects by changing these properties in the Wheel constructor:

```javascript
ledCount: 16,           // Number of LED lights
ledRadius: 3.7,         // Distance from center
ledSize: 0.08,          // Size of each LED
ledColors: [0xff0000, 0x00ff00, 0x0000ff, 0xffff00, 0xff00ff, 0x00ffff]
```

---

## Code Consolidation & Improvements

The codebase has been recently consolidated and optimized for better maintainability:

### **Shared Utilities**

- **Crypto / Math** (`crates/wheel-core/src/{crypto,math}.rs`): secure, injectable randomness and angle helpers

### **Configuration Management**

- **Constants** (`src/config/constants.js`): All configuration values centralized
- **Wheel Config**: Segment definitions, colors, and geometry settings
- **Physics Config**: Spin controller parameters and thresholds
- **Scene Config**: Three.js scene, lighting, and camera settings
- **Effects Config**: Confetti and LED animation parameters

### **Benefits**

- **DRY Principle**: Eliminated duplicate code across components
- **Maintainability**: Single source of truth for all configuration
- **Type Safety**: Consistent parameter usage across the application
- **Performance**: Optimized imports and reduced bundle size
- **Extensibility**: Easy to add new features or modify existing ones

### **New File Structure**

```
src/
├── components/          # UI components
│   └── Wheel.js        # Main wheel component
├── controllers/         # Business logic
│   └── SpinController.js # Physics and spin logic
├── effects/            # Visual effects
│   └── ConfettiSystem.js # Particle effects
├── utils/              # Shared utilities
│   ├── crypto.js       # Cryptographic functions
│   ├── math.js         # Mathematical utilities
│   └── index.js        # Consolidated exports
├── config/             # Configuration
│   └── constants.js    # All app constants
└── main.js             # Application entry point
```

---

## Project Structure

```
src/
├── main.js                 # Entry point and scene setup
├── components/
│   └── Wheel.js           # Main wheel component (meshes + LEDs; segments come from config)
├── controllers/
│   └── SpinController.js  # Physics-based spinning logic
└── effects/
    └── ConfettiSystem.js  # Particle system for celebrations
```

## Contributing

Contributions, issues, and feature requests are welcome! Feel free to check the [issues page](https://github.com/your-username/2d-tech-wheel/issues).

Please read [CONTRIBUTING.md](CONTRIBUTING.md) for details on our code style, development workflow, and testing requirements.

---

## License

This project is licensed under the MIT License - see the [LICENSE.md](LICENSE.md) file for details.

## Shareable spin results

After a spin, **Copy share link** writes a `#spin=` hash URL that reopens the winner modal (no server). Segments are embedded in the hash payload.

## Segment color contrast

Segment labels are drawn in black or white, whichever has the higher WCAG
contrast against the segment color (`crates/wheel-core/src/contrast.rs`). On startup the
wheel logs a `console.warn` for any segment whose label contrast is below
WCAG AA (4.5:1). The default palette passes; check custom colors with
`auditSegmentContrast(segments)`.
