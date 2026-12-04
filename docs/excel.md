# Excel Office.js add-in

The private package in `excel/` exposes the knot and braid functions in the
`KNOTS` namespace. It uses the WebAssembly module and JavaScript wrapper described
in [wasm.md](wasm.md). No Excel installation is needed for the Node checks.

## Status

Nothing is published: no AppSource submission and no npm release. This document
covers the Office.js chain; the native XLL chain follows separately in `excel-xll/`.
The wrappers, generated metadata, manifest, shared runtime, build, and checked
example are present in this checkout.

## Functions

All arguments and results are dimensionless. Excel numeric cells use double
precision only; there is no single precision mode. The Rust core computes exact
integers with checked arithmetic. Coefficients, determinants and colouring counts
outside `-(2^53 - 1)..2^53 - 1` return decimal digit **text**, preserving every digit.
Do not convert that text to an Excel number when exactness matters.

`pd` is a numeric range with four labels per crossing row, in the core's oriented
PD convention. Labels are integers in `1..2c` for `c` crossings (at most 128), each
occurs twice, and the diagram must be planar with consecutive component labels.
The empty array is the unknot in the Node API; an Excel blank cell is not an empty
array. The per-function crossing limits below still apply.

`b`, `a` are numeric ranges flattened row by row: strand count `2..16` followed by
`0..64` signed, nonzero braid letters with absolute value below the strand count.
Braid closure requires every strand to participate. Equality and order comparison
require equal strand counts. Component indices start at zero.

Every Excel name below is prefixed with `KNOTS.`. The Rust column names the public
core function; the argument order is the Excel order.

| Excel name | Arguments (units and ranges) | Rust function |
| --- | --- | --- |
| `KNOTS.ALEXANDER_POLYNOMIAL` | `pd`: Dimensionless crossing labels, four per row; a knot with 0..20 crossings, labels 1..128. | `alexander_polynomial` |
| `KNOTS.CONWAY_POLYNOMIAL` | `pd`: Dimensionless crossing labels, four per row; a knot with 0..20 crossings, labels 1..128. | `conway_polynomial` |
| `KNOTS.KNOT_DETERMINANT` | `pd`: Dimensionless crossing labels, four per row; a knot with 0..20 crossings, labels 1..128. | `knot_determinant` |
| `KNOTS.ARF_INVARIANT` | `pd`: Dimensionless crossing labels, four per row; a knot with 0..20 crossings, labels 1..128. | `arf_invariant` |
| `KNOTS.BRAID_CLOSURE` | `b`: Dimensionless range read row by row: strands 2..16, then 0..64 signed nonzero letters with absolute value below strands. | `braid_closure` |
| `KNOTS.EXPONENT_SUM` | `b`: Dimensionless range read row by row: strands 2..16, then 0..64 signed nonzero letters with absolute value below strands. | `exponent_sum` |
| `KNOTS.FOX_COLORING_COUNT` | `pd`: Dimensionless crossing labels, four per row; 0..64 crossings, labels 1..128.; `p`: Dimensionless prime in 2..65535. | `fox_coloring_count` |
| `KNOTS.IS_TRICOLORABLE` | `pd`: Dimensionless crossing labels, four per row; 0..64 crossings, labels 1..128. | `is_tricolorable` |
| `KNOTS.FOX_COLORING_COUNT_MOD` | `pd`: Dimensionless crossing labels, four per row; 0..64 crossings, labels 1..128.; `n`: Dimensionless modulus in 2..65535. | `fox_coloring_count_mod` |
| `KNOTS.IS_FOX_COLORABLE` | `pd`: Dimensionless crossing labels, four per row; 0..64 crossings, labels 1..128.; `n`: Dimensionless modulus in 2..65535. | `is_fox_colorable` |
| `KNOTS.HANDLE_REDUCE` | `b`: Dimensionless range read row by row: strands 2..16, then 0..64 signed nonzero letters with absolute value below strands. | `handle_reduce` |
| `KNOTS.IS_TRIVIAL_BRAID` | `b`: Dimensionless range read row by row: strands 2..16, then 0..64 signed nonzero letters with absolute value below strands. | `is_trivial_braid` |
| `KNOTS.BRAIDS_EQUAL` | `a`: Dimensionless range read row by row: strands 2..16, then 0..64 signed nonzero letters with absolute value below strands.; `b`: Dimensionless range read row by row: strands 2..16, then 0..64 signed nonzero letters with absolute value below strands. | `braids_equal` |
| `KNOTS.SIGMA_COMPARE` | `a`: Dimensionless range read row by row: strands 2..16, then 0..64 signed nonzero letters with absolute value below strands.; `b`: Dimensionless range read row by row: strands 2..16, then 0..64 signed nonzero letters with absolute value below strands. | `sigma_compare` |
| `KNOTS.BURAU_MATRIX` | `b`: Dimensionless range read row by row: strands 2..16, then 0..64 signed nonzero letters with absolute value below strands. | `burau_matrix` |
| `KNOTS.COMPONENT_COUNT` | `pd`: Dimensionless crossing labels, four per row; 0..64 crossings, labels 1..128. | `component_count` |
| `KNOTS.WRITHE` | `pd`: Dimensionless crossing labels, four per row; 0..64 crossings, labels 1..128. | `writhe` |
| `KNOTS.LINKING_NUMBER` | `pd`: Dimensionless crossing labels, four per row; 0..64 crossings, labels 1..128.; `i`: Dimensionless zero-based component index, below component count.; `j`: Dimensionless zero-based component index, below component count and different from i. | `linking_number` |
| `KNOTS.KAUFFMAN_BRACKET` | `pd`: Dimensionless crossing labels, four per row; 0..24 crossings, labels 1..128. | `kauffman_bracket` |
| `KNOTS.JONES_POLYNOMIAL` | `pd`: Dimensionless crossing labels, four per row; 0..24 crossings, labels 1..128. | `jones_polynomial` |
| `KNOTS.ALL_A_STATE_CIRCLES` | `pd`: Dimensionless crossing labels, four per row; 0..64 crossings, labels 1..128. | `all_a_state_circles` |
| `KNOTS.ALL_B_STATE_CIRCLES` | `pd`: Dimensionless crossing labels, four per row; 0..64 crossings, labels 1..128. | `all_b_state_circles` |
| `KNOTS.IS_PLUS_ADEQUATE` | `pd`: Dimensionless crossing labels, four per row; 0..64 crossings, labels 1..128. | `is_plus_adequate` |
| `KNOTS.IS_MINUS_ADEQUATE` | `pd`: Dimensionless crossing labels, four per row; 0..64 crossings, labels 1..128. | `is_minus_adequate` |
| `KNOTS.HOMFLY_POLYNOMIAL` | `pd`: Dimensionless crossing labels, four per row; 0..20 crossings, labels 1..128. | `homfly_polynomial` |
| `KNOTS.BRAID_INDEX_LOWER_BOUND` | `pd`: Dimensionless crossing labels, four per row; 0..20 crossings, labels 1..128. | `braid_index_lower_bound` |
| `KNOTS.MIRROR` | `pd`: Dimensionless crossing labels, four per row; 0..64 crossings, labels 1..128. | `mirror` |
| `KNOTS.SEIFERT_CIRCLE_COUNT` | `pd`: Dimensionless crossing labels, four per row; 0..64 crossings, labels 1..128. | `seifert_circle_count` |
| `KNOTS.IS_ALTERNATING` | `pd`: Dimensionless crossing labels, four per row; 0..64 crossings, labels 1..128. | `is_alternating` |
| `KNOTS.KINK_COUNT` | `pd`: Dimensionless crossing labels, four per row; 0..64 crossings, labels 1..128. | `kink_count` |
| `KNOTS.REMOVE_KINKS` | `pd`: Dimensionless crossing labels, four per row; 0..64 crossings, labels 1..128. | `remove_kinks` |

Scalar counts and signs are numbers; predicates return `TRUE` or `FALSE`.
Array results spill horizontally into neighbouring cells:

- Alexander, Conway, Kauffman bracket and Jones: low exponent, coefficient count,
  then coefficients in increasing exponent order, including zero coefficients.
  Variables are `t`, `z`, `A`, and `s = t^(1/2)`, respectively.
- Burau: matrix entries in row order, each encoded as low exponent, coefficient
  count, then coefficients in `t`.
- HOMFLY-PT: all 2048 coefficients, `v` exponents `-32..31`, each with `z` exponents
  `-12..19`, including zeros.
- Braid closure and mirror: crossing count, four labels per crossing in row order,
  then one sign per crossing. This row must be reshaped before use as `pd`.
- Handle reduction: strands, letter count, then letters. It has a 4096-letter work
  limit and refuses results above 64 letters. Remove the count before reusing the
  result as a braid input.
- Remove kinks: the diagram row above followed by the removed count (crossing-free
  circles less one if the output is empty).

An exact result outside the core's arithmetic capacity or polynomial exponent
window reports an error. Laurent polynomials hold at most 128 terms.

## Errors

| Condition | Excel cell |
| --- | --- |
| `InvalidInput` (kind 1): invalid diagram, argument range or unsupported modulus | `#NUM!` |
| `NoValue` (kind 2): knot-only function on a link, work limit or arithmetic overflow | `#NUM!` |
| Other `KnotsError` kinds, including `bad_call` (100) and panic status (4) | `#VALUE!` |

The mapping uses the status kind (status modulo 256), preserving argument-tagged
errors. The hover message is `input: reason`, using the core field and reason,
for example the invalid prime error in the checked output below.
`register.ts` constructs `CustomFunctions.Error` with this message.
`#N/A` is available to the error factory but no current core error maps to it.
Unrelated JavaScript exceptions and WebAssembly traps propagate; they do not gain
an invented core message from the wrapper.

## How it works

`excel/src/functions.html` is the shared runtime page. It loads Office.js and the
compiled `register.js`. On `Office.onReady`, registration fetches the adjacent
`ricemath_knots_wasm.wasm`, calls `load`, supplies the module through `setEngine`,
and associates all 31 IDs with their wrappers. The manifest declares a long-lived
shared runtime and the `KNOTS` namespace.

`excel/generated/functions.json` is generated from the custom-function JSDoc in
`excel/src/`; do not edit it by hand. `node excel/tools/addin.mjs functions-json`
regenerates it, and `functions-json --check` detects stale metadata. The wrappers
validate numeric ranges, call `wasm/js/knots.js`, and convert results into cell
values. The Rust `wasm/` crate supplies the ABI over the exact `ricemath-knots`
core; there is no JavaScript knot algorithm or runtime package dependency.
One module instance shares call buffers; complete a call before the next one.

## Build and sideload

These are **owner steps**, not actions performed by the gate. They need a host
with custom functions and shared runtime support. The URLs in `excel/manifest.xml`
are local sideload placeholders, not a deployed service.

1. Install the WebAssembly target once: `rustup target add wasm32-unknown-unknown`.
2. Build the module and place it at the path consumed by the add-in builder:

   ```sh
   nice -n 10 cargo build --offline --locked -j 2 --release --target wasm32-unknown-unknown -p ricemath-knots-wasm
   mkdir -p target/wasm
   cp target/wasm32-unknown-unknown/release/ricemath_knots_wasm.wasm target/wasm/ricemath_knots_wasm.wasm
   ```

3. Put the host TypeScript compiler on `PATH` (see below), then run:

   ```sh
   node excel/tools/addin.mjs build target/excel/dist
   ```

   The build preserves browser import paths and copies the page, metadata,
   manifest, wrapper and module. A missing module is reported as skipped; it must
   be present for Excel use.
4. Serve **`target/excel/dist`** over HTTPS on **`localhost:3000`**, using an owner
   chosen local server and a certificate trusted by Excel. Keep the directory
   structure: the page is `/excel/src/functions.html`, metadata is
   `/excel/generated/functions.json`, and the module is adjacent to `register.js`.
5. In Excel, use **Insert > Add-ins > Upload My Add-in** and select
   `target/excel/dist/excel/manifest.xml`. Allow the runtime to load before using
   the formulas. Host versions can present the upload entry differently.
6. As an owner check with network access and the validator installed, run
   `office-addin-manifest validate target/excel/dist/excel/manifest.xml`.
   The gate checks local XML structure and resources only; it does not run this
   online check, serve HTTPS, trust certificates, sideload or publish anything.

## Lint and tests

Host tools are installed outside the repository, without changing runtime
dependencies. The owner can install them with:

```sh
npm install --prefix ~/.local/share/ricemath-js-tools typescript eslint typescript-eslint prettier @types/node
export PATH="$HOME/.local/share/ricemath-js-tools/node_modules/.bin:$PATH"
```

Run `nice -n 10 tools/gate.sh` from the checkout. Its Excel steps check:

- Generated `functions.json` against JSDoc.
- `tsc --strict --noEmit` for the wrappers and Node tests (which import the example).
- TypeScript ESLint strict and stylistic rules, lint exception syntax, and
  `prettier --check excel`.
- Local manifest structure, namespace, version and build resource paths.
- Every `excel/tests/*.test.ts` under Node over the built module, including native
  fixture replay and this document's example, source and function coverage.
- The add-in build into `target/excel/dist`.

Unavailable host tools or the WebAssembly target produce explicit skips. The gate
never runs `npm install`. Tests use `node:test`, await every test and type their
callbacks; new tests must take under one minute. The lint exception syntax is
`// eslint-disable-next-line <rule> -- <reason>` on the smallest affected line.

To run only the document checks after building the module:

```sh
RICEMATH_KNOTS_WASM="$PWD/target/wasm/ricemath_knots_wasm.wasm" node --experimental-strip-types --test excel/tests/docs.test.ts
```

## Example

Run with Node 22 and a built module as the first argument:

```sh
node --experimental-strip-types excel/examples/example.ts target/wasm/ricemath_knots_wasm.wasm
```

The example constructs a diagram from the braid supplied in the source, then
prints its labels for cells `A1:D3`. Paste those labels into Excel before using
the formulas. The Jones result spills as its encoded coefficient row, not as an
evaluation at a chosen variable. Numbers are formatted to 12 significant digits;
wide integer text remains exact. Commas in formulas assume an English locale.
The final diagnostic deliberately calls an unknown module function through the
same error mapper to show `#VALUE!`; it is not an additional worksheet function.

<!-- expected output of excel/examples/example.ts -->

```text
A1:D3 (crossing labels):
4  2  5  1
2  6  3  5
6  4  1  3
Formula | Cell(s)
=KNOTS.EXPONENT_SUM({2,1,1,1}) | 3
=KNOTS.KNOT_DETERMINANT(A1:D3) | 3
=KNOTS.JONES_POLYNOMIAL(A1:D3) | 2  7  1  0  0  0  1  0  -1
=KNOTS.FOX_COLORING_COUNT(A1:D3,3) | 9
=KNOTS.SEIFERT_CIRCLE_COUNT(A1:D3) | 2
=KNOTS.FOX_COLORING_COUNT(A1:D3,4) | #NUM!: p: must be a prime below 2^16
bad_call (diagnostic) | #VALUE!: : unknown function
```

```ts
import { readFileSync } from "node:fs";
import { load } from "../../wasm/js/knots.js";
import { call, setEngine } from "../src/engine.ts";
import {
  exponent_sum,
  fox_coloring_count,
  jones_polynomial,
  knot_determinant,
  seifert_circle_count,
} from "../src/functions.ts";

const path = process.argv[2];
if (!path)
  throw new Error("Usage: node --experimental-strip-types excel/examples/example.ts module.wasm");
const knots = await load(readFileSync(path));
setEngine(knots);
const pd = knots.f64
  .braidClosure({ strands: 2, letters: [1, 1, 1] })
  .crossings.map((row): number[] => [...row]);

function cell(value: number | string | boolean): string {
  if (typeof value === "number") return String(Number(value.toPrecision(12)));
  if (typeof value === "boolean") return value ? "TRUE" : "FALSE";
  return value;
}
function row(formula: string, evaluate: () => unknown): void {
  try {
    const value = evaluate();
    const cells = (Array.isArray(value) ? value.flat() : [value]) as (number | string | boolean)[];
    console.log(`${formula} | ${cells.map(cell).join("  ")}`);
  } catch (error: unknown) {
    if (!(error instanceof Error)) throw error;
    console.log(`${formula} | ${error.message}`);
  }
}
console.log("A1:D3 (crossing labels):");
for (const crossing of pd) console.log(crossing.map(cell).join("  "));
console.log("Formula | Cell(s)");
row("=KNOTS.EXPONENT_SUM({2,1,1,1})", (): number => exponent_sum([[2, 1, 1, 1]]));
row("=KNOTS.KNOT_DETERMINANT(A1:D3)", (): number | string => knot_determinant(pd));
row("=KNOTS.JONES_POLYNOMIAL(A1:D3)", (): (number | string)[][] => jones_polynomial(pd));
row("=KNOTS.FOX_COLORING_COUNT(A1:D3,3)", (): number | string => fox_coloring_count(pd, 3));
row("=KNOTS.SEIFERT_CIRCLE_COUNT(A1:D3)", (): number => seifert_circle_count(pd));
row("=KNOTS.FOX_COLORING_COUNT(A1:D3,4)", (): number | string => fox_coloring_count(pd, 4));
// Exercise the same error mapping for an unsupported module call, without Excel.
row("bad_call (diagnostic)", (): unknown => call((): unknown => knots.f64.call("unknown", [])));
```
