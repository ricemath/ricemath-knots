# @ricemath/knots

This package calculates exact knot and braid invariants: the Jones, Alexander, Conway and HOMFLY-PT polynomials, the Kauffman bracket, Fox colourings and Dehornoy handle reduction.
The input is a planar diagram (PD) code or an Artin braid word.
Every number comes from the packaged `knots.wasm` file.
The JavaScript wrapper only encodes the arguments and decodes the results.

## Install

```sh
npm install @ricemath/knots
```

Use Node 22 or later.
The package is an ES module only. Use `import`.

## Example (Node)

Save this program as `example.mjs`. Then run `node example.mjs`.
The comments show the output.

```js
import { load } from '@ricemath/knots';

// With no argument, load() reads the packaged knots.wasm file.
const m = await load();
// The closure of this braid word is a trefoil.
const pd = m.f64.braidClosure({ strands: 2, letters: [1, 1, 1] }).crossings;
console.log(`writhe: ${m.f64.writhe(pd)}`); // writhe: 3
console.log(`determinant: ${m.f64.knotDeterminant(pd)}`); // determinant: 3
const jones = m.f64.jonesPolynomial(pd);
console.log(`Jones: low=${jones.low} coeffs=${jones.coeffs.join(',')}`); // Jones: low=2 coeffs=1,0,0,0,1,0,-1
```

## Example (browser)

With no argument, `load()` gets `knots.wasm` from the folder that holds `knots.js`.
In a browser, it uses `fetch`.

```js
import { load } from '@ricemath/knots';

const m = await load();
```

A bundler can move `knots.js` away from `knots.wasm`.
Then copy `node_modules/@ricemath/knots/knots.wasm` to a folder that your server publishes.
Get the file and give the bytes to `load`.
Change the path `/assets/knots.wasm` to your path.

```js
import { load } from '@ricemath/knots';

const response = await fetch('/assets/knots.wasm');
const bytes = await response.arrayBuffer();
const m = await load(bytes);
```

`load` also accepts an array-buffer view or a compiled `WebAssembly.Module`:

```js
const compiled = await WebAssembly.compile(bytes);
const m2 = await load(compiled);
```

## Functions

The package exports `load`, `STATUS` and `KnotsError`.
`load(source)` returns a promise for an object with `version`, `exports`, `functionNames` and `f64`.
The file `knots.d.ts` gives the types.

Each function in this table is a member of `m.f64`.
`pd` is an array of crossings `[a, b, c, d]`. The empty array is the unknot.
`a` and `b` are braids `{ strands, letters }`.

| Function | Result |
| --- | --- |
| `call(name, args)` | The result of the module function `name` for a flat list of numbers. |
| `alexanderPolynomial(pd)` | Alexander polynomial of a knot, in `t`. |
| `conwayPolynomial(pd)` | Conway polynomial of a knot, in `z`. |
| `knotDeterminant(pd)` | Determinant of a knot. |
| `arfInvariant(pd)` | Arf invariant of a knot, 0 or 1. |
| `braidClosure(b)` | Diagram of the closure of the braid. |
| `exponentSum(b)` | Sum of the generator signs. |
| `foxColoringCount(pd, p)` | Number of Fox colourings for a prime `p`. |
| `isTricolorable(pd)` | True if the diagram has a nonconstant Fox 3-colouring. |
| `foxColoringCountMod(pd, n)` | Number of Fox colourings for a modulus `n`. |
| `isFoxColorable(pd, n)` | True if the diagram has a nonconstant Fox colouring modulo `n`. |
| `handleReduce(b)` | Handle-reduced braid word. |
| `isTrivialBraid(b)` | True if the braid is the identity. |
| `braidsEqual(a, b)` | True if the two braids are equal in the braid group. |
| `sigmaCompare(a, b)` | Dehornoy order of the two braids: -1, 0 or 1. |
| `burauMatrix(b)` | Unreduced Burau matrix, as an array of rows of polynomials in `t`. |
| `componentCount(pd)` | Number of components. |
| `writhe(pd)` | Sum of the crossing signs. |
| `linkingNumber(pd, i, j)` | Linking number of the components `i` and `j`, counted from 0. |
| `kauffmanBracket(pd)` | Kauffman bracket, in `A`. |
| `jonesPolynomial(pd)` | Jones polynomial, in `s = t^(1/2)`. |
| `allAStateCircles(pd)` | Number of circles of the all-A state. |
| `allBStateCircles(pd)` | Number of circles of the all-B state. |
| `isPlusAdequate(pd)` | True if the diagram is plus-adequate. |
| `isMinusAdequate(pd)` | True if the diagram is minus-adequate. |
| `homflyPolynomial(pd)` | HOMFLY-PT polynomial, in `v` and `z`. |
| `braidIndexLowerBound(pd)` | Lower bound of the braid index. |
| `mirror(pd)` | Mirror image of the diagram. |
| `seifertCircleCount(pd)` | Number of Seifert circles. |
| `isAlternating(pd)` | True if the diagram alternates. |
| `kinkCount(pd)` | Number of Reidemeister I kinks. |
| `removeKinks(pd)` | `{ pd, removed }`: the diagram without kinks, and the removed count. |

## Errors

A failed call throws a `KnotsError`, which extends `Error`. It has these properties:

- `status`: the numeric status.
- `code`: the status name.
- `input`: the name of the input that the module rejects.
- `reason`: the reason text.

| `code` | Kind in `status` | Meaning |
| --- | --- | --- |
| `invalid_input` | `STATUS.INVALID_INPUT` (1) | An input is not valid. |
| `no_value` | `STATUS.NO_VALUE` (2) | An overflow or a capacity limit prevents a result. |
| `unknown_error` | `STATUS.UNKNOWN_ERROR` (5) | An unknown error. |
| `bad_call` | `STATUS.BAD_CALL` (100) | A wrong argument count, an unknown function name, a bad value or a list that is too long. |

For an error from a calculation, `status` is the kind + 256 * (argument position + 1).
For `bad_call`, `status` is 100.
If `load()` cannot fetch the `.wasm` file, it also throws `bad_call`.
A panic in the module throws a `WebAssembly.RuntimeError`, not a `KnotsError`.

```js
import { load, KnotsError } from '@ricemath/knots';

const m = await load();
try {
  m.f64.foxColoringCount([], 4);
} catch (error) {
  if (!(error instanceof KnotsError)) throw error;
  console.log(error.code, error.input, error.reason);
}
```

## Numbers and accuracy

- Every result is an integer, a boolean, or a structure of these. All integer values are exact.
- There is no floating-point tolerance.
- All quantities are dimensionless. There are no physical units.
- Coefficients, determinants and colouring counts are `BigInt`. Other numbers are `number`. Tests return `boolean`.
- There is no `f32` interface. `Math.fround` can lose integer accuracy.
- A polynomial in one variable is `{ low, len, coeffs }`. `low` is the exponent of the first coefficient.
- For the HOMFLY-PT polynomial, the coefficient of `v^i z^j` is `coeffs[i + 32][j + 12]`.
- Returned objects and their arrays are frozen.
- A diagram has at most 64 crossings. A braid word has 2 to 16 strands and at most 64 letters.
- `kauffmanBracket` and `jonesPolynomial` accept at most 24 crossings.
- The Alexander, Conway, determinant, Arf, HOMFLY-PT and braid index functions accept at most 20 crossings.
- One call accepts at most 16777216 numbers.
- Use one module instance in each thread.

## Documentation

See [docs/wasm.md](https://github.com/ricemath/ricemath-knots/blob/HEAD/docs/wasm.md).

## Licence

MIT OR Apache-2.0, at your choice. The package contains LICENSE-MIT, LICENSE-APACHE and NOTICE.
