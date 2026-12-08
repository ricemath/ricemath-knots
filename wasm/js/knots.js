/** C error kinds; a core status also encodes its argument position. */
export const STATUS = Object.freeze({ OK: 0, INVALID_INPUT: 1, NO_VALUE: 2,
  NULL_POINTER: 3, PANIC: 4, UNKNOWN_ERROR: 5, BAD_CALL: 100 });

/** An error reported by the module or by name lookup. */
export class KnotsError extends Error {
  /** @param {number} status @param {string} code @param {string} input @param {string} reason */
  constructor(status, code, input, reason) {
    super(`${code}${input ? ` (${input})` : ''}${reason ? `: ${reason}` : ''}`);
    this.name = 'KnotsError';
    this.status = status;
    this.code = code;
    this.input = input;
    this.reason = reason;
  }
}

/** @typedef {ReadonlyArray<ReadonlyArray<number>>} DiagramInput */
/** @typedef {{strands: number, letters: ReadonlyArray<number>}} BraidInput */
/** @typedef {{low: number, len: number, coeffs: ReadonlyArray<bigint>}} Laurent */
/** @typedef {{count: number, crossings: DiagramInput, signs: ReadonlyArray<number>}} Diagram */
/** @typedef {{coeffs: ReadonlyArray<ReadonlyArray<bigint>>}} Poly2 */
/** @typedef {number | boolean | bigint | Laurent | Diagram | Poly2 | BraidInput |
 * ReadonlyArray<ReadonlyArray<Laurent>> | {pd: Diagram, removed: number}} Result */
/** @typedef {number | DiagramInput | BraidInput} Argument */

// Member, module function name, public argument names, result encoding.
/** @type {ReadonlyArray<readonly [string, string, ReadonlyArray<string>, string]>} */
const members = [
  ['alexanderPolynomial', 'alexander_polynomial', ['pd'], 'laurent'],
  ['conwayPolynomial', 'conway_polynomial', ['pd'], 'laurent'],
  ['knotDeterminant', 'knot_determinant', ['pd'], 'uint'],
  ['arfInvariant', 'arf_invariant', ['pd'], 'number'],
  ['braidClosure', 'braid_closure', ['b'], 'pd'],
  ['exponentSum', 'exponent_sum', ['b'], 'number'],
  ['foxColoringCount', 'fox_coloring_count', ['pd', 'p'], 'wide'],
  ['isTricolorable', 'is_tricolorable', ['pd'], 'bool'],
  ['foxColoringCountMod', 'fox_coloring_count_mod', ['pd', 'n'], 'wide'],
  ['isFoxColorable', 'is_fox_colorable', ['pd', 'n'], 'bool'],
  ['handleReduce', 'handle_reduce', ['b'], 'braid'],
  ['isTrivialBraid', 'is_trivial_braid', ['b'], 'bool'],
  ['braidsEqual', 'braids_equal', ['a', 'b'], 'bool'],
  ['sigmaCompare', 'sigma_compare', ['a', 'b'], 'number'],
  ['burauMatrix', 'burau_matrix', ['b'], 'matrix'],
  ['componentCount', 'component_count', ['pd'], 'number'],
  ['writhe', 'writhe', ['pd'], 'number'],
  ['linkingNumber', 'linking_number', ['pd', 'i', 'j'], 'number'],
  ['kauffmanBracket', 'kauffman_bracket', ['pd'], 'laurent'],
  ['jonesPolynomial', 'jones_polynomial', ['pd'], 'laurent'],
  ['allAStateCircles', 'all_a_state_circles', ['pd'], 'number'],
  ['allBStateCircles', 'all_b_state_circles', ['pd'], 'number'],
  ['isPlusAdequate', 'is_plus_adequate', ['pd'], 'bool'],
  ['isMinusAdequate', 'is_minus_adequate', ['pd'], 'bool'],
  ['homflyPolynomial', 'homfly_polynomial', ['pd'], 'poly2'],
  ['braidIndexLowerBound', 'braid_index_lower_bound', ['pd'], 'number'],
  ['mirror', 'mirror', ['pd'], 'pd'],
  ['seifertCircleCount', 'seifert_circle_count', ['pd'], 'number'],
  ['isAlternating', 'is_alternating', ['pd'], 'bool'],
  ['kinkCount', 'kink_count', ['pd'], 'number'],
  ['removeKinks', 'remove_kinks', ['pd'], 'removed'],
];

/** @param {ReadonlyArray<string>} names @param {ReadonlyArray<Argument>} args */
function encode(names, args) {
  if (names.length !== args.length) throw new KnotsError(100, 'bad_call', '', 'wrong argument count');
  /** @type {number[]} */
  const values = [];
  /** @param {Argument} value */
  const braid = (value) => {
    const b = /** @type {BraidInput} */ (value);
    values.push(b.strands, ...b.letters);
  };
  if (names[0] === 'a') {
    values.push(/** @type {BraidInput} */ (args[0]).letters.length);
    braid(args[0]); braid(args[1]);
  } else if (names[0] === 'b') braid(args[0]);
  else {
    for (let i = 1; i < args.length; i++) values.push(/** @type {number} */ (args[i]));
    for (const row of /** @type {DiagramInput} */ (args[0])) values.push(...row);
  }
  return values;
}

/** File name of the module packaged next to this file (wasm/build-npm.sh copies it here). */
const PACKAGED_WASM = 'knots.wasm';

/** Read the packaged module: node:fs in Node, fetch in a browser.
 * @returns {Promise<ArrayBuffer | ArrayBufferView>}
 */
async function packagedBytes() {
  const url = new URL(PACKAGED_WASM, import.meta.url);
  if (url.protocol === 'file:') {
    // The specifiers are variables so a browser bundler and the type check (no Node types) skip them.
    const fsName = 'node:fs/promises';
    const urlName = 'node:url';
    /** @type {[{readFile: (path: string) => Promise<Uint8Array>}, {fileURLToPath: (url: URL) => string}]} */
    const [{ readFile }, { fileURLToPath }] = await Promise.all([import(fsName), import(urlName)]);
    return readFile(fileURLToPath(url));
  }
  const response = await fetch(url);
  if (!response.ok) throw new KnotsError(100, 'bad_call', url.href, `fetch status ${response.status}`);
  return response.arrayBuffer();
}

/** Load bytes or a compiled module; supplies no imports. With no argument, load the packaged
 * knots.wasm next to this file.
 * @param {ArrayBuffer | ArrayBufferView | WebAssembly.Module} [source]
 */
export async function load(source) {
  if (source === undefined) source = await packagedBytes();
  const module = source instanceof WebAssembly.Module ? source : await WebAssembly.compile(
    // compile validates the buffer, including rejecting shared backing memory.
    /** @type {BufferSource} */ (source instanceof ArrayBuffer ? source : new Uint8Array(source.buffer, source.byteOffset, source.byteLength)));
  const instance = await WebAssembly.instantiate(module, {});
  // Only the documented function exports are called through this record.
  const abi = /** @type {Record<string, (...args: number[]) => number>} */ (/** @type {unknown} */ (instance.exports));
  const memory = /** @type {WebAssembly.Memory} */ (instance.exports.memory);
  const decoder = new TextDecoder();
  /** @param {number} ptr @param {number} [limit] */
  const text = (ptr, limit = memory.buffer.byteLength - ptr) => {
    const bytes = new Uint8Array(memory.buffer, ptr, limit);
    const end = bytes.indexOf(0);
    return decoder.decode(end < 0 ? bytes : bytes.subarray(0, end));
  };
  const count = abi.rm_knots_wasm_function_count();
  const functionNames = Object.freeze(Array.from({length: count}, (_, i) => {
    const ptr = abi.rm_knots_wasm_function_name(i);
    return text(ptr);
  }));
  const versionPtr = abi.rm_knots_wasm_version();
  const version = text(versionPtr);
  /** @param {string} name @param {ReadonlyArray<number>} args @returns {Result} */
  const call = (name, args) => {
    const id = functionNames.indexOf(name);
    if (id < 0) throw new KnotsError(100, 'bad_call', '', 'unknown function');
    const ptr = abi.rm_knots_wasm_args(args.length);
    if (!ptr) throw new KnotsError(100, 'bad_call', '', 'too many values');
    new Float64Array(memory.buffer, ptr, args.length).set(args);
    const status = abi.rm_knots_wasm_call(id);
    if (status !== 0) {
      const detail = abi.rm_knots_wasm_error_ptr();
      const input = text(detail + 48, 32), reason = text(detail + 80, 128);
      const codePtr = abi.rm_knots_wasm_status_name(status);
      throw new KnotsError(status, text(codePtr), input, reason);
    }
    const resultPtr = abi.rm_knots_wasm_result_ptr();
    const len = abi.rm_knots_wasm_result_len();
    const view = new DataView(memory.buffer, resultPtr, len * 8);
    let pos = 0;
    const number = () => view.getFloat64(8 * pos++, true);
    const signed = () => view.getBigInt64(8 * pos++, true);
    const unsigned = () => view.getBigUint64(8 * pos++, true);
    const laurent = () => {
      const low = number(), len = number();
      return Object.freeze({low, len, coeffs: Object.freeze(Array.from({length: len}, signed))});
    };
    const diagram = () => {
      const count = number();
      const crossings = Object.freeze(Array.from({length: count}, () =>
        Object.freeze(Array.from({length: 4}, number))));
      return Object.freeze({count, crossings, signs: Object.freeze(Array.from({length: count}, number))});
    };
    switch (members.find(row => row[1] === name)?.[3]) {
      case 'laurent': return laurent();
      case 'uint': return unsigned();
      case 'wide': { const low = unsigned(); return low | (unsigned() << 64n); }
      case 'bool': return number() !== 0;
      case 'pd': return diagram();
      case 'removed': { const pd = diagram(); return Object.freeze({pd, removed: number()}); }
      case 'braid': {
        const strands = number(), len = number();
        return Object.freeze({strands, len, letters: Object.freeze(Array.from({length: len}, number))});
      }
      case 'matrix': return Object.freeze(Array.from({length: args[0]}, () =>
        Object.freeze(Array.from({length: args[0]}, laurent))));
      case 'poly2': {
        const terms = number();
        const coeffs = Array.from({length: 64}, () => Array.from({length: 32}, () => 0n));
        for (let i = 0; i < terms; i++) { const v = number(), z = number(); coeffs[v + 32][z + 12] = signed(); }
        return Object.freeze({coeffs: Object.freeze(coeffs.map(row => Object.freeze(row)))});
      }
      default: return number();
    }
  };
  /** @type {Record<string, unknown> & {call: typeof call}} */
  const f64 = {call};
  for (const [member, name, names] of members) {
    f64[member] = /** @param {...Argument} args */ (...args) => call(name, encode(names, args));
  }
  return Object.freeze({version, exports: instance.exports, functionNames, f64: Object.freeze(f64)});
}
