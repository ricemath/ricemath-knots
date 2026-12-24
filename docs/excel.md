# KNOTS, for Excel

**Languages:** [Rust](https://github.com/ricemath/ricemath-knots/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-knots/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-knots/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-knots/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-knots/blob/main/docs/c-api.md) | [R (under construction)](https://github.com/ricemath/ricemath-knots/blob/main/docs/pages/under-construction.md#r) | [Perl](https://github.com/ricemath/ricemath-knots/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-knots/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-knots/blob/main/docs/ada.md) | [Kotlin (under construction)](https://github.com/ricemath/ricemath-knots/blob/main/docs/pages/under-construction.md#kotlin) | [Fortran](https://github.com/ricemath/ricemath-knots/blob/main/fortran/README.md) | [COBOL](https://github.com/ricemath/ricemath-knots/blob/main/cobol/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-knots/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-knots/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-knots/blob/main/docs/excel.md) | [PHP (under construction)](https://github.com/ricemath/ricemath-knots/blob/main/docs/pages/under-construction.md#php) | [Swift (under construction)](https://github.com/ricemath/ricemath-knots/blob/main/docs/pages/under-construction.md#swift) | [Visual Basic (under construction)](https://github.com/ricemath/ricemath-knots/blob/main/docs/pages/under-construction.md#vb)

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

Choose one interface. Load only one, because both register the same `KNOTS` names.

- The Office add-in loads a web runtime. Use Excel with custom functions and shared
  runtime support on Windows, Mac or the web. The host must allow custom add-ins.
- The XLL is a native extension for 64-bit Windows desktop Excel. It needs no web
  server. Follow the [XLL build and install steps](https://github.com/ricemath/ricemath-knots/blob/main/docs/excel-xll.md#build).

These bindings are in this checkout. There is no AppSource or registry package.
The Office build needs Rust, the WebAssembly target, Node 22 or newer and TypeScript.
No import line is needed in Excel. After installation, type `=KNOTS.` in a cell.
No exact minimum Excel release is claimed; the Office route requires the host features above.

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

## Quick start

Enter `=KNOTS.EXPONENT_SUM({2,1,1,1})` in a cell. The array is a two-strand
braid with three positive crossings. Use commas for the English formula locale.
The complete checked program below builds a diagram, computes results and shows
an invalid-prime error. It also prints labels you can paste into A1:D3.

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

## Functions

- **Knot:** a closed loop of string in space. It does not cross itself in space.
- **Link:** several closed loops that may be tangled together. A knot is a link with one loop.
- **Component:** one loop of a link.
- **Unknot:** the plain loop with no knot.
- **Diagram:** a flat drawing of a knot or link. At each place where the string crosses itself, one part goes over and one part goes under.
- **Crossing:** a place in a diagram where one part of the string passes over another part.
- **Edge:** a piece of string between two undercrossings. Each edge has a number (a label).
- **PD code:** a list of crossings. Each crossing is four edge labels. PD means "planar diagram".
- **Orientation:** a direction of travel along each loop.
- **Writhe:** the sum of the signs of all crossings. A crossing has the sign +1 or -1, by the way the two parts turn.
- **Braid:** several strands that go up and cross each other. They never turn back.
- **Braid word:** a list of numbers that tells which neighbouring strands cross, and in which way.
- **Closure of a braid:** the loop that you get when you join the top ends of a braid to its bottom ends.
- **Mirror image:** the diagram with every crossing changed from over to under.
- **Kink:** a small twist in a loop. It makes one extra crossing that you can remove.
- **Smoothing:** the cut and reconnect of a crossing so that the two parts do not cross.
- **Seifert circle:** a circle that you get when you smooth every crossing of an oriented diagram.
- **Invariant:** a number or formula that does not change when you move the string without a cut.
- **Polynomial:** a sum of powers of a letter, for example 2t - 3 + t^2. The library gives the whole number in front of each power.
- **Laurent polynomial:** a polynomial that may also have negative powers, for example t^-1 + 1.
- **Alexander, Conway, Jones and HOMFLY-PT polynomials, Kauffman bracket:** known invariants. Each one is a polynomial that you compute from a diagram.
- **Determinant of a knot:** a whole number that you get from the Alexander polynomial.
- **Arf invariant:** 0 or 1. It is a property of a knot.
- **Fox colouring:** a way to give each edge a number modulo n, so that a rule holds at each crossing. The rule is: twice the over edge equals the sum of the two under edges, modulo n.
- **Modulo n:** you count in a circle of n numbers, from 0 to n-1.
- **Prime:** a whole number above 1 that only 1 and itself divide.
- **Tricolourable:** a diagram that has a Fox colouring modulo 3 with at least two different numbers.
- **Adequate diagram:** a diagram that passes a simple test on its smoothings. The functions below give the test.
- **Handle reduction:** a step-by-step method that makes a braid word shorter. It does not change the braid.
- **Burau matrix:** a table of Laurent polynomials that a braid word gives.
- **Dehornoy order:** a way to say that one braid is smaller than another.
- **Crossing limit:** the largest number of crossings that a function accepts. It protects you from a very long run.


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
| `KNOTS.ALEXANDER_POLYNOMIAL` | `pd`: Dimensionless crossing labels, four per row; a knot with 0..20 crossings, labels 1..128. | [alexander_polynomial](#alexander_polynomial) |
| `KNOTS.CONWAY_POLYNOMIAL` | `pd`: Dimensionless crossing labels, four per row; a knot with 0..20 crossings, labels 1..128. | [conway_polynomial](#conway_polynomial) |
| `KNOTS.KNOT_DETERMINANT` | `pd`: Dimensionless crossing labels, four per row; a knot with 0..20 crossings, labels 1..128. | [knot_determinant](#knot_determinant) |
| `KNOTS.ARF_INVARIANT` | `pd`: Dimensionless crossing labels, four per row; a knot with 0..20 crossings, labels 1..128. | [arf_invariant](#arf_invariant) |
| `KNOTS.BRAID_CLOSURE` | `b`: Dimensionless range read row by row: strands 2..16, then 0..64 signed nonzero letters with absolute value below strands. | [braid_closure](#braid_closure) |
| `KNOTS.EXPONENT_SUM` | `b`: Dimensionless range read row by row: strands 2..16, then 0..64 signed nonzero letters with absolute value below strands. | [exponent_sum](#exponent_sum) |
| `KNOTS.FOX_COLORING_COUNT` | `pd`: Dimensionless crossing labels, four per row; 0..64 crossings, labels 1..128.; `p`: Dimensionless prime in 2..65535. | [fox_coloring_count](#fox_coloring_count) |
| `KNOTS.IS_TRICOLORABLE` | `pd`: Dimensionless crossing labels, four per row; 0..64 crossings, labels 1..128. | [is_tricolorable](#is_tricolorable) |
| `KNOTS.FOX_COLORING_COUNT_MOD` | `pd`: Dimensionless crossing labels, four per row; 0..64 crossings, labels 1..128.; `n`: Dimensionless modulus in 2..65535. | [fox_coloring_count_mod](#fox_coloring_count_mod) |
| `KNOTS.IS_FOX_COLORABLE` | `pd`: Dimensionless crossing labels, four per row; 0..64 crossings, labels 1..128.; `n`: Dimensionless modulus in 2..65535. | [is_fox_colorable](#is_fox_colorable) |
| `KNOTS.HANDLE_REDUCE` | `b`: Dimensionless range read row by row: strands 2..16, then 0..64 signed nonzero letters with absolute value below strands. | [handle_reduce](#handle_reduce) |
| `KNOTS.IS_TRIVIAL_BRAID` | `b`: Dimensionless range read row by row: strands 2..16, then 0..64 signed nonzero letters with absolute value below strands. | [is_trivial_braid](#is_trivial_braid) |
| `KNOTS.BRAIDS_EQUAL` | `a`: Dimensionless range read row by row: strands 2..16, then 0..64 signed nonzero letters with absolute value below strands.; `b`: Dimensionless range read row by row: strands 2..16, then 0..64 signed nonzero letters with absolute value below strands. | [braids_equal](#braids_equal) |
| `KNOTS.SIGMA_COMPARE` | `a`: Dimensionless range read row by row: strands 2..16, then 0..64 signed nonzero letters with absolute value below strands.; `b`: Dimensionless range read row by row: strands 2..16, then 0..64 signed nonzero letters with absolute value below strands. | [sigma_compare](#sigma_compare) |
| `KNOTS.BURAU_MATRIX` | `b`: Dimensionless range read row by row: strands 2..16, then 0..64 signed nonzero letters with absolute value below strands. | [burau_matrix](#burau_matrix) |
| `KNOTS.COMPONENT_COUNT` | `pd`: Dimensionless crossing labels, four per row; 0..64 crossings, labels 1..128. | [component_count](#component_count) |
| `KNOTS.WRITHE` | `pd`: Dimensionless crossing labels, four per row; 0..64 crossings, labels 1..128. | [writhe](#writhe) |
| `KNOTS.LINKING_NUMBER` | `pd`: Dimensionless crossing labels, four per row; 0..64 crossings, labels 1..128.; `i`: Dimensionless zero-based component index, below component count.; `j`: Dimensionless zero-based component index, below component count and different from i. | [linking_number](#linking_number) |
| `KNOTS.KAUFFMAN_BRACKET` | `pd`: Dimensionless crossing labels, four per row; 0..24 crossings, labels 1..128. | [kauffman_bracket](#kauffman_bracket) |
| `KNOTS.JONES_POLYNOMIAL` | `pd`: Dimensionless crossing labels, four per row; 0..24 crossings, labels 1..128. | [jones_polynomial](#jones_polynomial) |
| `KNOTS.ALL_A_STATE_CIRCLES` | `pd`: Dimensionless crossing labels, four per row; 0..64 crossings, labels 1..128. | [all_a_state_circles](#all_a_state_circles) |
| `KNOTS.ALL_B_STATE_CIRCLES` | `pd`: Dimensionless crossing labels, four per row; 0..64 crossings, labels 1..128. | [all_b_state_circles](#all_b_state_circles) |
| `KNOTS.IS_PLUS_ADEQUATE` | `pd`: Dimensionless crossing labels, four per row; 0..64 crossings, labels 1..128. | [is_plus_adequate](#is_plus_adequate) |
| `KNOTS.IS_MINUS_ADEQUATE` | `pd`: Dimensionless crossing labels, four per row; 0..64 crossings, labels 1..128. | [is_minus_adequate](#is_minus_adequate) |
| `KNOTS.HOMFLY_POLYNOMIAL` | `pd`: Dimensionless crossing labels, four per row; 0..20 crossings, labels 1..128. | [homfly_polynomial](#homfly_polynomial) |
| `KNOTS.BRAID_INDEX_LOWER_BOUND` | `pd`: Dimensionless crossing labels, four per row; 0..20 crossings, labels 1..128. | [braid_index_lower_bound](#braid_index_lower_bound) |
| `KNOTS.MIRROR` | `pd`: Dimensionless crossing labels, four per row; 0..64 crossings, labels 1..128. | [mirror](#mirror) |
| `KNOTS.SEIFERT_CIRCLE_COUNT` | `pd`: Dimensionless crossing labels, four per row; 0..64 crossings, labels 1..128. | [seifert_circle_count](#seifert_circle_count) |
| `KNOTS.IS_ALTERNATING` | `pd`: Dimensionless crossing labels, four per row; 0..64 crossings, labels 1..128. | [is_alternating](#is_alternating) |
| `KNOTS.KINK_COUNT` | `pd`: Dimensionless crossing labels, four per row; 0..64 crossings, labels 1..128. | [kink_count](#kink_count) |
| `KNOTS.REMOVE_KINKS` | `pd`: Dimensionless crossing labels, four per row; 0..64 crossings, labels 1..128. | [remove_kinks](#remove_kinks) |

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

In the examples below, A1:D3 holds the labels printed in Quick start.
For linking_number use the two-crossing closure specified in that section.
Leave the spill cells empty. Older Excel releases can require an array formula.

### alexander_polynomial

**In plain words:** Gives you the Alexander polynomial, a formula that is the same for the same knot. You need it to tell two knots apart.

**Call:** `=KNOTS.ALEXANDER_POLYNOMIAL(pd)`.

**Inputs:**

| Name | Type and size | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `pd` | Numeric range, c rows and 4 columns | None | PD code: four edge labels for each crossing | 0..20 crossings; labels 1..2c, each twice; planar and oriented; one component only |

**Result:** All values have no unit. One row of numeric cells or exact digit text: low exponent, coefficient count, then coefficients in increasing exponent order in `t`. At most 128 terms.

**Errors:** `#NUM!`: correct the range shape, integer labels, diagram or braid rules in the table. Function limits: The diagram is a link. It has more than 20 crossings. A number is too large for its type. Reduce the problem when a work or arithmetic limit is reached. `#VALUE!`: another binding failure; reload the add-in and report a persistent failure. See [Errors](#errors). Use a diagram with one component and at most 20 crossings.

**Example:**

```excel
=KNOTS.ALEXANDER_POLYNOMIAL(A1:D3)
```
```text
-1  3  1  -1  1
```

**Method:** It builds the Alexander matrix, removes one row and one column, and takes the determinant exactly.

### all_a_state_circles

**In plain words:** Tells you how many circles you get when you smooth every crossing the A way. You need it for the adequacy tests and for the width of the bracket.

**Call:** `=KNOTS.ALL_A_STATE_CIRCLES(pd)`.

**Inputs:**

| Name | Type and size | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `pd` | Numeric range, c rows and 4 columns | None | PD code: four edge labels for each crossing | 0..64 crossings; labels 1..2c, each twice; planar and oriented |

**Result:** All values have no unit. A numeric cell. A whole number. The empty diagram gives 1.

**Errors:** `#NUM!`: correct the range shape, integer labels, diagram or braid rules in the table. `#VALUE!`: another binding failure; reload the add-in and report a persistent failure. See [Errors](#errors).

**Example:**

```excel
=KNOTS.ALL_A_STATE_CIRCLES(A1:D3)
```
```text
2
```

**Method:** It joins the edges of each smoothing and counts the groups.

### all_b_state_circles

**In plain words:** Tells you how many circles you get when you smooth every crossing the B way. You need it together with `all_a_state_circles`.

**Call:** `=KNOTS.ALL_B_STATE_CIRCLES(pd)`.

**Inputs:**

| Name | Type and size | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `pd` | Numeric range, c rows and 4 columns | None | PD code: four edge labels for each crossing | 0..64 crossings; labels 1..2c, each twice; planar and oriented |

**Result:** All values have no unit. A numeric cell. A whole number. The empty diagram gives 1.

**Errors:** `#NUM!`: correct the range shape, integer labels, diagram or braid rules in the table. `#VALUE!`: another binding failure; reload the add-in and report a persistent failure. See [Errors](#errors).

**Example:**

```excel
=KNOTS.ALL_B_STATE_CIRCLES(A1:D3)
```
```text
3
```

**Method:** It joins the edges of each smoothing and counts the groups.

### arf_invariant

**In plain words:** Tells you the Arf invariant of a knot: 0 or 1. You need it to tell apart some knots that other numbers do not separate.

**Call:** `=KNOTS.ARF_INVARIANT(pd)`.

**Inputs:**

| Name | Type and size | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `pd` | Numeric range, c rows and 4 columns | None | PD code: four edge labels for each crossing | 0..20 crossings; labels 1..2c, each twice; planar and oriented; one component only |

**Result:** All values have no unit. A numeric cell. 0 or 1.

**Errors:** `#NUM!`: correct the range shape, integer labels, diagram or braid rules in the table. Function limits: The diagram is a link. It has more than 20 crossings. A number is too large for its type. Reduce the problem when a work or arithmetic limit is reached. `#VALUE!`: another binding failure; reload the add-in and report a persistent failure. See [Errors](#errors). Use a diagram with one component and at most 20 crossings.

**Example:**

```excel
=KNOTS.ARF_INVARIANT(A1:D3)
```
```text
1
```

**Method:** It reads the coefficient of `z` squared in the Conway polynomial, modulo 2.

### braid_closure

**In plain words:** Turns a braid into the diagram of its closed loop. You need it when you have a braid and want a knot invariant.

**Call:** `=KNOTS.BRAID_CLOSURE(b)`.

**Inputs:**

| Name | Type and size | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `b` | Numeric range read row by row | None | Braid word: strand count and signed crossing letters | 2..16 strands; 0..64 nonzero letters; abs(letter) < strands; every strand must take part |

**Result:** All values have no unit. One numeric row: crossing count c, then 4c labels in row order, then c signs (+1 or -1). Reshape the labels to c-by-4 before reuse.

**Errors:** `#NUM!`: correct the range shape, integer labels, diagram or braid rules in the table. Function limits: A strand takes part in no letter, so the closure is not a valid diagram. Reduce the problem when a work or arithmetic limit is reached. `#VALUE!`: another binding failure; reload the add-in and report a persistent failure. See [Errors](#errors). Include every strand in at least one crossing.

**Example:**

```excel
=KNOTS.BRAID_CLOSURE({2,1,1,1})
```
```text
3  4  2  5  1  2  6  3  5  6  4  1  3  1  1  1
```

**Method:** It joins the top of each strand to its bottom and numbers the edges.

### braid_index_lower_bound

**In plain words:** Tells you the least number of strands that a braid needs to make this knot. The true number is this number or more. You need it to judge how complex a knot is.

**Call:** `=KNOTS.BRAID_INDEX_LOWER_BOUND(pd)`.

**Inputs:**

| Name | Type and size | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `pd` | Numeric range, c rows and 4 columns | None | PD code: four edge labels for each crossing | 0..20 crossings; labels 1..2c, each twice; planar and oriented |

**Result:** All values have no unit. A numeric cell. A whole number, at least 1. The unknot gives 1.

**Errors:** `#NUM!`: correct the range shape, integer labels, diagram or braid rules in the table. Function limits: The diagram has more than 20 crossings. The HOMFLY-PT polynomial does not fit its type. Reduce the problem when a work or arithmetic limit is reached. `#VALUE!`: another binding failure; reload the add-in and report a persistent failure. See [Errors](#errors).

**Example:**

```excel
=KNOTS.BRAID_INDEX_LOWER_BOUND(A1:D3)
```
```text
2
```

**Method:** It takes the width of the `v` powers of the HOMFLY-PT polynomial, halves it and adds 1.

### braids_equal

**In plain words:** Tells you if two braid words give the same braid, even when they look different. You need it to compare two words.

**Call:** `=KNOTS.BRAIDS_EQUAL(a, b)`.

**Inputs:**

| Name | Type and size | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `a` | Numeric range read row by row | None | Braid word: strand count and signed crossing letters | 2..16 strands; 0..64 nonzero letters; abs(letter) < strands; both strand counts must agree |
| `b` | Numeric range read row by row | None | Braid word: strand count and signed crossing letters | 2..16 strands; 0..64 nonzero letters; abs(letter) < strands; both strand counts must agree |

**Result:** All values have no unit. Office add-in: a TRUE or FALSE cell. XLL: numeric 0 (false) or 1 (true).

**Errors:** `#NUM!`: correct the range shape, integer labels, diagram or braid rules in the table. Function limits: The two words have different numbers of strands. The work needs more than 4096 letters. Reduce the problem when a work or arithmetic limit is reached. `#VALUE!`: another binding failure; reload the add-in and report a persistent failure. See [Errors](#errors). Use the same strand count for both braids.

**Example:**

```excel
=KNOTS.BRAIDS_EQUAL({2,1,1,1},{2,1,1,1})
```
```text
TRUE
```

**Method:** It reduces the word of `a` inverse followed by `b`, and tests whether the result is the identity.

### burau_matrix

**In plain words:** Gives you the Burau matrix of a braid: a table of polynomials that describes the braid. You need it for algebra work on braids.

**Call:** `=KNOTS.BURAU_MATRIX(b)`.

**Inputs:**

| Name | Type and size | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `b` | Numeric range read row by row | None | Braid word: strand count and signed crossing letters | 2..16 strands; 0..64 nonzero letters; abs(letter) < strands |

**Result:** All values have no unit. One row of strands-squared Laurent rows in matrix row order. Each entry has low exponent, coefficient count, then coefficients in t; at most 128 terms per entry.

**Errors:** `#NUM!`: correct the range shape, integer labels, diagram or braid rules in the table. Function limits: A coefficient or a polynomial is too large for its type. Reduce the problem when a work or arithmetic limit is reached. `#VALUE!`: another binding failure; reload the add-in and report a persistent failure. See [Errors](#errors).

**Example:**

```excel
=KNOTS.BURAU_MATRIX({2,1,1,1})
```
```text
0  4  1  -1  1  -1  1  3  1  -1  1  0  3  1  -1  1  1  2  1  -1
```

**Method:** It multiplies one small matrix for each letter.

### component_count

**In plain words:** Tells you how many separate loops the diagram has. You need it to know if you have a knot (one loop) or a link (more loops).

**Call:** `=KNOTS.COMPONENT_COUNT(pd)`.

**Inputs:**

| Name | Type and size | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `pd` | Numeric range, c rows and 4 columns | None | PD code: four edge labels for each crossing | 0..64 crossings; labels 1..2c, each twice; planar and oriented |

**Result:** All values have no unit. A numeric cell. A whole number: the count of loops. The empty diagram gives 1 (the unknot).

**Errors:** `#NUM!`: correct the range shape, integer labels, diagram or braid rules in the table. `#VALUE!`: another binding failure; reload the add-in and report a persistent failure. See [Errors](#errors).

**Example:**

```excel
=KNOTS.COMPONENT_COUNT(A1:D3)
```
```text
1
```

**Method:** It follows each loop from edge to edge and counts the loops.

### conway_polynomial

**In plain words:** Gives you the Conway polynomial, the same knot formula in another letter. You need it when you want small whole numbers in front of the powers of `z`.

**Call:** `=KNOTS.CONWAY_POLYNOMIAL(pd)`.

**Inputs:**

| Name | Type and size | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `pd` | Numeric range, c rows and 4 columns | None | PD code: four edge labels for each crossing | 0..20 crossings; labels 1..2c, each twice; planar and oriented; one component only |

**Result:** All values have no unit. One row of numeric cells or exact digit text: low exponent, coefficient count, then coefficients in increasing exponent order in `z`. At most 128 terms.

**Errors:** `#NUM!`: correct the range shape, integer labels, diagram or braid rules in the table. Function limits: The diagram is a link. It has more than 20 crossings. A number is too large for its type, or the result has too many terms. Reduce the problem when a work or arithmetic limit is reached. `#VALUE!`: another binding failure; reload the add-in and report a persistent failure. See [Errors](#errors). Use a diagram with one component and at most 20 crossings.

**Example:**

```excel
=KNOTS.CONWAY_POLYNOMIAL(A1:D3)
```
```text
0  3  1  0  1
```

**Method:** It computes the Alexander polynomial and writes it in `z`.

### exponent_sum

**In plain words:** Tells you the number of positive letters minus the number of negative letters of a braid word. You need it as a quick check of a braid.

**Call:** `=KNOTS.EXPONENT_SUM(b)`.

**Inputs:**

| Name | Type and size | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `b` | Numeric range read row by row | None | Braid word: strand count and signed crossing letters | 2..16 strands; 0..64 nonzero letters; abs(letter) < strands |

**Result:** All values have no unit. A numeric cell. A whole number from -64 to 64.

**Errors:** `#NUM!`: correct the range shape, integer labels, diagram or braid rules in the table. `#VALUE!`: another binding failure; reload the add-in and report a persistent failure. See [Errors](#errors).

**Example:**

```excel
=KNOTS.EXPONENT_SUM({2,1,1,1})
```
```text
3
```

**Method:** It counts the letters by sign.

### fox_coloring_count

**In plain words:** Tells you how many ways you can colour the edges with numbers modulo a prime so that the colour rule holds at each crossing. You need it to tell knots apart.

**Call:** `=KNOTS.FOX_COLORING_COUNT(pd, p)`.

**Inputs:**

| Name | Type and size | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `pd` | Numeric range, c rows and 4 columns | None | PD code: four edge labels for each crossing | 0..64 crossings; labels 1..2c, each twice; planar and oriented |
| `p` | Numeric cell or scalar constant | None | Prime colour modulus | Prime in 2..65535 |

**Result:** All values have no unit. A numeric cell or exact decimal digit text for a large integer. A whole number. It includes the colourings that use one colour only. The unknot gives `p`.

**Errors:** `#NUM!`: correct the range shape, integer labels, diagram or braid rules in the table. Function limits: `p` is not a prime below 65536. The count does not fit its type. Reduce the problem when a work or arithmetic limit is reached. `#VALUE!`: another binding failure; reload the add-in and report a persistent failure. See [Errors](#errors). Use a prime modulus from 2 to 65535.

**Example:**

```excel
=KNOTS.FOX_COLORING_COUNT(A1:D3,3)
```
```text
9
```

**Method:** It solves the colour rule as a set of linear equations modulo `p`.

### fox_coloring_count_mod

**In plain words:** Tells you the same count for any modulus, not only a prime. You need it when you work modulo 4, 6 or 9.

**Call:** `=KNOTS.FOX_COLORING_COUNT_MOD(pd, n)`.

**Inputs:**

| Name | Type and size | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `pd` | Numeric range, c rows and 4 columns | None | PD code: four edge labels for each crossing | 0..64 crossings; labels 1..2c, each twice; planar and oriented |
| `n` | Numeric cell or scalar constant | None | Colour modulus | Integer in 2..65535 |

**Result:** All values have no unit. A numeric cell or exact decimal digit text for a large integer. A whole number. It includes the colourings that use one colour only. The unknot gives `n`.

**Errors:** `#NUM!`: correct the range shape, integer labels, diagram or braid rules in the table. Function limits: `n` is outside the range 2 to 65535. The count does not fit its type. Reduce the problem when a work or arithmetic limit is reached. `#VALUE!`: another binding failure; reload the add-in and report a persistent failure. See [Errors](#errors). Use an integer modulus from 2 to 65535.

**Example:**

```excel
=KNOTS.FOX_COLORING_COUNT_MOD(A1:D3,6)
```
```text
18
```

**Method:** It reduces the equations for each prime power of `n` and combines the results.

### handle_reduce

**In plain words:** Makes a braid word shorter without a change of the braid. You need it when you want a simpler word.

**Call:** `=KNOTS.HANDLE_REDUCE(b)`.

**Inputs:**

| Name | Type and size | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `b` | Numeric range read row by row | None | Braid word: strand count and signed crossing letters | 2..16 strands; 0..64 nonzero letters; abs(letter) < strands |

**Result:** All values have no unit. One numeric row: strand count, letter count, then signed letters. Remove the letter-count cell before reuse as a braid input.

**Errors:** `#NUM!`: correct the range shape, integer labels, diagram or braid rules in the table. Function limits: The work needs more than 4096 letters. The result has more than 64 letters. Reduce the problem when a work or arithmetic limit is reached. `#VALUE!`: another binding failure; reload the add-in and report a persistent failure. See [Errors](#errors).

**Example:**

```excel
=KNOTS.HANDLE_REDUCE({2,1,1,1})
```
```text
2  3  1  1  1
```

**Method:** It uses Dehornoy handle reduction: it removes handles one at a time.

### homfly_polynomial

**In plain words:** Gives you the HOMFLY-PT polynomial, a formula with two letters. It holds more than the Jones and Alexander formulas. You need it for a fine test of two knots.

**Call:** `=KNOTS.HOMFLY_POLYNOMIAL(pd)`.

**Inputs:**

| Name | Type and size | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `pd` | Numeric range, c rows and 4 columns | None | PD code: four edge labels for each crossing | 0..20 crossings; labels 1..2c, each twice; planar and oriented |

**Result:** All values have no unit. Office add-in: one row of 2048 coefficients (numbers or digit text), in v=-32..31 order, with z=-12..19 inside each v group. XLL: nonzero term count, then (v exponent, z exponent, coefficient) triples in that order.

**Errors:** `#NUM!`: correct the range shape, integer labels, diagram or braid rules in the table. Function limits: The diagram has more than 20 crossings. A coefficient is too large. A power is outside the range. Reduce the problem when a work or arithmetic limit is reached. `#VALUE!`: another binding failure; reload the add-in and report a persistent failure. See [Errors](#errors).

**Example:**

```excel
=KNOTS.HOMFLY_POLYNOMIAL(A1:D3)
```
```text
0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  2  0  1  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  -1  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0  0
```

**Method:** It uses the skein rule: it changes a crossing and smooths it, step by step.

### is_alternating

**In plain words:** Tells you if the string goes over, under, over, under all along each loop. You need it because alternating knots have simpler rules.

**Call:** `=KNOTS.IS_ALTERNATING(pd)`.

**Inputs:**

| Name | Type and size | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `pd` | Numeric range, c rows and 4 columns | None | PD code: four edge labels for each crossing | 0..64 crossings; labels 1..2c, each twice; planar and oriented |

**Result:** All values have no unit. Office add-in: a TRUE or FALSE cell. XLL: numeric 0 (false) or 1 (true).

**Errors:** `#NUM!`: correct the range shape, integer labels, diagram or braid rules in the table. `#VALUE!`: another binding failure; reload the add-in and report a persistent failure. See [Errors](#errors).

**Example:**

```excel
=KNOTS.IS_ALTERNATING(A1:D3)
```
```text
TRUE
```

**Method:** It follows each loop and checks that each crossing swaps over and under.

### is_fox_colorable

**In plain words:** Tells you if a diagram has a colouring with at least two different colours modulo `n`. You need it for a quick yes or no.

**Call:** `=KNOTS.IS_FOX_COLORABLE(pd, n)`.

**Inputs:**

| Name | Type and size | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `pd` | Numeric range, c rows and 4 columns | None | PD code: four edge labels for each crossing | 0..64 crossings; labels 1..2c, each twice; planar and oriented |
| `n` | Numeric cell or scalar constant | None | Colour modulus | Integer in 2..65535 |

**Result:** All values have no unit. Office add-in: a TRUE or FALSE cell. XLL: numeric 0 (false) or 1 (true).

**Errors:** `#NUM!`: correct the range shape, integer labels, diagram or braid rules in the table. Function limits: `n` is outside the range 2 to 65535. Reduce the problem when a work or arithmetic limit is reached. `#VALUE!`: another binding failure; reload the add-in and report a persistent failure. See [Errors](#errors). Use an integer modulus from 2 to 65535.

**Example:**

```excel
=KNOTS.IS_FOX_COLORABLE(A1:D3,6)
```
```text
TRUE
```

**Method:** It compares the number of colourings with the number of one-colour ones.

### is_minus_adequate

**In plain words:** Tells you if a diagram passes the minus adequacy test. It is the same test with the other smoothing. You need it together with `is_plus_adequate`.

**Call:** `=KNOTS.IS_MINUS_ADEQUATE(pd)`.

**Inputs:**

| Name | Type and size | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `pd` | Numeric range, c rows and 4 columns | None | PD code: four edge labels for each crossing | 0..64 crossings; labels 1..2c, each twice; planar and oriented |

**Result:** All values have no unit. Office add-in: a TRUE or FALSE cell. XLL: numeric 0 (false) or 1 (true).

**Errors:** `#NUM!`: correct the range shape, integer labels, diagram or braid rules in the table. `#VALUE!`: another binding failure; reload the add-in and report a persistent failure. See [Errors](#errors).

**Example:**

```excel
=KNOTS.IS_MINUS_ADEQUATE(A1:D3)
```
```text
TRUE
```

**Method:** It smooths each crossing the B way, and tests that the two arcs at each crossing lie on different circles.

### is_plus_adequate

**In plain words:** Tells you if a diagram passes the plus adequacy test. A diagram that passes it shows its crossing count in the Jones polynomial. You need it to know how good a diagram is.

**Call:** `=KNOTS.IS_PLUS_ADEQUATE(pd)`.

**Inputs:**

| Name | Type and size | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `pd` | Numeric range, c rows and 4 columns | None | PD code: four edge labels for each crossing | 0..64 crossings; labels 1..2c, each twice; planar and oriented |

**Result:** All values have no unit. Office add-in: a TRUE or FALSE cell. XLL: numeric 0 (false) or 1 (true).

**Errors:** `#NUM!`: correct the range shape, integer labels, diagram or braid rules in the table. `#VALUE!`: another binding failure; reload the add-in and report a persistent failure. See [Errors](#errors).

**Example:**

```excel
=KNOTS.IS_PLUS_ADEQUATE(A1:D3)
```
```text
TRUE
```

**Method:** It smooths each crossing the A way, and tests that the two arcs at each crossing lie on different circles.

### is_tricolorable

**In plain words:** Tells you if a diagram can be coloured with three colours and at least two different colours. You need it to prove that a knot is not the unknot.

**Call:** `=KNOTS.IS_TRICOLORABLE(pd)`.

**Inputs:**

| Name | Type and size | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `pd` | Numeric range, c rows and 4 columns | None | PD code: four edge labels for each crossing | 0..64 crossings; labels 1..2c, each twice; planar and oriented |

**Result:** All values have no unit. Office add-in: a TRUE or FALSE cell. XLL: numeric 0 (false) or 1 (true).

**Errors:** `#NUM!`: correct the range shape, integer labels, diagram or braid rules in the table. `#VALUE!`: another binding failure; reload the add-in and report a persistent failure. See [Errors](#errors).

**Example:**

```excel
=KNOTS.IS_TRICOLORABLE(A1:D3)
```
```text
TRUE
```

**Method:** It checks for a colouring modulo 3 that is not constant.

### is_trivial_braid

**In plain words:** Tells you if a braid does nothing, so that it is the same as no crossings at all. You need it to test a long word.

**Call:** `=KNOTS.IS_TRIVIAL_BRAID(b)`.

**Inputs:**

| Name | Type and size | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `b` | Numeric range read row by row | None | Braid word: strand count and signed crossing letters | 2..16 strands; 0..64 nonzero letters; abs(letter) < strands |

**Result:** All values have no unit. Office add-in: a TRUE or FALSE cell. XLL: numeric 0 (false) or 1 (true).

**Errors:** `#NUM!`: correct the range shape, integer labels, diagram or braid rules in the table. Function limits: The work needs more than 4096 letters. Correct the modulus, component indices or strand counts where applicable. Reduce the problem when a work or arithmetic limit is reached. `#VALUE!`: another binding failure; reload the add-in and report a persistent failure. See [Errors](#errors).

**Example:**

```excel
=KNOTS.IS_TRIVIAL_BRAID({2,1,1,1})
```
```text
FALSE
```

**Method:** It reduces the word by handle reduction and tests whether no letters stay.

### jones_polynomial

**In plain words:** Gives you the Jones polynomial, a well known knot formula. You need it to tell a knot from its mirror image, and to tell many knots apart.

**Call:** `=KNOTS.JONES_POLYNOMIAL(pd)`.

**Inputs:**

| Name | Type and size | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `pd` | Numeric range, c rows and 4 columns | None | PD code: four edge labels for each crossing | 0..24 crossings; labels 1..2c, each twice; planar and oriented |

**Result:** All values have no unit. One row of numeric cells or exact digit text: low exponent, coefficient count, then coefficients in increasing exponent order in `s = t^(1/2)`. At most 128 terms.

**Errors:** `#NUM!`: correct the range shape, integer labels, diagram or braid rules in the table. Function limits: The diagram has more than 24 crossings. A number is too large, or the result has too many terms. Reduce the problem when a work or arithmetic limit is reached. `#VALUE!`: another binding failure; reload the add-in and report a persistent failure. See [Errors](#errors).

**Example:**

```excel
=KNOTS.JONES_POLYNOMIAL(A1:D3)
```
```text
2  7  1  0  0  0  1  0  -1
```

**Method:** It computes the bracket and multiplies it by a factor that uses the writhe.

### kauffman_bracket

**In plain words:** Gives you the Kauffman bracket, a raw formula that you make from the diagram. You need it as the first step of the Jones polynomial.

**Call:** `=KNOTS.KAUFFMAN_BRACKET(pd)`.

**Inputs:**

| Name | Type and size | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `pd` | Numeric range, c rows and 4 columns | None | PD code: four edge labels for each crossing | 0..24 crossings; labels 1..2c, each twice; planar and oriented |

**Result:** All values have no unit. One row of numeric cells or exact digit text: low exponent, coefficient count, then coefficients in increasing exponent order in `A`. At most 128 terms.

**Errors:** `#NUM!`: correct the range shape, integer labels, diagram or braid rules in the table. Function limits: The diagram has more than 24 crossings. A number is too large, or the result has too many terms. Reduce the problem when a work or arithmetic limit is reached. `#VALUE!`: another binding failure; reload the add-in and report a persistent failure. See [Errors](#errors).

**Example:**

```excel
=KNOTS.KAUFFMAN_BRACKET(A1:D3)
```
```text
-7  13  1  0  0  0  -1  0  0  0  0  0  0  0  -1
```

**Method:** It sums over all smoothings of all crossings. That is 2 to the power of the crossing count states.

### kink_count

**In plain words:** Tells you how many small twists a diagram has. You need it to see if you can make the diagram simpler.

**Call:** `=KNOTS.KINK_COUNT(pd)`.

**Inputs:**

| Name | Type and size | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `pd` | Numeric range, c rows and 4 columns | None | PD code: four edge labels for each crossing | 0..64 crossings; labels 1..2c, each twice; planar and oriented |

**Result:** All values have no unit. A numeric cell. A whole number.

**Errors:** `#NUM!`: correct the range shape, integer labels, diagram or braid rules in the table. `#VALUE!`: another binding failure; reload the add-in and report a persistent failure. See [Errors](#errors).

**Example:**

```excel
=KNOTS.KINK_COUNT(A1:D3)
```
```text
0
```

**Method:** It looks for a crossing whose two edges join each other.

### knot_determinant

**In plain words:** Gives you one whole number of a knot. You need it as a quick test: different numbers mean different knots.

**Call:** `=KNOTS.KNOT_DETERMINANT(pd)`.

**Inputs:**

| Name | Type and size | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `pd` | Numeric range, c rows and 4 columns | None | PD code: four edge labels for each crossing | 0..20 crossings; labels 1..2c, each twice; planar and oriented; one component only |

**Result:** All values have no unit. A numeric cell or exact decimal digit text for a large integer. A whole number. The unknot gives 1.

**Errors:** `#NUM!`: correct the range shape, integer labels, diagram or braid rules in the table. Function limits: The diagram is a link. It has more than 20 crossings. The number is too large for its type. Reduce the problem when a work or arithmetic limit is reached. `#VALUE!`: another binding failure; reload the add-in and report a persistent failure. See [Errors](#errors). Use a diagram with one component and at most 20 crossings.

**Example:**

```excel
=KNOTS.KNOT_DETERMINANT(A1:D3)
```
```text
3
```

**Method:** It takes the absolute value of the Alexander polynomial at -1.

### linking_number

**In plain words:** Tells you how many times two loops of a link wind around each other. You need it when a link has two or more loops.

**Call:** `=KNOTS.LINKING_NUMBER(pd, i, j)`.

**Inputs:**

| Name | Type and size | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `pd` | Numeric range, c rows and 4 columns | None | PD code: four edge labels for each crossing | 0..64 crossings; labels 1..2c, each twice; planar and oriented |
| `i` | Numeric cell or scalar constant | None | First component index | Integer from 0 to component_count(pd)-1; i and j differ |
| `j` | Numeric cell or scalar constant | None | Second component index | Integer from 0 to component_count(pd)-1; i and j differ |

**Result:** All values have no unit. A numeric cell. A whole number: half the sum of the signs of the crossings between the two loops.

**Errors:** `#NUM!`: correct the range shape, integer labels, diagram or braid rules in the table. Function limits: `i` is not below the loop count. `j` is not below the loop count, or `j` equals `i`. Reduce the problem when a work or arithmetic limit is reached. `#VALUE!`: another binding failure; reload the add-in and report a persistent failure. See [Errors](#errors). Choose two different component indices below the component count.

**Example:**

```excel
=KNOTS.LINKING_NUMBER(A1:D2,0,1)
```
```text
1
```
For this example only, set A1:D2 from `=KNOTS.BRAID_CLOSURE({2,1,1})` and use A1:D2 in the formula.

**Method:** It adds the signs of the crossings that join loop `i` and loop `j`, and halves the sum.

### mirror

**In plain words:** Gives you the mirror image of a diagram. You need it to test if a knot is the same as its mirror image.

**Call:** `=KNOTS.MIRROR(pd)`.

**Inputs:**

| Name | Type and size | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `pd` | Numeric range, c rows and 4 columns | None | PD code: four edge labels for each crossing | 0..64 crossings; labels 1..2c, each twice; planar and oriented |

**Result:** All values have no unit. One numeric row: crossing count c, then 4c labels in row order, then c signs (+1 or -1). Reshape the labels to c-by-4 before reuse.

**Errors:** `#NUM!`: correct the range shape, integer labels, diagram or braid rules in the table. `#VALUE!`: another binding failure; reload the add-in and report a persistent failure. See [Errors](#errors).

**Example:**

```excel
=KNOTS.MIRROR(A1:D3)
```
```text
3  1  4  2  5  5  2  6  3  3  6  4  1  -1  -1  -1
```

**Method:** It swaps the over and under strand at each crossing.

### remove_kinks

**In plain words:** Removes all small twists from a diagram. You need it as a first step, because a diagram with fewer crossings runs faster in the other functions.

**Call:** `=KNOTS.REMOVE_KINKS(pd)`.

**Inputs:**

| Name | Type and size | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `pd` | Numeric range, c rows and 4 columns | None | PD code: four edge labels for each crossing | 0..64 crossings; labels 1..2c, each twice; planar and oriented |

**Result:** All values have no unit. One numeric row: crossing count c, then 4c labels in row order, then c signs (+1 or -1). Reshape the labels to c-by-4 before reuse. The last cell is the count of dropped crossing-free circles, less one for an empty result. It is not the number of removed kinks.

**Errors:** `#NUM!`: correct the range shape, integer labels, diagram or braid rules in the table. Function limits: A smoothing in the work does not give a valid diagram. Reduce the problem when a work or arithmetic limit is reached. `#VALUE!`: another binding failure; reload the add-in and report a persistent failure. See [Errors](#errors). Supply a valid oriented diagram whose kink smoothings remain valid.

**Example:**

```excel
=KNOTS.REMOVE_KINKS(A1:D3)
```
```text
3  4  2  5  1  2  6  3  5  6  4  1  3  1  1  1  0
```

**Method:** It smooths the crossing of each kink, one at a time, until none is left.

### seifert_circle_count

**In plain words:** Tells you how many circles you get when you smooth every crossing along the direction of the string. You need it for questions about the genus and the braid index.

**Call:** `=KNOTS.SEIFERT_CIRCLE_COUNT(pd)`.

**Inputs:**

| Name | Type and size | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `pd` | Numeric range, c rows and 4 columns | None | PD code: four edge labels for each crossing | 0..64 crossings; labels 1..2c, each twice; planar and oriented |

**Result:** All values have no unit. A numeric cell. A whole number: the count of circles. The empty diagram gives 1.

**Errors:** `#NUM!`: correct the range shape, integer labels, diagram or braid rules in the table. `#VALUE!`: another binding failure; reload the add-in and report a persistent failure. See [Errors](#errors).

**Example:**

```excel
=KNOTS.SEIFERT_CIRCLE_COUNT(A1:D3)
```
```text
2
```

**Method:** It joins the edges that meet at each smoothed crossing and counts the groups.

### sigma_compare

**In plain words:** Tells you which of two braids is smaller in the Dehornoy order. You need it to sort braids.

**Call:** `=KNOTS.SIGMA_COMPARE(a, b)`.

**Inputs:**

| Name | Type and size | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `a` | Numeric range read row by row | None | Braid word: strand count and signed crossing letters | 2..16 strands; 0..64 nonzero letters; abs(letter) < strands; both strand counts must agree |
| `b` | Numeric range read row by row | None | Braid word: strand count and signed crossing letters | 2..16 strands; 0..64 nonzero letters; abs(letter) < strands; both strand counts must agree |

**Result:** All values have no unit. A numeric cell. -1 means less, 0 means equal, 1 means greater.

**Errors:** `#NUM!`: correct the range shape, integer labels, diagram or braid rules in the table. Function limits: The two words have different numbers of strands. The work needs more than 4096 letters. Reduce the problem when a work or arithmetic limit is reached. `#VALUE!`: another binding failure; reload the add-in and report a persistent failure. See [Errors](#errors). Use the same strand count for both braids.

**Example:**

```excel
=KNOTS.SIGMA_COMPARE({2,1,1,1},{2,1,1,1})
```
```text
0
```

**Method:** It reduces `a` inverse followed by `b` and reads the sign of the first letter of the result.

### writhe

**In plain words:** Tells you the sum of the signs of all crossings. It shows how much the diagram twists. You need it to turn a bracket into a Jones polynomial.

**Call:** `=KNOTS.WRITHE(pd)`.

**Inputs:**

| Name | Type and size | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `pd` | Numeric range, c rows and 4 columns | None | PD code: four edge labels for each crossing | 0..64 crossings; labels 1..2c, each twice; planar and oriented |

**Result:** All values have no unit. A numeric cell. A whole number (positive, zero or negative).

**Errors:** `#NUM!`: correct the range shape, integer labels, diagram or braid rules in the table. `#VALUE!`: another binding failure; reload the add-in and report a persistent failure. See [Errors](#errors).

**Example:**

```excel
=KNOTS.WRITHE(A1:D3)
```
```text
3
```

**Method:** It adds the sign of each crossing.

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
The XLL uses #NUM! for invalid input and unavailable values, and #VALUE! for other C failures. It has no Office hover detail. An occupied spill range prevents an array result from being placed; clear neighbouring cells.

## Number types

Excel numeric cells use double precision. There is no single precision mode.
The Office add-in returns exact digit text outside the safe integer range, ±(2^53-1).
The XLL returns double values and can round larger integers. Do not convert exact digit text to a number.
XLL HOMFLY-PT results contain nonzero triples; Office results contain all 2048 coefficients.

## Accuracy

The core comparisons use exact integers: the largest error is zero.
Office replay checks the encoded results through the WebAssembly binding.
The XLL harness checks results through the native exports. These checks do not
bound Excel display rounding or XLL double conversion above 2^53.
No calculation speed comparison has been measured.

## Release notes

The bindings are supplied in this checkout. They have no registry package.
- **Unreleased in the changelog:** C and WebAssembly interfaces. These interfaces
  support the MATLAB and Excel calls in this checkout.
- **0.1.0 core:** diagram counts, braid operations, knot polynomials, colourings
  and diagram changes. These functions are available through the bindings.

Read the [full changelog](https://github.com/ricemath/ricemath-knots/blob/main/CHANGELOG.md).

## Help

Report a problem on the [issues page](https://github.com/ricemath/ricemath-knots/issues).

## Technical notes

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

Host tools are installed outside the repository, without changing runtime
dependencies. The owner can install them with:

```sh
npm install --prefix ~/.local/share/ricemath-js-tools typescript eslint typescript-eslint prettier @types/node
export PATH="$HOME/.local/share/ricemath-js-tools/node_modules/.bin:$PATH"
```

Run `nice -n 10 tools/gate.sh` from the checkout. Its Excel steps check:

- Generated `functions.json` against JSDoc.
- `tsc --strict --noEmit` for the wrappers and Node tests.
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

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-knots/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-knots/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
