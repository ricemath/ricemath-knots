// Replays the `R` lines of the native example `fixture_results` on the module: same bits or exit 1.
// Usage: node wasm/tests/replay.mjs <module.wasm> <fixture_results.tsv>. Node standard library only.
import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import { load } from '../js/knots.js';

const [wasmPath, tsvPath] = process.argv.slice(2);
if (!wasmPath || !tsvPath) {
  console.error('usage: replay.mjs <module.wasm> <fixture_results.tsv>');
  process.exit(1);
}
const MAX_PRINTED = 20;
const module = await WebAssembly.compile(readFileSync(wasmPath));
const imports = WebAssembly.Module.imports(module);
if (imports.length !== 0) {
  console.error(`wasm replay: the module has imports: ${JSON.stringify(imports)}`);
  process.exit(1);
}
const m = await load(module);
const abi = /** @type {Record<string, (...a: number[]) => number>} */ (/** @type {unknown} */ (m.exports));
const memory = /** @type {WebAssembly.Memory} */ (m.exports.memory);
const decoder = new TextDecoder();

/** @param {number} ptr @param {number} limit */
function text(ptr, limit) {
  const bytes = new Uint8Array(memory.buffer, ptr, limit);
  const end = bytes.indexOf(0);
  return decoder.decode(end < 0 ? bytes : bytes.subarray(0, end));
}
/** @param {string} field */
const words = (field) => (field === '-' ? [] : field.split(','));

/** Calls the module by function number with the raw argument bits; returns the raw answer. */
function raw(/** @type {number} */ id, /** @type {string[]} */ argBits) {
  const ptr = abi.rm_knots_wasm_args(argBits.length);
  if (!ptr) throw new Error('the module refused the argument list');
  const input = new DataView(memory.buffer, ptr, argBits.length * 8);
  argBits.forEach((h, i) => input.setBigUint64(8 * i, BigInt(`0x${h}`), true));
  const status = abi.rm_knots_wasm_call(id);
  const len = abi.rm_knots_wasm_result_len();
  const out = new DataView(memory.buffer, abi.rm_knots_wasm_result_ptr(), len * 8);
  const bits = Array.from({ length: len }, (_, i) => out.getBigUint64(8 * i, true).toString(16).padStart(16, '0'));
  const field = status === 0 ? '' : text(abi.rm_knots_wasm_error_ptr() + 48, 32);
  return { status, bits, detail: field === '' ? '-' : field };
}

const differences = [];
const seen = new Set();
let rows = 0;
let end = -1;
for (const line of readFileSync(tsvPath, 'utf8').split('\n')) {
  if (line === '') continue;
  if (line.startsWith('END ')) { end = Number(line.slice(4)); continue; }
  const [tag, file, fn, name, args, results, status, detail] = line.split('\t');
  if (tag !== 'R' || detail === undefined) {
    differences.push(`bad line: ${line.slice(0, 80)}`);
    continue;
  }
  rows++;
  seen.add(Number(fn));
  const got = raw(Number(fn), words(args));
  const want = { status: Number(status), bits: words(results), detail };
  if (JSON.stringify(got) !== JSON.stringify(want)) {
    differences.push(`${file} ${m.functionNames[Number(fn)]} ${name}: native ${JSON.stringify(want)}, wasm ${JSON.stringify(got)}`);
  }
}
if (end !== rows) differences.push(`the file has ${rows} rows but END says ${end}`);
for (let id = 0; id < m.functionNames.length; id++) {
  if (!seen.has(id)) differences.push(`no row for function ${id} (${m.functionNames[id]})`);
}

// Three named members agree with the generic call.
const hopf = [[1, 4, 2, 3], [3, 2, 4, 1]];
const trefoil = [[4, 2, 5, 1], [2, 6, 3, 5], [6, 4, 1, 3]];
const braid = { strands: 2, letters: [1, 1, 1] };
try {
  assert.deepEqual(m.f64.writhe(trefoil), m.f64.call('writhe', trefoil.flat()));
  assert.deepEqual(m.f64.linkingNumber(hopf, 0, 1), m.f64.call('linking_number', [0, 1, ...hopf.flat()]));
  assert.deepEqual(m.f64.braidsEqual(braid, braid), m.f64.call('braids_equal', [3, 2, 1, 1, 1, 2, 1, 1, 1]));
} catch (e) {
  differences.push(`named member: ${/** @type {Error} */ (e).message.split('\n')[0]}`);
}

if (differences.length > 0) {
  for (const d of differences.slice(0, MAX_PRINTED)) console.error(d);
  console.error(`wasm replay: ${differences.length} differences`);
  process.exit(1);
}
console.log(`wasm replay: ${rows} fixture rows with equal bits`);
