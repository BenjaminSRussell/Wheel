# Local evidence (Windows)

CI is pending (GitHub Actions billing), so every check was run locally and the exact commands with real
(tail-truncated) output are below.

- Date: 2026-12-05T03:38Z
- Commit under test: 09061c015e56ffe020b9087b782e68a9a3a309df (branch rust/convert)
- OS: MINGW64_NT-10.0-26300 3.4.9-be826601.x86_64 on Windows 11 (Git Bash)
- cargo 1.100.1 (3acc79c0c 2026-11-05), rustc 1.100.1 (20ddd0171 2026-11-25), wasm-pack 0.13.1, node v22.23.5, Version 1.65.2
## 1. Rust: format, lint, tests, audit

```
$ cargo fmt --all --check && echo fmt-ok
fmt-ok
[exit code 0]
```

```
$ cargo clippy --workspace --all-targets -- -D warnings
    Finished `dev` profile [unoptimized + debuginfo] target(s) in 0.82s
[exit code 0]
```

```
$ cargo clippy -p wheel-core --target wasm32-unknown-unknown -- -D warnings
    Finished `dev` profile [unoptimized + debuginfo] target(s) in 0.35s
[exit code 0]
```

```
$ cargo test --workspace
test segment_store::tests::history_ignores_corrupt_storage ... ok
test share::tests::round_trips_unicode ... ok
test segment_store::tests::history_is_newest_first_and_capped ... ok

test result: ok. 49 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.05s

     Running tests\parity.rs (target\debug\build\wheel-core/68ea716679647662\out\parity-68ea716679647662.exe)

running 12 tests
test crypto ... ok
test contrast ... ok
test fx_settings ... ok
test current_segment ... ok
test math ... ok
test share ... ok
test segment_store ... ok
test pi_constant_sanity ... ok
test weighted ... ok
test spin_history ... ok
test app_config ... ok
test spin_simulations ... ok

test result: ok. 12 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.07s

     Running unittests src\lib.rs (target\debug\build\wheel-server/c6744ee5c35b2edb\out\wheel_server-c6744ee5c35b2edb.exe)

running 3 tests
test tests::port_parsing ... ok
test tests::resolve_blocks_traversal ... ok
test tests::mime_types ... ok

test result: ok. 3 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.01s

     Running unittests src\main.rs (target\debug\build\wheel-server/e9cf72d67a786895\out\wheel_server-e9cf72d67a786895.exe)

running 0 tests

test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s

     Running tests\http.rs (target\debug\build\wheel-server/4ab435f17ba4d0ce\out\http-4ab435f17ba4d0ce.exe)

running 3 tests
test post_is_rejected ... ok
test serves_files_with_correct_headers ... ok
test missing_and_traversal_are_404 ... ok

test result: ok. 3 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.03s

   Doc-tests wheel_core

running 0 tests

test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s

   Doc-tests wheel_server

running 0 tests

test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s

[exit code 0]
```

```
$ cargo audit
    Fetching advisory database from `https://github.com/RustSec/advisory-db.git`
      Loaded 1617 security advisories (from C:\Users\Ben\.cargo\advisory-db)
    Updating crates.io index
    Scanning Cargo.lock for vulnerabilities (97 crate dependencies)
[exit code 0]
```

## 2. Parity: goldens from the ORIGINAL JS, native Rust and compiled WASM

```
$ node parity/gen_golden.mjs && git status --short parity/golden && echo 'goldens reproducible (no diff above)'
golden written to C:\Users\Ben\Github\_wt\Wheel-rust\parity\golden from c611045
goldens reproducible (no diff above)
[exit code 0]
```

```
$ cargo test -p wheel-core --test parity
    Finished `test` profile [unoptimized + debuginfo] target(s) in 0.23s
     Running tests\parity.rs (target\debug\build\wheel-core/0de3071134634868\out\parity-0de3071134634868.exe)

running 12 tests
test math ... ok
test pi_constant_sanity ... ok
test share ... ok
test crypto ... ok
test contrast ... ok
test weighted ... ok
test spin_history ... ok
test segment_store ... ok
test fx_settings ... ok
test current_segment ... ok
test app_config ... ok
test spin_simulations ... ok

test result: ok. 12 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.11s

[exit code 0]
```

```
$ npm run parity:wasm
  ...
# Subtest: share
ok 8 - share
  ---
  duration_ms: 1.0838
  type: 'test'
  ...
# Subtest: current segment
ok 9 - current segment
  ---
  duration_ms: 1.2064
  type: 'test'
  ...
# Subtest: spin simulations
ok 10 - spin simulations
  ---
  duration_ms: 40.001
  type: 'test'
  ...
# Subtest: config
ok 11 - config
  ---
  duration_ms: 2.6074
  type: 'test'
  ...
# Subtest: CSPRNG-backed helpers work in WASM (getrandom wasm_js)
ok 12 - CSPRNG-backed helpers work in WASM (getrandom wasm_js)
  ---
  duration_ms: 3.5319
  type: 'test'
  ...
1..12
# tests 12
# suites 0
# pass 12
# fail 0
# cancelled 0
# skipped 0
# todo 0
# duration_ms 148.284
[exit code 0]
```

## 3. JS shell: lint, format, audit

```
$ npm run lint:ci

> 2d-tech-wheel@1.0.0 lint:ci
> eslint "src/**/*.js" "scripts/**/*.mjs" "parity/**/*.mjs" "tests/**/*.js" --max-warnings=0 --report-unused-disable-directives

[baseline-browser-mapping] The data in this module is over two months old.  To ensure accurate Baseline data, please update: `npm i baseline-browser-mapping@latest -D`
[exit code 0]
```

```
$ npm run format:check
> 2d-tech-wheel@1.0.0 format:check
> prettier --check "src/**/*.js" "scripts/**/*.mjs" "parity/**/*.mjs" "tests/**/*.js" index.html package.json --config config/.prettierrc.json

Checking formatting...
All matched files use Prettier code style!
[exit code 0]  (re-run after prettier --write on tests/e2e/smoke.spec.js; first run flagged that file)
```

```
$ npm run audit:ci

> 2d-tech-wheel@1.0.0 audit:ci
> npm audit --omit dev --audit-level=moderate

found 0 vulnerabilities
[exit code 0]
```

## 4. Build the site and serve it with the Rust server

```
$ npm run build
[INFO]: Installing wasm-bindgen...
[INFO]: Optional field missing from Cargo.toml: 'repository'. This is not necessary, but recommended
[INFO]: License key is set in Cargo.toml but no LICENSE file(s) were found; Please add the LICENSE file(s) to your project directory
[INFO]: :-) Done in 1.31s
[INFO]: :-) Your wasm pkg is ready to publish at pkg.
built C:\Users\Ben\Github\_wt\Wheel-rust\dist
[exit code 0]
```

```
$ cargo build --release -p wheel-server
    Blocking waiting for file lock on package cache
    Finished `release` profile [optimized] target(s) in 0.96s
[exit code 0]
```

```
$ curl -s -D - -o /dev/null http://127.0.0.1:4180/
HTTP/1.1 200 OK
Server: tiny-http (Rust)
Date: Sat, 05 Dec 2026 03:39:30 GMT
Access-Control-Allow-Origin: *
X-Content-Type-Options: nosniff
Cache-Control: no-cache
Content-Type: text/html; charset=utf-8
Content-Length: 12061

[exit code 0]
```

```
$ curl -s -D - -o /dev/null http://127.0.0.1:4180/pkg/wheel_core_bg.wasm
HTTP/1.1 200 OK
Server: tiny-http (Rust)
Date: Sat, 05 Dec 2026 03:39:31 GMT
Access-Control-Allow-Origin: *
X-Content-Type-Options: nosniff
Cache-Control: no-cache
Content-Type: application/wasm
Transfer-Encoding: chunked

[exit code 0]
```

```
$ curl -s -o /dev/null -w '%{http_code}\n' 'http://127.0.0.1:4180/../Cargo.toml'; curl -s -o /dev/null -w '%{http_code}\n' --path-as-is 'http://127.0.0.1:4180/%2e%2e/Cargo.toml'
404
404
[exit code 0]
```

Server log:
```
Serving "dist" at http://127.0.0.1:4180
```

## 5. Playwright smoke (starts the Rust server, real Chromium + WebGL via SwiftShader)

```
$ E2E_SCREENSHOT=docs/wheel-smoke.png npx playwright test
[WebServer]     Finished `release` profile [optimized] target(s) in 0.09s
[WebServer]      Running `target\release\wheel-server.exe dist`
[WebServer] Serving "dist" at http://127.0.0.1:4173

Running 2 tests using 1 worker

  ok 1 tests\e2e\smoke.spec.js:3:1 › loads, renders the wheel, and a spin yields a result via the WASM core (4.9s)
  ok 2 tests\e2e\smoke.spec.js:58:1 › a shared-result link is decoded by the WASM core and shown (274ms)
[WebServer] 
[WebServer] error: process didn't exit successfully: `target\release\wheel-server.exe dist` (exit code: 1)

  2 passed (8.4s)
[exit code 0]
```

Screenshot of the page during the run: docs/wheel-smoke.png
