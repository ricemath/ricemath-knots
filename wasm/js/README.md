# @ricemath/knots, for JavaScript and TypeScript

**Languages:** [Rust](https://github.com/ricemath/ricemath-knots/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-knots/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-knots/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-knots/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-knots/blob/main/docs/c-api.md) | [R (under construction)](https://github.com/ricemath/ricemath-knots/blob/main/docs/pages/under-construction.md#r) | [Perl](https://github.com/ricemath/ricemath-knots/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-knots/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-knots/blob/main/docs/ada.md) | [Kotlin (under construction)](https://github.com/ricemath/ricemath-knots/blob/main/docs/pages/under-construction.md#kotlin) | [Fortran](https://github.com/ricemath/ricemath-knots/blob/main/fortran/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-knots/blob/main/docs/matlab.md) | [C# and .NET (under construction)](https://github.com/ricemath/ricemath-knots/blob/main/docs/pages/under-construction.md#csharp) | [Excel](https://github.com/ricemath/ricemath-knots/blob/main/docs/excel.md) | [PHP (under construction)](https://github.com/ricemath/ricemath-knots/blob/main/docs/pages/under-construction.md#php) | [Swift (under construction)](https://github.com/ricemath/ricemath-knots/blob/main/docs/pages/under-construction.md#swift) | [Visual Basic (under construction)](https://github.com/ricemath/ricemath-knots/blob/main/docs/pages/under-construction.md#vb)

## In plain words

This library tells you facts about [knots](https://en.wikipedia.org/wiki/Knot_theory) and [braids](https://en.wikipedia.org/wiki/Braid_group). You give it a flat drawing of a knot as a list of crossings, and it gives back exact whole numbers and [polynomials](https://en.wikipedia.org/wiki/Polynomial) that tell one knot from another.

**What you can do with it:**

- Count the separate loops of a drawing and its twist: [component_count](#component_count), [writhe](#writhe) and [linking_number](#linking_number).
- Turn a braid into the drawing of its closed loop with [braid_closure](#braid_closure), then ask the questions below about it.
- Tell two knots apart with a knot [invariant](https://en.wikipedia.org/wiki/Knot_invariant): [alexander_polynomial](#alexander_polynomial), [jones_polynomial](#jones_polynomial), [homfly_polynomial](#homfly_polynomial) or [knot_determinant](#knot_determinant).
- Prove that a loop is really knotted, with the colouring tests [is_tricolorable](#is_tricolorable) and [fox_coloring_count](#fox_coloring_count).
- Check if two <abbr title="A list of numbers. Each number says which two neighbouring strands cross, and in which way.">braid words</abbr> give the same braid, and sort braids: [braids_equal](#braids_equal), [handle_reduce](#handle_reduce) and [sigma_compare](#sigma_compare).
- Make a drawing simpler or flip it: [remove_kinks](#remove_kinks) and [mirror](#mirror).
- Find the least number of strands that a braid for the knot needs: [braid_index_lower_bound](#braid_index_lower_bound).

**Who uses it:**

- Students and researchers in [knot theory](https://en.wikipedia.org/wiki/Knot_theory) who want exact numbers to check a calculation or a conjecture.
- Scientists who study [knotted molecules](https://en.wikipedia.org/wiki/Molecular_knot), such as loops of DNA: they describe a loop by its drawing and test if it is knotted.
- Software authors who need a small, exact knot tool for a program. The library has no dependency, makes no memory allocation and works without the Rust standard library.
- Teachers who want a worked trefoil, figure-eight or Hopf link example with true numbers.

**Main topics:**

- [Knot theory](https://en.wikipedia.org/wiki/Knot_theory): the study of closed loops of string in space, and of how to tell two loops apart.
- [Links](https://en.wikipedia.org/wiki/Link_%28knot_theory%29): several loops that may be tangled together. The Hopf link is the simplest.
- [Knot invariants](https://en.wikipedia.org/wiki/Knot_invariant): numbers or formulas that stay the same when you move the string without a cut.
- [Alexander polynomial](https://en.wikipedia.org/wiki/Alexander_polynomial) and Conway polynomial: the oldest knot polynomial, and the same formula in another letter.
- [Jones polynomial](https://en.wikipedia.org/wiki/Jones_polynomial) and [Kauffman bracket](https://en.wikipedia.org/wiki/Bracket_polynomial): a polynomial from a sum over all ways to cut each crossing.
- [HOMFLY-PT polynomial](https://en.wikipedia.org/wiki/HOMFLY_polynomial): a polynomial in two letters that holds more than the two above.
- [Braid groups](https://en.wikipedia.org/wiki/Braid_group): strands that go up and cross, with the [Dehornoy order](https://en.wikipedia.org/wiki/Dehornoy_order) and the [Burau representation](https://en.wikipedia.org/wiki/Burau_representation).
- [Fox colourings](https://en.wikipedia.org/wiki/Fox_n-coloring): numbers on the arcs of a drawing that obey one rule at each crossing.
- [Seifert circles](https://en.wikipedia.org/wiki/Seifert_surface) and the [writhe](https://en.wikipedia.org/wiki/Writhe): what you read from the direction and the signs of the crossings.
- [Reidemeister moves](https://en.wikipedia.org/wiki/Reidemeister_move) and [alternating knots](https://en.wikipedia.org/wiki/Alternating_knot): the moves that change a drawing and not the knot, and the knots with an over-under-over-under drawing.

**A small example.** The list of crossings `[[4, 2, 5, 1], [2, 6, 3, 5], [6, 4, 1, 3]]` is a drawing of a trefoil (the simplest knot, with three crossings). For this drawing the library gives:

- `writhe`: 3.
- `knot_determinant`: 3.
- `alexander_polynomial`: `t^-1 - 1 + t`, stored as the coefficients 1, -1, 1.

The plain loop (the unknot) has Alexander polynomial 1. So this loop is knotted.

## Install

```sh
npm install @ricemath/knots
```

- Version 0.1.1 is on npm.
- Use Node 22 or later, or a browser that has WebAssembly and `fetch`. Any operating system works. The library is one `.wasm` file.
- The package is an ES module only. Use `import`.
- The package has its own TypeScript types (`knots.d.ts`).

```js
import { load, KnotsError, STATUS } from '@ricemath/knots';
```

## Quick start

Save this program as `example.mjs`. Then run `node example.mjs`. The text block shows the output.

```js
import { load } from '@ricemath/knots';

// With no argument, load() reads the packaged knots.wasm file.
const m = await load();
// The closure of this braid word is a trefoil.
const pd = m.f64.braidClosure({ strands: 2, letters: [1, 1, 1] }).crossings;
console.log(`writhe: ${m.f64.writhe(pd)}`);
console.log(`determinant: ${m.f64.knotDeterminant(pd)}`);
const jones = m.f64.jonesPolynomial(pd);
console.log(`Jones: low=${jones.low} coeffs=${jones.coeffs.join(',')}`);
```

```text
writhe: 3
determinant: 3
Jones: low=2 coeffs=1,0,0,0,1,0,-1
```

This program shows an error. The number 4 is not a prime, so the call fails.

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

```text
invalid_input p must be a prime below 2^16
```

### In a browser

With no argument, `load()` gets `knots.wasm` from the folder that holds `knots.js`.
In a browser, it uses `fetch`.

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

Each function in this table is a member of `m.f64`. Each name links to its section.
`pd` is an array of crossings `[a, b, c, d]`. The empty array is the unknot.
`a` and `b` are braids `{ strands, letters }`.

| Function | Result |
| --- | --- |
| `call(name, args)` | The result of the module function `name` for a flat list of numbers. |
| [`alexanderPolynomial(pd)`](#alexanderpolynomial) | Alexander polynomial of a knot, in `t`. |
| [`conwayPolynomial(pd)`](#conwaypolynomial) | Conway polynomial of a knot, in `z`. |
| [`knotDeterminant(pd)`](#knotdeterminant) | Determinant of a knot. |
| [`arfInvariant(pd)`](#arfinvariant) | Arf invariant of a knot, 0 or 1. |
| [`braidClosure(b)`](#braidclosure) | Diagram of the closure of the braid. |
| [`exponentSum(b)`](#exponentsum) | Sum of the generator signs. |
| [`foxColoringCount(pd, p)`](#foxcoloringcount) | Number of Fox colourings for a prime `p`. |
| [`isTricolorable(pd)`](#istricolorable) | True if the diagram has a nonconstant Fox 3-colouring. |
| [`foxColoringCountMod(pd, n)`](#foxcoloringcountmod) | Number of Fox colourings for a modulus `n`. |
| [`isFoxColorable(pd, n)`](#isfoxcolorable) | True if the diagram has a nonconstant Fox colouring modulo `n`. |
| [`handleReduce(b)`](#handlereduce) | Handle-reduced braid word. |
| [`isTrivialBraid(b)`](#istrivialbraid) | True if the braid is the identity. |
| [`braidsEqual(a, b)`](#braidsequal) | True if the two braids are equal in the braid group. |
| [`sigmaCompare(a, b)`](#sigmacompare) | Dehornoy order of the two braids: -1, 0 or 1. |
| [`burauMatrix(b)`](#buraumatrix) | Unreduced Burau matrix, as an array of rows of polynomials in `t`. |
| [`componentCount(pd)`](#componentcount) | Number of components. |
| [`writhe(pd)`](#writhe) | Sum of the crossing signs. |
| [`linkingNumber(pd, i, j)`](#linkingnumber) | Linking number of the components `i` and `j`, counted from 0. |
| [`kauffmanBracket(pd)`](#kauffmanbracket) | Kauffman bracket, in `A`. |
| [`jonesPolynomial(pd)`](#jonespolynomial) | Jones polynomial, in `s = t^(1/2)`. |
| [`allAStateCircles(pd)`](#allastatecircles) | Number of circles of the all-A state. |
| [`allBStateCircles(pd)`](#allbstatecircles) | Number of circles of the all-B state. |
| [`isPlusAdequate(pd)`](#isplusadequate) | True if the diagram is plus-adequate. |
| [`isMinusAdequate(pd)`](#isminusadequate) | True if the diagram is minus-adequate. |
| [`homflyPolynomial(pd)`](#homflypolynomial) | HOMFLY-PT polynomial, in `v` and `z`. |
| [`braidIndexLowerBound(pd)`](#braidindexlowerbound) | Lower bound of the braid index. |
| [`mirror(pd)`](#mirror) | Mirror image of the diagram. |
| [`seifertCircleCount(pd)`](#seifertcirclecount) | Number of Seifert circles. |
| [`isAlternating(pd)`](#isalternating) | True if the diagram alternates. |
| [`kinkCount(pd)`](#kinkcount) | Number of Reidemeister I kinks. |
| [`removeKinks(pd)`](#removekinks) | `{ pd, removed }`: the diagram without kinks, and the removed count. |

Each example in the sections below is a whole program. It prints its result. The text block after it shows the printed result.

### `alexanderPolynomial`

**In plain words:** Gives you the Alexander polynomial, a formula that is the same for the same knot. You need it to tell two knots apart.

- **Call:** `m.f64.alexanderPolynomial(pd)`. The TypeScript type is `Functions.alexanderPolynomial` in `knots.d.ts`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `pd` | `DiagramInput` | none | The crossings of the diagram, each `[a, b, c, d]`. The empty array is the unknot. | A knot (one component). 0 to 20 crossings. Each label from 1 to 2 times the crossing count occurs twice. |

- **Result:** `Laurent`. A Laurent polynomial in `t`. The unknot gives 1. The type is an object `{ low, len, coeffs }`: `low` (`number`) is the exponent of the first term, `len` (`number`) is the count of terms, `coeffs` (`bigint[]`) are the coefficients. `coeffs[k]` is the coefficient of the power `low + k`. There is no unit: all values are dimensionless.
- **Errors:** It throws a `KnotsError` with the code `invalid_input` when an input breaks a rule in the table above. Correct the input. It throws a `KnotsError` with the code `no_value` when this happens: The diagram is a link. It has more than 20 crossings. A number is too large for its type. Use a smaller input.
- **Example:**

```js
import { load } from '@ricemath/knots';

const m = await load();
const pd = m.f64.braidClosure({ strands: 2, letters: [1, 1, 1] }).crossings;
const r = m.f64.alexanderPolynomial(pd);
console.log(`low=${r.low} len=${r.len} coeffs=${r.coeffs.join(',')}`);
```

```text
low=-1 len=3 coeffs=1,-1,1
```

- **Method:** It builds the Alexander matrix, removes one row and one column, and takes the determinant exactly.

### `conwayPolynomial`

**In plain words:** Gives you the Conway polynomial, the same knot formula in another letter. You need it when you want small whole numbers in front of the powers of `z`.

- **Call:** `m.f64.conwayPolynomial(pd)`. The TypeScript type is `Functions.conwayPolynomial` in `knots.d.ts`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `pd` | `DiagramInput` | none | The crossings of the diagram, each `[a, b, c, d]`. The empty array is the unknot. | A knot (one component). 0 to 20 crossings. Each label from 1 to 2 times the crossing count occurs twice. |

- **Result:** `Laurent`. A polynomial in `z`. The unknot gives 1. The type is an object `{ low, len, coeffs }`: `low` (`number`) is the exponent of the first term, `len` (`number`) is the count of terms, `coeffs` (`bigint[]`) are the coefficients. `coeffs[k]` is the coefficient of the power `low + k`. There is no unit: all values are dimensionless.
- **Errors:** It throws a `KnotsError` with the code `invalid_input` when an input breaks a rule in the table above. Correct the input. It throws a `KnotsError` with the code `no_value` when this happens: The diagram is a link. It has more than 20 crossings. A number is too large for its type, or the result has too many terms. Use a smaller input.
- **Example:**

```js
import { load } from '@ricemath/knots';

const m = await load();
const pd = m.f64.braidClosure({ strands: 2, letters: [1, 1, 1] }).crossings;
const r = m.f64.conwayPolynomial(pd);
console.log(`low=${r.low} len=${r.len} coeffs=${r.coeffs.join(',')}`);
```

```text
low=0 len=3 coeffs=1,0,1
```

- **Method:** It computes the Alexander polynomial and writes it in `z`.

### `knotDeterminant`

**In plain words:** Gives you one whole number of a knot. You need it as a quick test: different numbers mean different knots.

- **Call:** `m.f64.knotDeterminant(pd)`. The TypeScript type is `Functions.knotDeterminant` in `knots.d.ts`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `pd` | `DiagramInput` | none | The crossings of the diagram, each `[a, b, c, d]`. The empty array is the unknot. | A knot (one component). 0 to 20 crossings. Each label from 1 to 2 times the crossing count occurs twice. |

- **Result:** `bigint`. A whole number. The unknot gives 1. There is no unit: all values are dimensionless.
- **Errors:** It throws a `KnotsError` with the code `invalid_input` when an input breaks a rule in the table above. Correct the input. It throws a `KnotsError` with the code `no_value` when this happens: The diagram is a link. It has more than 20 crossings. The number is too large for its type. Use a smaller input.
- **Example:**

```js
import { load } from '@ricemath/knots';

const m = await load();
const pd = m.f64.braidClosure({ strands: 2, letters: [1, 1, 1] }).crossings;
const r = m.f64.knotDeterminant(pd);
console.log(String(r));
```

```text
3
```

- **Method:** It takes the absolute value of the Alexander polynomial at -1.

### `arfInvariant`

**In plain words:** Tells you the Arf invariant of a knot: 0 or 1. You need it to tell apart some knots that other numbers do not separate.

- **Call:** `m.f64.arfInvariant(pd)`. The TypeScript type is `Functions.arfInvariant` in `knots.d.ts`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `pd` | `DiagramInput` | none | The crossings of the diagram, each `[a, b, c, d]`. The empty array is the unknot. | A knot (one component). 0 to 20 crossings. Each label from 1 to 2 times the crossing count occurs twice. |

- **Result:** `number`. 0 or 1. There is no unit: all values are dimensionless.
- **Errors:** It throws a `KnotsError` with the code `invalid_input` when an input breaks a rule in the table above. Correct the input. It throws a `KnotsError` with the code `no_value` when this happens: The diagram is a link. It has more than 20 crossings. A number is too large for its type. Use a smaller input.
- **Example:**

```js
import { load } from '@ricemath/knots';

const m = await load();
const pd = m.f64.braidClosure({ strands: 2, letters: [1, 1, 1] }).crossings;
const r = m.f64.arfInvariant(pd);
console.log(r);
```

```text
1
```

- **Method:** It reads the coefficient of `z` squared in the Conway polynomial, modulo 2.

### `braidClosure`

**In plain words:** Turns a braid into the diagram of its closed loop. You need it when you have a braid and want a knot invariant.

- **Call:** `m.f64.braidClosure(b)`. The TypeScript type is `Functions.braidClosure` in `knots.d.ts`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `b` | `BraidInput` | none | A braid word `{ strands, letters }`. | 2 to 16 strands. At most 64 letters. Each letter is a nonzero whole number with absolute value below `strands`. |

- **Result:** `Diagram`. A PD code of the closure. The type is an object `{ count, crossings, signs }`: `count` (`number`) is the crossing count, `crossings` (`number[][]`) are the PD code crossings `[a, b, c, d]`, `signs` (`number[]`) are the crossing signs, +1 or -1. There is no unit: all values are dimensionless.
- **Errors:** It throws a `KnotsError` with the code `invalid_input` when an input breaks a rule in the table above. Correct the input. It throws a `KnotsError` with the code `no_value` when this happens: A strand takes part in no letter, so the closure is not a valid diagram. Use a smaller input.
- **Example:**

```js
import { load } from '@ricemath/knots';

const m = await load();
const b = { strands: 2, letters: [1, 1, 1] };
const r = m.f64.braidClosure(b);
console.log(JSON.stringify(r.crossings), r.signs.join(','));
```

```text
[[4,2,5,1],[2,6,3,5],[6,4,1,3]] 1,1,1
```

- **Method:** It joins the top of each strand to its bottom and numbers the edges.

### `exponentSum`

**In plain words:** Tells you the number of positive letters minus the number of negative letters of a braid word. You need it as a quick check of a braid.

- **Call:** `m.f64.exponentSum(b)`. The TypeScript type is `Functions.exponentSum` in `knots.d.ts`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `b` | `BraidInput` | none | A braid word `{ strands, letters }`. | 2 to 16 strands. At most 64 letters. Each letter is a nonzero whole number with absolute value below `strands`. |

- **Result:** `number`. A whole number from -64 to 64. There is no unit: all values are dimensionless.
- **Errors:** It throws a `KnotsError` with the code `invalid_input` when an input breaks a rule in the table above. Correct the input. It gives no other error.
- **Example:**

```js
import { load } from '@ricemath/knots';

const m = await load();
const b = { strands: 2, letters: [1, 1, 1] };
const r = m.f64.exponentSum(b);
console.log(r);
```

```text
3
```

- **Method:** It counts the letters by sign.

### `foxColoringCount`

**In plain words:** Tells you how many ways you can colour the edges with numbers modulo a prime so that the colour rule holds at each crossing. You need it to tell knots apart.

- **Call:** `m.f64.foxColoringCount(pd, p)`. The TypeScript type is `Functions.foxColoringCount` in `knots.d.ts`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `pd` | `DiagramInput` | none | The crossings of the diagram, each `[a, b, c, d]`. The empty array is the unknot. | 0 to 64 crossings. Each label from 1 to 2 times the crossing count occurs twice. |
| `p` | `number` | none | The prime for the colours. | A prime from 2 to 65535. |

- **Result:** `bigint`. A whole number. It includes the colourings that use one colour only. The unknot gives `p`. There is no unit: all values are dimensionless.
- **Errors:** It throws a `KnotsError` with the code `invalid_input` when an input breaks a rule in the table above. Correct the input. It throws a `KnotsError` with the code `no_value` when this happens: `p` is not a prime below 65536. The count does not fit its type. Use a smaller input.
- **Example:**

```js
import { load } from '@ricemath/knots';

const m = await load();
const pd = m.f64.braidClosure({ strands: 2, letters: [1, 1, 1] }).crossings;
const p = 3;
const r = m.f64.foxColoringCount(pd, p);
console.log(String(r));
```

```text
9
```

- **Method:** It solves the colour rule as a set of linear equations modulo `p`.

### `isTricolorable`

**In plain words:** Tells you if a diagram can be coloured with three colours and at least two different colours. You need it to prove that a knot is not the unknot.

- **Call:** `m.f64.isTricolorable(pd)`. The TypeScript type is `Functions.isTricolorable` in `knots.d.ts`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `pd` | `DiagramInput` | none | The crossings of the diagram, each `[a, b, c, d]`. The empty array is the unknot. | 0 to 64 crossings. Each label from 1 to 2 times the crossing count occurs twice. |

- **Result:** `boolean`. `true` or `false`. There is no unit: all values are dimensionless.
- **Errors:** It throws a `KnotsError` with the code `invalid_input` when an input breaks a rule in the table above. Correct the input. It gives no other error.
- **Example:**

```js
import { load } from '@ricemath/knots';

const m = await load();
const pd = m.f64.braidClosure({ strands: 2, letters: [1, 1, 1] }).crossings;
const r = m.f64.isTricolorable(pd);
console.log(r);
```

```text
true
```

- **Method:** It checks for a colouring modulo 3 that is not constant.

### `foxColoringCountMod`

**In plain words:** Tells you the same count for any modulus, not only a prime. You need it when you work modulo 4, 6 or 9.

- **Call:** `m.f64.foxColoringCountMod(pd, n)`. The TypeScript type is `Functions.foxColoringCountMod` in `knots.d.ts`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `pd` | `DiagramInput` | none | The crossings of the diagram, each `[a, b, c, d]`. The empty array is the unknot. | 0 to 64 crossings. Each label from 1 to 2 times the crossing count occurs twice. |
| `n` | `number` | none | The modulus for the colours. | A whole number from 2 to 65535. |

- **Result:** `bigint`. A whole number. It includes the colourings that use one colour only. The unknot gives `n`. There is no unit: all values are dimensionless.
- **Errors:** It throws a `KnotsError` with the code `invalid_input` when an input breaks a rule in the table above. Correct the input. It throws a `KnotsError` with the code `no_value` when this happens: `n` is outside the range 2 to 65535. The count does not fit its type. Use a smaller input.
- **Example:**

```js
import { load } from '@ricemath/knots';

const m = await load();
const pd = m.f64.braidClosure({ strands: 2, letters: [1, 1, 1] }).crossings;
const n = 4;
const r = m.f64.foxColoringCountMod(pd, n);
console.log(String(r));
```

```text
4
```

- **Method:** It reduces the equations for each prime power of `n` and combines the results.

### `isFoxColorable`

**In plain words:** Tells you if a diagram has a colouring with at least two different colours modulo `n`. You need it for a quick yes or no.

- **Call:** `m.f64.isFoxColorable(pd, n)`. The TypeScript type is `Functions.isFoxColorable` in `knots.d.ts`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `pd` | `DiagramInput` | none | The crossings of the diagram, each `[a, b, c, d]`. The empty array is the unknot. | 0 to 64 crossings. Each label from 1 to 2 times the crossing count occurs twice. |
| `n` | `number` | none | The modulus for the colours. | A whole number from 2 to 65535. |

- **Result:** `boolean`. `true` or `false`. There is no unit: all values are dimensionless.
- **Errors:** It throws a `KnotsError` with the code `invalid_input` when an input breaks a rule in the table above. Correct the input. It throws a `KnotsError` with the code `no_value` when this happens: `n` is outside the range 2 to 65535. Use a smaller input.
- **Example:**

```js
import { load } from '@ricemath/knots';

const m = await load();
const pd = m.f64.braidClosure({ strands: 2, letters: [1, 1, 1] }).crossings;
const n = 4;
const r = m.f64.isFoxColorable(pd, n);
console.log(r);
```

```text
false
```

- **Method:** It compares the number of colourings with the number of one-colour ones.

### `handleReduce`

**In plain words:** Makes a braid word shorter without a change of the braid. You need it when you want a simpler word.

- **Call:** `m.f64.handleReduce(b)`. The TypeScript type is `Functions.handleReduce` in `knots.d.ts`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `b` | `BraidInput` | none | A braid word `{ strands, letters }`. | 2 to 16 strands. At most 64 letters. Each letter is a nonzero whole number with absolute value below `strands`. |

- **Result:** `Braid`. A new braid word with the same number of strands. The type is an object `{ strands, len, letters }`: `strands` (`number`) is the strand count, `len` (`number`) is the letter count, `letters` (`number[]`) are the signed letters. There is no unit: all values are dimensionless.
- **Errors:** It throws a `KnotsError` with the code `invalid_input` when an input breaks a rule in the table above. Correct the input. It throws a `KnotsError` with the code `no_value` when this happens: The work needs more than 4096 letters. The result has more than 64 letters. Use a smaller input.
- **Example:**

```js
import { load } from '@ricemath/knots';

const m = await load();
const b = { strands: 2, letters: [1, -1, 1] };
const r = m.f64.handleReduce(b);
console.log(r.strands, r.letters.slice(0, r.len).join(','));
```

```text
2 1
```

- **Method:** It uses Dehornoy handle reduction: it removes handles one at a time.

### `isTrivialBraid`

**In plain words:** Tells you if a braid does nothing, so that it is the same as no crossings at all. You need it to test a long word.

- **Call:** `m.f64.isTrivialBraid(b)`. The TypeScript type is `Functions.isTrivialBraid` in `knots.d.ts`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `b` | `BraidInput` | none | A braid word `{ strands, letters }`. | 2 to 16 strands. At most 64 letters. Each letter is a nonzero whole number with absolute value below `strands`. |

- **Result:** `boolean`. `true` when the braid is the identity, `false` when it is not. There is no unit: all values are dimensionless.
- **Errors:** It throws a `KnotsError` with the code `invalid_input` when an input breaks a rule in the table above. Correct the input. It throws a `KnotsError` with the code `no_value` when this happens: The work needs more than 4096 letters. Use a smaller input.
- **Example:**

```js
import { load } from '@ricemath/knots';

const m = await load();
const b = { strands: 2, letters: [1, -1] };
const r = m.f64.isTrivialBraid(b);
console.log(r);
```

```text
true
```

- **Method:** It reduces the word by handle reduction and tests whether no letters stay.

### `braidsEqual`

**In plain words:** Tells you if two braid words give the same braid, even when they look different. You need it to compare two words.

- **Call:** `m.f64.braidsEqual(a, b)`. The TypeScript type is `Functions.braidsEqual` in `knots.d.ts`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `a` | `BraidInput` | none | A braid word `{ strands, letters }`. | 2 to 16 strands. At most 64 letters. Each letter is a nonzero whole number with absolute value below `strands`. The same strand count for `a` and `b`. |
| `b` | `BraidInput` | none | A braid word `{ strands, letters }`. | 2 to 16 strands. At most 64 letters. Each letter is a nonzero whole number with absolute value below `strands`. The same strand count for `a` and `b`. |

- **Result:** `boolean`. `true` when both words give the same braid. There is no unit: all values are dimensionless.
- **Errors:** It throws a `KnotsError` with the code `invalid_input` when an input breaks a rule in the table above. Correct the input. It throws a `KnotsError` with the code `no_value` when this happens: The two words have different numbers of strands. The work needs more than 4096 letters. Use a smaller input.
- **Example:**

```js
import { load } from '@ricemath/knots';

const m = await load();
const a = { strands: 3, letters: [1, 2, 1] };
const b = { strands: 3, letters: [2, 1, 2] };
const r = m.f64.braidsEqual(a, b);
console.log(r);
```

```text
true
```

- **Method:** It reduces the word of `a` inverse followed by `b`, and tests whether the result is the identity.

### `sigmaCompare`

**In plain words:** Tells you which of two braids is smaller in the Dehornoy order. You need it to sort braids.

- **Call:** `m.f64.sigmaCompare(a, b)`. The TypeScript type is `Functions.sigmaCompare` in `knots.d.ts`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `a` | `BraidInput` | none | A braid word `{ strands, letters }`. | 2 to 16 strands. At most 64 letters. Each letter is a nonzero whole number with absolute value below `strands`. The same strand count for `a` and `b`. |
| `b` | `BraidInput` | none | A braid word `{ strands, letters }`. | 2 to 16 strands. At most 64 letters. Each letter is a nonzero whole number with absolute value below `strands`. The same strand count for `a` and `b`. |

- **Result:** `number`. `Less`, `Equal` or `Greater`. There is no unit: all values are dimensionless.
- **Errors:** It throws a `KnotsError` with the code `invalid_input` when an input breaks a rule in the table above. Correct the input. It throws a `KnotsError` with the code `no_value` when this happens: The two words have different numbers of strands. The work needs more than 4096 letters. Use a smaller input.
- **Example:**

```js
import { load } from '@ricemath/knots';

const m = await load();
const a = { strands: 3, letters: [1, 2, 1] };
const b = { strands: 3, letters: [2, 1, 2] };
const r = m.f64.sigmaCompare(a, b);
console.log(r);
```

```text
0
```

- **Method:** It reduces `a` inverse followed by `b` and reads the sign of the first letter of the result.

### `burauMatrix`

**In plain words:** Gives you the Burau matrix of a braid: a table of polynomials that describes the braid. You need it for algebra work on braids.

- **Call:** `m.f64.burauMatrix(b)`. The TypeScript type is `Functions.burauMatrix` in `knots.d.ts`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `b` | `BraidInput` | none | A braid word `{ strands, letters }`. | 2 to 16 strands. At most 64 letters. Each letter is a nonzero whole number with absolute value below `strands`. |

- **Result:** `BurauMatrix`. The count of entries written. The table goes in `out`, row by row. The type is an array of rows. Each row is an array of `Laurent` objects. The matrix has `strands` rows and `strands` columns. There is no unit: all values are dimensionless.
- **Errors:** It throws a `KnotsError` with the code `invalid_input` when an input breaks a rule in the table above. Correct the input. It throws a `KnotsError` with the code `no_value` when this happens: `out` is too short. A coefficient or a polynomial is too large for its type. Use a smaller input.
- **Example:**

```js
import { load } from '@ricemath/knots';

const m = await load();
const b = { strands: 2, letters: [1, 1, 1] };
const r = m.f64.burauMatrix(b);
for (const row of r) console.log(row.map((e) => `${e.low}:${e.coeffs.join(',')}`).join(' | '));
```

```text
0:1,-1,1,-1 | 1:1,-1,1
0:1,-1,1 | 1:1,-1
```

- **Method:** It multiplies one small matrix for each letter.

### `componentCount`

**In plain words:** Tells you how many separate loops the diagram has. You need it to know if you have a knot (one loop) or a link (more loops).

- **Call:** `m.f64.componentCount(pd)`. The TypeScript type is `Functions.componentCount` in `knots.d.ts`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `pd` | `DiagramInput` | none | The crossings of the diagram, each `[a, b, c, d]`. The empty array is the unknot. | 0 to 64 crossings. Each label from 1 to 2 times the crossing count occurs twice. |

- **Result:** `number`. A whole number: the count of loops. The empty diagram gives 1 (the unknot). There is no unit: all values are dimensionless.
- **Errors:** It throws a `KnotsError` with the code `invalid_input` when an input breaks a rule in the table above. Correct the input. It gives no other error.
- **Example:**

```js
import { load } from '@ricemath/knots';

const m = await load();
const pd = m.f64.braidClosure({ strands: 2, letters: [1, 1] }).crossings;
const r = m.f64.componentCount(pd);
console.log(r);
```

```text
2
```

- **Method:** It follows each loop from edge to edge and counts the loops.

### `writhe`

**In plain words:** Tells you the sum of the signs of all crossings. It shows how much the diagram twists. You need it to turn a bracket into a Jones polynomial.

- **Call:** `m.f64.writhe(pd)`. The TypeScript type is `Functions.writhe` in `knots.d.ts`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `pd` | `DiagramInput` | none | The crossings of the diagram, each `[a, b, c, d]`. The empty array is the unknot. | 0 to 64 crossings. Each label from 1 to 2 times the crossing count occurs twice. |

- **Result:** `number`. A whole number (positive, zero or negative). There is no unit: all values are dimensionless.
- **Errors:** It throws a `KnotsError` with the code `invalid_input` when an input breaks a rule in the table above. Correct the input. It gives no other error.
- **Example:**

```js
import { load } from '@ricemath/knots';

const m = await load();
const pd = m.f64.braidClosure({ strands: 2, letters: [1, 1, 1] }).crossings;
const r = m.f64.writhe(pd);
console.log(r);
```

```text
3
```

- **Method:** It adds the sign of each crossing.

### `linkingNumber`

**In plain words:** Tells you how many times two loops of a link wind around each other. You need it when a link has two or more loops.

- **Call:** `m.f64.linkingNumber(pd, i, j)`. The TypeScript type is `Functions.linkingNumber` in `knots.d.ts`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `pd` | `DiagramInput` | none | The crossings of the diagram, each `[a, b, c, d]`. The empty array is the unknot. | 0 to 64 crossings. Each label from 1 to 2 times the crossing count occurs twice. |
| `i` | `number` | none | The number of a component, counted from 0. | Below the component count. `i` and `j` differ. |
| `j` | `number` | none | The number of a component, counted from 0. | Below the component count. `i` and `j` differ. |

- **Result:** `number`. A whole number: half the sum of the signs of the crossings between the two loops. There is no unit: all values are dimensionless.
- **Errors:** It throws a `KnotsError` with the code `invalid_input` when an input breaks a rule in the table above. Correct the input. It throws a `KnotsError` with the code `no_value` when this happens: `i` is not below the loop count. `j` is not below the loop count, or `j` equals `i`. Use a smaller input.
- **Example:**

```js
import { load } from '@ricemath/knots';

const m = await load();
const pd = m.f64.braidClosure({ strands: 2, letters: [1, 1] }).crossings;
const i = 0;
const j = 1;
const r = m.f64.linkingNumber(pd, i, j);
console.log(r);
```

```text
1
```

- **Method:** It adds the signs of the crossings that join loop `i` and loop `j`, and halves the sum.

### `kauffmanBracket`

**In plain words:** Gives you the Kauffman bracket, a raw formula that you make from the diagram. You need it as the first step of the Jones polynomial.

- **Call:** `m.f64.kauffmanBracket(pd)`. The TypeScript type is `Functions.kauffmanBracket` in `knots.d.ts`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `pd` | `DiagramInput` | none | The crossings of the diagram, each `[a, b, c, d]`. The empty array is the unknot. | 0 to 24 crossings. Each label from 1 to 2 times the crossing count occurs twice. |

- **Result:** `Laurent`. A Laurent polynomial in `A`. The unknot gives 1. The type is an object `{ low, len, coeffs }`: `low` (`number`) is the exponent of the first term, `len` (`number`) is the count of terms, `coeffs` (`bigint[]`) are the coefficients. `coeffs[k]` is the coefficient of the power `low + k`. There is no unit: all values are dimensionless.
- **Errors:** It throws a `KnotsError` with the code `invalid_input` when an input breaks a rule in the table above. Correct the input. It throws a `KnotsError` with the code `no_value` when this happens: The diagram has more than 24 crossings. A number is too large, or the result has too many terms. Use a smaller input.
- **Example:**

```js
import { load } from '@ricemath/knots';

const m = await load();
const pd = m.f64.braidClosure({ strands: 2, letters: [1, 1, 1] }).crossings;
const r = m.f64.kauffmanBracket(pd);
console.log(`low=${r.low} len=${r.len} coeffs=${r.coeffs.join(',')}`);
```

```text
low=-7 len=13 coeffs=1,0,0,0,-1,0,0,0,0,0,0,0,-1
```

- **Method:** It sums over all smoothings of all crossings. That is 2 to the power of the crossing count states.

### `jonesPolynomial`

**In plain words:** Gives you the Jones polynomial, a well known knot formula. You need it to tell a knot from its mirror image, and to tell many knots apart.

- **Call:** `m.f64.jonesPolynomial(pd)`. The TypeScript type is `Functions.jonesPolynomial` in `knots.d.ts`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `pd` | `DiagramInput` | none | The crossings of the diagram, each `[a, b, c, d]`. The empty array is the unknot. | 0 to 24 crossings. Each label from 1 to 2 times the crossing count occurs twice. |

- **Result:** `Laurent`. A Laurent polynomial in `s`, where `s` squared is `t`. For a knot all powers are even. The type is an object `{ low, len, coeffs }`: `low` (`number`) is the exponent of the first term, `len` (`number`) is the count of terms, `coeffs` (`bigint[]`) are the coefficients. `coeffs[k]` is the coefficient of the power `low + k`. There is no unit: all values are dimensionless.
- **Errors:** It throws a `KnotsError` with the code `invalid_input` when an input breaks a rule in the table above. Correct the input. It throws a `KnotsError` with the code `no_value` when this happens: The diagram has more than 24 crossings. A number is too large, or the result has too many terms. Use a smaller input.
- **Example:**

```js
import { load } from '@ricemath/knots';

const m = await load();
const pd = m.f64.braidClosure({ strands: 2, letters: [1, 1, 1] }).crossings;
const r = m.f64.jonesPolynomial(pd);
console.log(`low=${r.low} len=${r.len} coeffs=${r.coeffs.join(',')}`);
```

```text
low=2 len=7 coeffs=1,0,0,0,1,0,-1
```

- **Method:** It computes the bracket and multiplies it by a factor that uses the writhe.

### `allAStateCircles`

**In plain words:** Tells you how many circles you get when you smooth every crossing the A way. You need it for the adequacy tests and for the width of the bracket.

- **Call:** `m.f64.allAStateCircles(pd)`. The TypeScript type is `Functions.allAStateCircles` in `knots.d.ts`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `pd` | `DiagramInput` | none | The crossings of the diagram, each `[a, b, c, d]`. The empty array is the unknot. | 0 to 64 crossings. Each label from 1 to 2 times the crossing count occurs twice. |

- **Result:** `number`. A whole number. The empty diagram gives 1. There is no unit: all values are dimensionless.
- **Errors:** It throws a `KnotsError` with the code `invalid_input` when an input breaks a rule in the table above. Correct the input. It gives no other error.
- **Example:**

```js
import { load } from '@ricemath/knots';

const m = await load();
const pd = m.f64.braidClosure({ strands: 2, letters: [1, 1, 1] }).crossings;
const r = m.f64.allAStateCircles(pd);
console.log(r);
```

```text
2
```

- **Method:** It joins the edges of each smoothing and counts the groups.

### `allBStateCircles`

**In plain words:** Tells you how many circles you get when you smooth every crossing the B way. You need it together with `all_a_state_circles`.

- **Call:** `m.f64.allBStateCircles(pd)`. The TypeScript type is `Functions.allBStateCircles` in `knots.d.ts`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `pd` | `DiagramInput` | none | The crossings of the diagram, each `[a, b, c, d]`. The empty array is the unknot. | 0 to 64 crossings. Each label from 1 to 2 times the crossing count occurs twice. |

- **Result:** `number`. A whole number. The empty diagram gives 1. There is no unit: all values are dimensionless.
- **Errors:** It throws a `KnotsError` with the code `invalid_input` when an input breaks a rule in the table above. Correct the input. It gives no other error.
- **Example:**

```js
import { load } from '@ricemath/knots';

const m = await load();
const pd = m.f64.braidClosure({ strands: 2, letters: [1, 1, 1] }).crossings;
const r = m.f64.allBStateCircles(pd);
console.log(r);
```

```text
3
```

- **Method:** It joins the edges of each smoothing and counts the groups.

### `isPlusAdequate`

**In plain words:** Tells you if a diagram passes the plus adequacy test. A diagram that passes it shows its crossing count in the Jones polynomial. You need it to know how good a diagram is.

- **Call:** `m.f64.isPlusAdequate(pd)`. The TypeScript type is `Functions.isPlusAdequate` in `knots.d.ts`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `pd` | `DiagramInput` | none | The crossings of the diagram, each `[a, b, c, d]`. The empty array is the unknot. | 0 to 64 crossings. Each label from 1 to 2 times the crossing count occurs twice. |

- **Result:** `boolean`. `true` or `false`. There is no unit: all values are dimensionless.
- **Errors:** It throws a `KnotsError` with the code `invalid_input` when an input breaks a rule in the table above. Correct the input. It gives no other error.
- **Example:**

```js
import { load } from '@ricemath/knots';

const m = await load();
const pd = m.f64.braidClosure({ strands: 2, letters: [1, 1, 1] }).crossings;
const r = m.f64.isPlusAdequate(pd);
console.log(r);
```

```text
true
```

- **Method:** It smooths each crossing the A way, and tests that the two arcs at each crossing lie on different circles.

### `isMinusAdequate`

**In plain words:** Tells you if a diagram passes the minus adequacy test. It is the same test with the other smoothing. You need it together with `is_plus_adequate`.

- **Call:** `m.f64.isMinusAdequate(pd)`. The TypeScript type is `Functions.isMinusAdequate` in `knots.d.ts`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `pd` | `DiagramInput` | none | The crossings of the diagram, each `[a, b, c, d]`. The empty array is the unknot. | 0 to 64 crossings. Each label from 1 to 2 times the crossing count occurs twice. |

- **Result:** `boolean`. `true` or `false`. There is no unit: all values are dimensionless.
- **Errors:** It throws a `KnotsError` with the code `invalid_input` when an input breaks a rule in the table above. Correct the input. It gives no other error.
- **Example:**

```js
import { load } from '@ricemath/knots';

const m = await load();
const pd = m.f64.braidClosure({ strands: 2, letters: [1, 1, 1] }).crossings;
const r = m.f64.isMinusAdequate(pd);
console.log(r);
```

```text
true
```

- **Method:** It smooths each crossing the B way, and tests that the two arcs at each crossing lie on different circles.

### `homflyPolynomial`

**In plain words:** Gives you the HOMFLY-PT polynomial, a formula with two letters. It holds more than the Jones and Alexander formulas. You need it for a fine test of two knots.

- **Call:** `m.f64.homflyPolynomial(pd)`. The TypeScript type is `Functions.homflyPolynomial` in `knots.d.ts`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `pd` | `DiagramInput` | none | The crossings of the diagram, each `[a, b, c, d]`. The empty array is the unknot. | 0 to 20 crossings. Each label from 1 to 2 times the crossing count occurs twice. |

- **Result:** `Poly2`. A polynomial in `v` and `z` with exact whole coefficients. The powers of `v` run from -32 to 31, and the powers of `z` from -12 to 19. The type is an object `{ coeffs }`. `coeffs` is a table of `bigint`. The coefficient of `v^i z^j` is `coeffs[i + 32][j + 12]`. There is no unit: all values are dimensionless.
- **Errors:** It throws a `KnotsError` with the code `invalid_input` when an input breaks a rule in the table above. Correct the input. It throws a `KnotsError` with the code `no_value` when this happens: The diagram has more than 20 crossings. A coefficient is too large. A power is outside the range. Use a smaller input.
- **Example:**

```js
import { load } from '@ricemath/knots';

const m = await load();
const pd = m.f64.braidClosure({ strands: 2, letters: [1, 1, 1] }).crossings;
const r = m.f64.homflyPolynomial(pd);
for (let i = 0; i < 64; i++) {
  for (let j = 0; j < 32; j++) {
    if (r.coeffs[i][j] !== 0n) console.log(`v^${i - 32} z^${j - 12}: ${r.coeffs[i][j]}`);
  }
}
```

```text
v^2 z^0: 2
v^2 z^2: 1
v^4 z^0: -1
```

- **Method:** It uses the skein rule: it changes a crossing and smooths it, step by step.

### `braidIndexLowerBound`

**In plain words:** Tells you the least number of strands that a braid needs to make this knot. The true number is this number or more. You need it to judge how complex a knot is.

- **Call:** `m.f64.braidIndexLowerBound(pd)`. The TypeScript type is `Functions.braidIndexLowerBound` in `knots.d.ts`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `pd` | `DiagramInput` | none | The crossings of the diagram, each `[a, b, c, d]`. The empty array is the unknot. | 0 to 20 crossings. Each label from 1 to 2 times the crossing count occurs twice. |

- **Result:** `number`. A whole number, at least 1. The unknot gives 1. There is no unit: all values are dimensionless.
- **Errors:** It throws a `KnotsError` with the code `invalid_input` when an input breaks a rule in the table above. Correct the input. It throws a `KnotsError` with the code `no_value` when this happens: The diagram has more than 20 crossings. The HOMFLY-PT polynomial does not fit its type. Use a smaller input.
- **Example:**

```js
import { load } from '@ricemath/knots';

const m = await load();
const pd = m.f64.braidClosure({ strands: 2, letters: [1, 1, 1] }).crossings;
const r = m.f64.braidIndexLowerBound(pd);
console.log(r);
```

```text
2
```

- **Method:** It takes the width of the `v` powers of the HOMFLY-PT polynomial, halves it and adds 1.

### `mirror`

**In plain words:** Gives you the mirror image of a diagram. You need it to test if a knot is the same as its mirror image.

- **Call:** `m.f64.mirror(pd)`. The TypeScript type is `Functions.mirror` in `knots.d.ts`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `pd` | `DiagramInput` | none | The crossings of the diagram, each `[a, b, c, d]`. The empty array is the unknot. | 0 to 64 crossings. Each label from 1 to 2 times the crossing count occurs twice. |

- **Result:** `Diagram`. A new PD code with each crossing changed from over to under. The labels stay. The type is an object `{ count, crossings, signs }`: `count` (`number`) is the crossing count, `crossings` (`number[][]`) are the PD code crossings `[a, b, c, d]`, `signs` (`number[]`) are the crossing signs, +1 or -1. There is no unit: all values are dimensionless.
- **Errors:** It throws a `KnotsError` with the code `invalid_input` when an input breaks a rule in the table above. Correct the input. It gives no other error.
- **Example:**

```js
import { load } from '@ricemath/knots';

const m = await load();
const pd = m.f64.braidClosure({ strands: 2, letters: [1, 1, 1] }).crossings;
const r = m.f64.mirror(pd);
console.log(JSON.stringify(r.crossings), r.signs.join(','));
```

```text
[[1,4,2,5],[5,2,6,3],[3,6,4,1]] -1,-1,-1
```

- **Method:** It swaps the over and under strand at each crossing.

### `seifertCircleCount`

**In plain words:** Tells you how many circles you get when you smooth every crossing along the direction of the string. You need it for questions about the genus and the braid index.

- **Call:** `m.f64.seifertCircleCount(pd)`. The TypeScript type is `Functions.seifertCircleCount` in `knots.d.ts`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `pd` | `DiagramInput` | none | The crossings of the diagram, each `[a, b, c, d]`. The empty array is the unknot. | 0 to 64 crossings. Each label from 1 to 2 times the crossing count occurs twice. |

- **Result:** `number`. A whole number: the count of circles. The empty diagram gives 1. There is no unit: all values are dimensionless.
- **Errors:** It throws a `KnotsError` with the code `invalid_input` when an input breaks a rule in the table above. Correct the input. It gives no other error.
- **Example:**

```js
import { load } from '@ricemath/knots';

const m = await load();
const pd = m.f64.braidClosure({ strands: 2, letters: [1, 1, 1] }).crossings;
const r = m.f64.seifertCircleCount(pd);
console.log(r);
```

```text
2
```

- **Method:** It joins the edges that meet at each smoothed crossing and counts the groups.

### `isAlternating`

**In plain words:** Tells you if the string goes over, under, over, under all along each loop. You need it because alternating knots have simpler rules.

- **Call:** `m.f64.isAlternating(pd)`. The TypeScript type is `Functions.isAlternating` in `knots.d.ts`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `pd` | `DiagramInput` | none | The crossings of the diagram, each `[a, b, c, d]`. The empty array is the unknot. | 0 to 64 crossings. Each label from 1 to 2 times the crossing count occurs twice. |

- **Result:** `boolean`. `true` or `false`. The empty diagram gives `true`. There is no unit: all values are dimensionless.
- **Errors:** It throws a `KnotsError` with the code `invalid_input` when an input breaks a rule in the table above. Correct the input. It gives no other error.
- **Example:**

```js
import { load } from '@ricemath/knots';

const m = await load();
const pd = m.f64.braidClosure({ strands: 2, letters: [1, 1, 1] }).crossings;
const r = m.f64.isAlternating(pd);
console.log(r);
```

```text
true
```

- **Method:** It follows each loop and checks that each crossing swaps over and under.

### `kinkCount`

**In plain words:** Tells you how many small twists a diagram has. You need it to see if you can make the diagram simpler.

- **Call:** `m.f64.kinkCount(pd)`. The TypeScript type is `Functions.kinkCount` in `knots.d.ts`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `pd` | `DiagramInput` | none | The crossings of the diagram, each `[a, b, c, d]`. The empty array is the unknot. | 0 to 64 crossings. Each label from 1 to 2 times the crossing count occurs twice. |

- **Result:** `number`. A whole number. There is no unit: all values are dimensionless.
- **Errors:** It throws a `KnotsError` with the code `invalid_input` when an input breaks a rule in the table above. Correct the input. It gives no other error.
- **Example:**

```js
import { load } from '@ricemath/knots';

const m = await load();
const pd = m.f64.braidClosure({ strands: 2, letters: [1, 1, 1] }).crossings;
const r = m.f64.kinkCount(pd);
console.log(r);
```

```text
0
```

- **Method:** It looks for a crossing whose two edges join each other.

### `removeKinks`

**In plain words:** Removes all small twists from a diagram. You need it as a first step, because a diagram with fewer crossings runs faster in the other functions.

- **Call:** `m.f64.removeKinks(pd)`. The TypeScript type is `Functions.removeKinks` in `knots.d.ts`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `pd` | `DiagramInput` | none | The crossings of the diagram, each `[a, b, c, d]`. The empty array is the unknot. | 0 to 64 crossings. Each label from 1 to 2 times the crossing count occurs twice. |

- **Result:** `RemovedKinks`. A pair: the new diagram and the count of kinks that it removed. The type is an object `{ pd, removed }`: `pd` is a `Diagram` without kinks; `removed` (`number`) is the count of removed circles. There is no unit: all values are dimensionless.
- **Errors:** It throws a `KnotsError` with the code `invalid_input` when an input breaks a rule in the table above. Correct the input. It throws a `KnotsError` with the code `no_value` when this happens: A smoothing in the work does not give a valid diagram. Use a smaller input.
- **Example:**

```js
import { load } from '@ricemath/knots';

const m = await load();
const pd = m.f64.braidClosure({ strands: 2, letters: [1, 1, 1] }).crossings;
const r = m.f64.removeKinks(pd);
console.log(r.removed, JSON.stringify(r.pd.crossings));
```

```text
0 [[4,2,5,1],[2,6,3,5],[6,4,1,3]]
```

- **Method:** It smooths the crossing of each kink, one at a time, until none is left.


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

## Number types

- Every result is an integer, a boolean, or a structure of these. All integer values are exact.
- All quantities are dimensionless. There are no physical units.
- Coefficients, determinants and colouring counts are `BigInt`. Other numbers are `number`. Tests return `boolean`.
- There is no single-precision (`f32`) interface. `Math.fround` can lose integer accuracy.
- A polynomial in one variable is `{ low, len, coeffs }`. `low` is the exponent of the first coefficient.
- For the HOMFLY-PT polynomial, the coefficient of `v^i z^j` is `coeffs[i + 32][j + 12]`.
- Returned objects and their arrays are frozen.
- A diagram has at most 64 crossings. A braid word has 2 to 16 strands and at most 64 letters.
- `kauffmanBracket` and `jonesPolynomial` accept at most 24 crossings.
- The Alexander, Conway, determinant, Arf, HOMFLY-PT and braid index functions accept at most 20 crossings.
- One call accepts at most 16777216 numbers.
- Use one module instance in each thread.

## Accuracy

Every result is an exact integer, so there is no rounding and no tolerance.
The tests compare each result with an exact value that separate code computed from the same input.
The values are equal in every case. The largest error is 0.

## Release notes

- **0.1.1** (npm, 2026-12-11): the first release of `@ricemath/knots`. It has `load`, `STATUS`, `KnotsError` and the 31 functions of `m.f64`, with TypeScript types.
- **Next release:** the WebAssembly module and the JavaScript wrapper have a Node example that the tests check.

The full list is in [CHANGELOG.md](https://github.com/ricemath/ricemath-knots/blob/main/CHANGELOG.md).

## Help

Ask a question or report a fault on the [issues page](https://github.com/ricemath/ricemath-knots/issues).

## Technical notes

Every number comes from the packaged `knots.wasm` file.
The JavaScript wrapper only encodes the arguments and decodes the results.
Build details and the layers of the module are in [docs/wasm.md](https://github.com/ricemath/ricemath-knots/blob/main/docs/wasm.md).
The package contains LICENSE-MIT, LICENSE-APACHE and NOTICE.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-knots/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-knots/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
