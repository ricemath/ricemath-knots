// Package test for @ricemath/knots: packs wasm/js with `npm pack`, installs the tarball offline into a
// temporary folder, imports the package from there and checks load() and load(bytes) against one
// recorded fixture result. Run after wasm/build-npm.sh and after the gate wrote the fixture results:
//   node --test wasm/tests/package.mjs
// The fixture results file is target/wasm/fixture_results.tsv, or the path in KNOTS_FIXTURE_RESULTS.
// Node standard library and npm only; no network.
import assert from 'node:assert/strict';
import { execFileSync } from 'node:child_process';
import { existsSync, mkdirSync, mkdtempSync, readFileSync, rmSync, writeFileSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { join } from 'node:path';
import { fileURLToPath, pathToFileURL } from 'node:url';
import { after, before, test } from 'node:test';

const jsDir = fileURLToPath(new URL('../js/', import.meta.url));
const rootDir = fileURLToPath(new URL('../../', import.meta.url));
const pkg = JSON.parse(readFileSync(join(jsDir, 'package.json'), 'utf8'));
const fixturePath = process.env.KNOTS_FIXTURE_RESULTS ?? join(rootDir, 'target/wasm/fixture_results.tsv');
const npm = process.platform === 'win32' ? 'npm.cmd' : 'npm';
const work = mkdtempSync(join(tmpdir(), 'knots-npm-'));
/** @type {{name: string, files: {path: string}[]}} */
let packed;
/** @type {string} */
let tarball;
/** @type {any} */
let installed;

before(() => {
  for (const f of ['knots.wasm', 'LICENSE-MIT', 'LICENSE-APACHE', 'NOTICE']) {
    assert.ok(existsSync(join(jsDir, f)), `wasm/js/${f} is missing: run wasm/build-npm.sh first`);
  }
  const out = execFileSync(npm, ['pack', '--json', '--pack-destination', work], { cwd: jsDir, encoding: 'utf8' });
  packed = JSON.parse(out)[0];
  tarball = join(work, packed.filename ?? packed.name);
  const app = join(work, 'app');
  mkdirSync(app);
  writeFileSync(join(app, 'package.json'), JSON.stringify({ name: 'knots-package-test', private: true }));
  execFileSync(npm, ['install', '--offline', '--no-audit', '--no-fund', '--no-package-lock', tarball],
    { cwd: app, encoding: 'utf8', stdio: ['ignore', 'pipe', 'pipe'] });
  // A module in the install folder, so the bare specifier resolves through its node_modules.
  writeFileSync(join(app, 'entry.mjs'), "export * from '@ricemath/knots';\n");
  installed = { dir: join(app, 'node_modules', '@ricemath', 'knots'), entry: pathToFileURL(join(app, 'entry.mjs')).href };
});

after(() => rmSync(work, { recursive: true }));

test('package.json is public, versioned like the crate, and lists the packaged files', () => {
  assert.equal(pkg.private, undefined);
  const cargo = readFileSync(join(rootDir, 'Cargo.toml'), 'utf8');
  const version = /^\[package\][^[]*?^version\s*=\s*"([^"]+)"/m.exec(cargo);
  assert.ok(version, 'root Cargo.toml has no [package] version');
  assert.equal(pkg.version, version[1]);
  assert.deepEqual([...pkg.files].sort(),
    ['LICENSE-APACHE', 'LICENSE-MIT', 'NOTICE', 'README.md', 'knots.d.ts', 'knots.js', 'knots.wasm']);
});

test('the tarball holds the .wasm file and no file outside the "files" list', () => {
  const paths = packed.files.map((f) => f.path).sort();
  assert.ok(paths.includes('knots.wasm'), `no knots.wasm in ${paths.join(', ')}`);
  const allowed = new Set([...pkg.files, 'package.json']);
  assert.deepEqual(paths.filter((p) => !allowed.has(p)), []);
  assert.deepEqual([...allowed].filter((p) => !paths.includes(p)), []);
});

/** First recorded result row: function number, argument bits, result bits, status, detail. */
function firstFixtureRow() {
  assert.ok(existsSync(fixturePath), `no fixture results at ${fixturePath}`);
  const line = readFileSync(fixturePath, 'utf8').split('\n').find((l) => l.startsWith('R\t'));
  assert.ok(line, 'the fixture results have no R line');
  const [, , fn, , args, results, status, detail] = line.split('\t');
  const words = (/** @type {string} */ field) => (field === '-' ? [] : field.split(','));
  return { fn: Number(fn), args: words(args), want: { status: Number(status), bits: words(results), detail } };
}

/** Calls the module by function number with raw argument bits, as wasm/tests/replay.mjs does. */
function raw(/** @type {any} */ m, /** @type {number} */ id, /** @type {string[]} */ argBits) {
  const abi = m.exports;
  const memory = /** @type {WebAssembly.Memory} */ (abi.memory);
  const ptr = abi.rm_knots_wasm_args(argBits.length);
  assert.ok(ptr, 'the module refused the argument list');
  const input = new DataView(memory.buffer, ptr, argBits.length * 8);
  argBits.forEach((h, i) => input.setBigUint64(8 * i, BigInt(`0x${h}`), true));
  const status = abi.rm_knots_wasm_call(id);
  const len = abi.rm_knots_wasm_result_len();
  const out = new DataView(memory.buffer, abi.rm_knots_wasm_result_ptr(), len * 8);
  const bits = Array.from({ length: len }, (_, i) => out.getBigUint64(8 * i, true).toString(16).padStart(16, '0'));
  let detail = '-';
  if (status !== 0) {
    const bytes = new Uint8Array(memory.buffer, abi.rm_knots_wasm_error_ptr() + 48, 32);
    const end = bytes.indexOf(0);
    detail = new TextDecoder().decode(end < 0 ? bytes : bytes.subarray(0, end)) || '-';
  }
  return { status, bits, detail };
}

test('load() with no argument loads the packaged .wasm and matches a recorded fixture result', async () => {
  const { load } = await import(installed.entry);
  const m = await load();
  const row = firstFixtureRow();
  assert.deepEqual(raw(m, row.fn, row.args), row.want);
});

test('load(bytes) still works on the packaged .wasm and gives the same result', async () => {
  const { load } = await import(installed.entry);
  const m = await load(readFileSync(join(installed.dir, 'knots.wasm')));
  const row = firstFixtureRow();
  assert.deepEqual(raw(m, row.fn, row.args), row.want);
});
