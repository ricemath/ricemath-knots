// Replays the `R` lines of the native example `fixture_results` on the module: same bits or exit 1.
// Then replays every row of tests/sverif/generated/fresh_points.tsv: same exact integers or exit 1.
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

// Fresh points: every row of tests/sverif/generated/fresh_points.tsv (generator values) for each
// function the module exports. Diagram inputs are the module's own braid closure, as in capi/tests/replay.rs.
const FRESH_FUNCTIONS = 31;
const freshText = readFileSync(new URL('../../tests/sverif/generated/fresh_points.tsv', import.meta.url), 'utf8');
const freshLines = freshText.split('\n').filter((l) => l !== '' && !l.startsWith('#'));
const freshColumns = (freshLines.shift() ?? '').split('\t');
/** @param {string} text */
const freshWord = (text) => {
  const [strands, letters] = text.split(':');
  return { strands: Number(strands), letters: (letters ?? '').split(',').filter((x) => x !== '').map(Number) };
};
/** @param {any} p Laurent polynomial of the module: low, coefficients. */
const freshLaurent = (p) => (p.coeffs.length === 0 ? [] : [BigInt(p.low), ...p.coeffs.map(BigInt)]);
/** @param {any} d Diagram of the module: crossings and signs. */
const freshPd = (d) => [BigInt(d.count), ...d.crossings.flatMap((/** @type {number[]} */ c, /** @type {number} */ i) =>
  [...c, d.signs[i]].map(BigInt))];
/** @param {any} p Poly2 of the module as the 64 x 32 box; gives v low, z low, v span, z span, then the box. */
const freshPoly2 = (p) => {
  /** @type {[number, number][]} */
  const cells = [];
  for (let v = -32; v < 32; v++) for (let z = -12; z < 20; z++) if (p.coeffs[v + 32][z + 12] !== 0n) cells.push([v, z]);
  if (cells.length === 0) return [];
  const vs = cells.map((c) => c[0]), zs = cells.map((c) => c[1]);
  const vl = Math.min(...vs), vh = Math.max(...vs), zl = Math.min(...zs), zh = Math.max(...zs);
  const out = [vl, zl, vh - vl + 1, zh - zl + 1].map(BigInt);
  for (let v = vl; v <= vh; v++) for (let z = zl; z <= zh; z++) out.push(BigInt(p.coeffs[v + 32][z + 12]));
  return out;
};
/** @param {string} name @param {any} value @param {number} strands */
function freshValue(name, value, strands) {
  switch (name) {
    case 'alexander_polynomial': case 'conway_polynomial': case 'kauffman_bracket': case 'jones_polynomial':
      return freshLaurent(value);
    case 'braid_closure': case 'mirror': return freshPd(value);
    case 'remove_kinks': return [...freshPd(value.pd), BigInt(value.removed)];
    case 'handle_reduce': return [BigInt(value.strands), ...value.letters.map(BigInt)];
    case 'homfly_polynomial': return freshPoly2(value);
    case 'burau_matrix': return [BigInt(strands), ...value.flat().flatMap((/** @type {any} */ e) =>
      [BigInt(e.coeffs.length), ...freshLaurent(e)])];
    default: return [typeof value === 'boolean' ? BigInt(Number(value)) : BigInt(value)];
  }
}
const BRAID_INPUT = new Set(['braid_closure', 'exponent_sum', 'handle_reduce', 'is_trivial_braid', 'burau_matrix']);
/** @type {Map<string, number>} */
const freshSeen = new Map();
for (const line of freshLines) {
  const fields = line.split('\t');
  /** @type {Record<string, string>} */
  const row = Object.fromEntries(freshColumns.map((c, i) => [c, fields[i] ?? '']));
  const name = row.function ?? '';
  if (!m.functionNames.includes(name)) continue;
  freshSeen.set(name, (freshSeen.get(name) ?? 0) + 1);
  const braids = (row.braid ?? '').split('|').map(freshWord);
  const ints = row.ints === '-' ? [] : (row.ints ?? '').split(';').map(Number);
  const want = row.o === '-' ? [] : (row.o ?? '').split(';').map(BigInt);
  const b0 = /** @type {{strands: number, letters: number[]}} */ (braids[0]);
  try {
    /** @type {number[]} */
    let args;
    if (name === 'braids_equal' || name === 'sigma_compare') {
      const b1 = /** @type {{strands: number, letters: number[]}} */ (braids[1]);
      args = [b0.letters.length, b0.strands, ...b0.letters, b1.strands, ...b1.letters];
    } else if (BRAID_INPUT.has(name)) {
      args = [b0.strands, ...b0.letters];
    } else {
      const closure = /** @type {any} */ (m.f64.call('braid_closure', [b0.strands, ...b0.letters]));
      args = [...ints, ...closure.crossings.flat()];
    }
    const got = freshValue(name, m.f64.call(name, args), b0.strands);
    if (got.join(';') !== want.join(';')) {
      differences.push(`fresh ${name} ${row.braid}: generator ${want.join(';')}, wasm ${got.join(';')}`);
    }
  } catch (e) {
    differences.push(`fresh ${name} ${row.braid}: ${/** @type {Error} */ (e).message.split('\n')[0]}`);
  }
}
if (freshSeen.size !== FRESH_FUNCTIONS) differences.push(`fresh points: ${freshSeen.size} functions, not ${FRESH_FUNCTIONS}`);
for (const name of ['arf_invariant', 'fox_coloring_count_mod']) {
  if (!freshSeen.has(name)) differences.push(`fresh points: no row of ${name}`);
}
const freshRows = [...freshSeen.values()].reduce((a, b) => a + b, 0);

if (differences.length > 0) {
  for (const d of differences.slice(0, MAX_PRINTED)) console.error(d);
  console.error(`wasm replay: ${differences.length} differences`);
  process.exit(1);
}
console.log(`wasm replay: ${rows} fixture rows with equal bits; ${freshRows} fresh rows of ${freshSeen.size} functions equal to the generator`);
