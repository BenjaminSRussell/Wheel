// Builds the static site into ./dist: the WASM core (wasm-pack, web target), the JS shell,
// index.html and the vendored three.js module. No bundler.
import { execFileSync } from 'node:child_process';
import { cpSync, existsSync, mkdirSync, rmSync } from 'node:fs';
import { dirname, join } from 'node:path';
import { fileURLToPath } from 'node:url';

const root = join(dirname(fileURLToPath(import.meta.url)), '..');
const dist = join(root, 'dist');
const wasmOnly = process.argv.includes('--wasm-only');

execFileSync(
  'wasm-pack',
  [
    'build',
    'crates/wheel-core',
    '--target',
    'web',
    '--release',
    '--out-dir',
    '../../pkg',
    '--out-name',
    'wheel_core',
  ],
  { cwd: root, stdio: 'inherit', shell: process.platform === 'win32' },
);
if (wasmOnly) process.exit(0);

rmSync(dist, { recursive: true, force: true });
mkdirSync(join(dist, 'pkg'), { recursive: true });
mkdirSync(join(dist, 'vendor'), { recursive: true });
cpSync(join(root, 'index.html'), join(dist, 'index.html'));
cpSync(join(root, 'src'), join(dist, 'src'), { recursive: true });
for (const f of ['wheel_core.js', 'wheel_core_bg.wasm'])
  cpSync(join(root, 'pkg', f), join(dist, 'pkg', f));
const three = join(root, 'node_modules', 'three', 'build');
cpSync(join(three, 'three.module.js'), join(dist, 'vendor', 'three.module.js'));
if (existsSync(join(three, 'three.core.js')))
  cpSync(join(three, 'three.core.js'), join(dist, 'vendor', 'three.core.js'));
console.log(`built ${dist}`);
