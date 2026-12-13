# KNOTS functions, for Excel

**Languages:** [Rust](https://github.com/ricemath/ricemath-knots/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-knots/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-knots/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-knots/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-knots/blob/main/docs/c-api.md) | [R (under construction)](https://github.com/ricemath/ricemath-knots/blob/main/docs/pages/under-construction.md#r) | [Perl](https://github.com/ricemath/ricemath-knots/blob/main/docs/perl.md) | [Java (under construction)](https://github.com/ricemath/ricemath-knots/blob/main/docs/pages/under-construction.md#java) | [Ada (under construction)](https://github.com/ricemath/ricemath-knots/blob/main/docs/pages/under-construction.md#ada) | [Kotlin (under construction)](https://github.com/ricemath/ricemath-knots/blob/main/docs/pages/under-construction.md#kotlin) | [Fortran (under construction)](https://github.com/ricemath/ricemath-knots/blob/main/docs/pages/under-construction.md#fortran) | [MATLAB and Octave](https://github.com/ricemath/ricemath-knots/blob/main/docs/matlab.md) | [C# and .NET (under construction)](https://github.com/ricemath/ricemath-knots/blob/main/docs/pages/under-construction.md#csharp) | [Excel](https://github.com/ricemath/ricemath-knots/blob/main/docs/excel.md) | [PHP (under construction)](https://github.com/ricemath/ricemath-knots/blob/main/docs/pages/under-construction.md#php) | [Swift (under construction)](https://github.com/ricemath/ricemath-knots/blob/main/docs/pages/under-construction.md#swift) | [Visual Basic (under construction)](https://github.com/ricemath/ricemath-knots/blob/main/docs/pages/under-construction.md#vb)

`ricemath-knots` is a library that answers questions about knots. Take a piece of string and tie a knot in it. Join the two ends. You now have a closed loop with a knot in it. You describe the loop as a list of crossings, in cells. The library returns exact whole numbers and formulas (called invariants) that stay the same for the same knot. In Excel you type a formula such as `=KNOTS.KNOT_DETERMINANT(A1:D3)`.

Words to know: a **PD code** is a list of crossings, with four edge labels in each row. A **braid** is several strands that go up and cross each other. A **Laurent polynomial** is a sum of powers of a letter that may have negative powers.

## Install

The functions are in this repository only. They are not in AppSource or a registry. Two ways to get them exist. Choose one. Load only one, because both register the names `KNOTS.<ID>`.

- **Office add-in (Office.js):** choose it for Excel on the web, on Mac, or on Windows, where custom functions work. It needs a small local web server. The steps are below.
- **XLL:** choose it for 64-bit Excel for Windows desktop only. It is one file and needs no web server. It is not code-signed. See [the XLL page](https://github.com/ricemath/ricemath-knots/blob/main/docs/excel-xll.md) for its build and install steps.

### Install the Office add-in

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

Put the labels of a trefoil (the simplest knot, three crossings) in cells `A1:D3`. The page examples use the labels that `=KNOTS.BRAID_CLOSURE({2,1,1,1})` gives, cut into rows of four. The `F1:I2` cells hold the labels of two linked loops. The `K1:N1` cells hold one loop with a curl. Then type a formula in any cell.

A formula that gets a result:

<!-- example: quick1 -->
```text
=KNOTS.KNOT_DETERMINANT(A1:D3)
3
```

A formula that shows an error (4 is not a prime):

<!-- example: quick-error -->
```text
=KNOTS.FOX_COLORING_COUNT(A1:D3,4)
#NUM!: p: must be a prime below 2^16
```

## Functions

All inputs and results are dimensionless. Excel numbers are double precision; there is no single precision mode. The `pd` range has four labels in each row, one row for each crossing. Labels are whole numbers 1 to 128, each used twice, and the diagram must be planar. An empty cell is not an empty diagram. A braid range is read row by row: the strand count (2 to 16), then 0 to 64 nonzero letters with absolute value below the strand count. You can type a braid as an array constant, for example `{2,1,1,1}`. Loop numbers start at zero. Bracket and Jones accept 24 crossings. Alexander, Conway, determinant and HOMFLY-PT accept 20; the others accept 64. Functions for knots only reject links.

A result with many cells spills to the right: keep the cells on the right empty. Older Excel may need an array formula. Commas in the formulas assume an English locale. A Laurent polynomial row holds the low exponent, the number of coefficients, then the coefficients. The variable is A for the bracket, s = t^(1/2) for Jones, t for Alexander and Burau, and z for Conway.

Index of the functions:

- [`KNOTS.COMPONENT_COUNT`](#component_count)
- [`KNOTS.WRITHE`](#writhe)
- [`KNOTS.LINKING_NUMBER`](#linking_number)
- [`KNOTS.SEIFERT_CIRCLE_COUNT`](#seifert_circle_count)
- [`KNOTS.BRAID_CLOSURE`](#braid_closure)
- [`KNOTS.EXPONENT_SUM`](#exponent_sum)
- [`KNOTS.HANDLE_REDUCE`](#handle_reduce)
- [`KNOTS.IS_TRIVIAL_BRAID`](#is_trivial_braid)
- [`KNOTS.BRAIDS_EQUAL`](#braids_equal)
- [`KNOTS.SIGMA_COMPARE`](#sigma_compare)
- [`KNOTS.BURAU_MATRIX`](#burau_matrix)
- [`KNOTS.ALEXANDER_POLYNOMIAL`](#alexander_polynomial)
- [`KNOTS.CONWAY_POLYNOMIAL`](#conway_polynomial)
- [`KNOTS.KNOT_DETERMINANT`](#knot_determinant)
- [`KNOTS.ARF_INVARIANT`](#arf_invariant)
- [`KNOTS.KAUFFMAN_BRACKET`](#kauffman_bracket)
- [`KNOTS.JONES_POLYNOMIAL`](#jones_polynomial)
- [`KNOTS.HOMFLY_POLYNOMIAL`](#homfly_polynomial)
- [`KNOTS.BRAID_INDEX_LOWER_BOUND`](#braid_index_lower_bound)
- [`KNOTS.IS_ALTERNATING`](#is_alternating)
- [`KNOTS.KINK_COUNT`](#kink_count)
- [`KNOTS.REMOVE_KINKS`](#remove_kinks)
- [`KNOTS.MIRROR`](#mirror)
- [`KNOTS.IS_PLUS_ADEQUATE`](#is_plus_adequate)
- [`KNOTS.IS_MINUS_ADEQUATE`](#is_minus_adequate)
- [`KNOTS.ALL_A_STATE_CIRCLES`](#all_a_state_circles)
- [`KNOTS.ALL_B_STATE_CIRCLES`](#all_b_state_circles)
- [`KNOTS.FOX_COLORING_COUNT`](#fox_coloring_count)
- [`KNOTS.FOX_COLORING_COUNT_MOD`](#fox_coloring_count_mod)
- [`KNOTS.IS_FOX_COLORABLE`](#is_fox_colorable)
- [`KNOTS.IS_TRICOLORABLE`](#is_tricolorable)

### `COMPONENT_COUNT`

**In plain words:** Tells you how many separate loops the diagram has. You need it to know if you have a knot (one loop) or a link (more loops).

- **Call:** `=KNOTS.COMPONENT_COUNT(pd)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `pd` | cell range of numbers | none | PD code: four edge labels in each row, one row for each crossing. | 0 to 64 rows; labels are whole numbers 1 to 128; each label twice; the cells must hold numbers, not text |

- **Result:** A whole number: the count of loops. The empty diagram gives 1 (the unknot). one cell: a number; a yes-or-no answer is `TRUE` or `FALSE`. No unit.
- **Errors:**
  - The core does not fail on a valid input. A bad cell range gives `#NUM!`: check that the cells hold numbers and follow the limits above.
- **Example:** with the labels of the page examples (see [Quick start](#quick-start)):

<!-- example: COMPONENT_COUNT -->
```text
=KNOTS.COMPONENT_COUNT(A1:D3)
1
```

- **Method:** It follows each loop from edge to edge and counts the loops.

### `WRITHE`

**In plain words:** Tells you the sum of the signs of all crossings. It shows how much the diagram twists. You need it to turn a bracket into a Jones polynomial.

- **Call:** `=KNOTS.WRITHE(pd)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `pd` | cell range of numbers | none | PD code: four edge labels in each row, one row for each crossing. | 0 to 64 rows; labels are whole numbers 1 to 128; each label twice; the cells must hold numbers, not text |

- **Result:** A whole number (positive, zero or negative). one cell: a number; a yes-or-no answer is `TRUE` or `FALSE`. No unit.
- **Errors:**
  - The core does not fail on a valid input. A bad cell range gives `#NUM!`: check that the cells hold numbers and follow the limits above.
- **Example:** with the labels of the page examples (see [Quick start](#quick-start)):

<!-- example: WRITHE -->
```text
=KNOTS.WRITHE(A1:D3)
3
```

- **Method:** It adds the sign of each crossing.

### `LINKING_NUMBER`

**In plain words:** Tells you how many times two loops of a link wind around each other. You need it when a link has two or more loops.

- **Call:** `=KNOTS.LINKING_NUMBER(pd, i, j)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `pd` | cell range of numbers | none | PD code: four edge labels in each row, one row for each crossing. | 0 to 64 rows; labels are whole numbers 1 to 128; each label twice; the cells must hold numbers, not text |
| `i` | number | none | Zero-based number of a loop. | below the loop count; `i` and `j` differ |
| `j` | number | none | Zero-based number of a loop. | below the loop count; `i` and `j` differ |

- **Result:** A whole number: half the sum of the signs of the crossings between the two loops. one cell: a number; a yes-or-no answer is `TRUE` or `FALSE`. No unit.
- **Errors:**
  - `i` is not below the loop count. `j` is not below the loop count, or `j` equals `i`.
  The cell shows `#NUM!` (the input breaks a limit, or the core has no value). Correct the range, or use a smaller diagram.
- **Example:** with the labels of the page examples (see [Quick start](#quick-start)):

<!-- example: LINKING_NUMBER -->
```text
=KNOTS.LINKING_NUMBER(F1:I2,0,1)
1
```

- **Method:** It adds the signs of the crossings that join loop `i` and loop `j`, and halves the sum.

### `SEIFERT_CIRCLE_COUNT`

**In plain words:** Tells you how many circles you get when you smooth every crossing along the direction of the string. You need it for questions about the genus and the braid index.

- **Call:** `=KNOTS.SEIFERT_CIRCLE_COUNT(pd)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `pd` | cell range of numbers | none | PD code: four edge labels in each row, one row for each crossing. | 0 to 64 rows; labels are whole numbers 1 to 128; each label twice; the cells must hold numbers, not text |

- **Result:** A whole number: the count of circles. The empty diagram gives 1. one cell: a number; a yes-or-no answer is `TRUE` or `FALSE`. No unit.
- **Errors:**
  - The core does not fail on a valid input. A bad cell range gives `#NUM!`: check that the cells hold numbers and follow the limits above.
- **Example:** with the labels of the page examples (see [Quick start](#quick-start)):

<!-- example: SEIFERT_CIRCLE_COUNT -->
```text
=KNOTS.SEIFERT_CIRCLE_COUNT(A1:D3)
2
```

- **Method:** It joins the edges that meet at each smoothed crossing and counts the groups.

### `BRAID_CLOSURE`

**In plain words:** Turns a braid into the diagram of its closed loop. You need it when you have a braid and want a knot invariant.

- **Call:** `=KNOTS.BRAID_CLOSURE(b)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `b` | cell range of numbers | none | Braid word, read row by row: the strand count, then the letters. | 2 to 16 strands; 0 to 64 nonzero letters with absolute value below the strand count |

- **Result:** A PD code of the closure. one row of cells: the crossing count n, then 4n labels row by row, then n signs. The row spills to the right. No unit.
- **Errors:**
  - A strand takes part in no letter, so the closure is not a valid diagram.
  The cell shows `#NUM!` (the input breaks a limit, or the core has no value). Correct the range, or use a smaller diagram.
- **Example:** with the labels of the page examples (see [Quick start](#quick-start)):

<!-- example: BRAID_CLOSURE -->
```text
=KNOTS.BRAID_CLOSURE({2,1,1,1})
3  4  2  5  1  2  6  3  5  6  4  1  3  1  1  1
```

- **Method:** It joins the top of each strand to its bottom and numbers the edges.

### `EXPONENT_SUM`

**In plain words:** Tells you the number of positive letters minus the number of negative letters of a braid word. You need it as a quick check of a braid.

- **Call:** `=KNOTS.EXPONENT_SUM(b)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `b` | cell range of numbers | none | Braid word, read row by row: the strand count, then the letters. | 2 to 16 strands; 0 to 64 nonzero letters with absolute value below the strand count |

- **Result:** A whole number from -64 to 64. one cell: a number; a yes-or-no answer is `TRUE` or `FALSE`. No unit.
- **Errors:**
  - The core does not fail on a valid input. A bad cell range gives `#NUM!`: check that the cells hold numbers and follow the limits above.
- **Example:** with the labels of the page examples (see [Quick start](#quick-start)):

<!-- example: EXPONENT_SUM -->
```text
=KNOTS.EXPONENT_SUM({2,1,1,1})
3
```

- **Method:** It counts the letters by sign.

### `HANDLE_REDUCE`

**In plain words:** Makes a braid word shorter without a change of the braid. You need it when you want a simpler word.

- **Call:** `=KNOTS.HANDLE_REDUCE(b)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `b` | cell range of numbers | none | Braid word, read row by row: the strand count, then the letters. | 2 to 16 strands; 0 to 64 nonzero letters with absolute value below the strand count |

- **Result:** A new braid word with the same number of strands. one row of cells: strand count, letter count, then the letters. No unit.
- **Errors:**
  - The work needs more than 4096 letters. The result has more than 64 letters.
  The cell shows `#NUM!` (the input breaks a limit, or the core has no value). Correct the range, or use a smaller diagram.
- **Example:** with the labels of the page examples (see [Quick start](#quick-start)):

<!-- example: HANDLE_REDUCE -->
```text
=KNOTS.HANDLE_REDUCE({2,1,1,1})
2  3  1  1  1
```

- **Method:** It uses Dehornoy handle reduction: it removes handles one at a time.

### `IS_TRIVIAL_BRAID`

**In plain words:** Tells you if a braid does nothing, so that it is the same as no crossings at all. You need it to test a long word.

- **Call:** `=KNOTS.IS_TRIVIAL_BRAID(b)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `b` | cell range of numbers | none | Braid word, read row by row: the strand count, then the letters. | 2 to 16 strands; 0 to 64 nonzero letters with absolute value below the strand count |

- **Result:** `true` when the braid is the identity, `false` when it is not. one cell: a number; a yes-or-no answer is `TRUE` or `FALSE`. No unit.
- **Errors:**
  - The work needs more than 4096 letters.
  The cell shows `#NUM!` (the input breaks a limit, or the core has no value). Correct the range, or use a smaller diagram.
- **Example:** with the labels of the page examples (see [Quick start](#quick-start)):

<!-- example: IS_TRIVIAL_BRAID -->
```text
=KNOTS.IS_TRIVIAL_BRAID({2,1,1,1})
FALSE
```

- **Method:** It reduces the word by handle reduction and tests whether no letters stay.

### `BRAIDS_EQUAL`

**In plain words:** Tells you if two braid words give the same braid, even when they look different. You need it to compare two words.

- **Call:** `=KNOTS.BRAIDS_EQUAL(a, b)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `a` | cell range of numbers | none | Braid word, read row by row: the strand count, then the letters. | 2 to 16 strands; 0 to 64 nonzero letters with absolute value below the strand count |
| `b` | cell range of numbers | none | Braid word, read row by row: the strand count, then the letters. | 2 to 16 strands; 0 to 64 nonzero letters with absolute value below the strand count |

- **Result:** `true` when both words give the same braid. one cell: a number; a yes-or-no answer is `TRUE` or `FALSE`. No unit.
- **Errors:**
  - The two words have different numbers of strands. The work needs more than 4096 letters.
  The cell shows `#NUM!` (the input breaks a limit, or the core has no value). Correct the range, or use a smaller diagram.
- **Example:** with the labels of the page examples (see [Quick start](#quick-start)):

<!-- example: BRAIDS_EQUAL -->
```text
=KNOTS.BRAIDS_EQUAL({2,1,1},{2,1,1,1})
FALSE
```

- **Method:** It reduces the word of `a` inverse followed by `b`, and tests whether the result is the identity.

### `SIGMA_COMPARE`

**In plain words:** Tells you which of two braids is smaller in the Dehornoy order. You need it to sort braids.

- **Call:** `=KNOTS.SIGMA_COMPARE(a, b)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `a` | cell range of numbers | none | Braid word, read row by row: the strand count, then the letters. | 2 to 16 strands; 0 to 64 nonzero letters with absolute value below the strand count |
| `b` | cell range of numbers | none | Braid word, read row by row: the strand count, then the letters. | 2 to 16 strands; 0 to 64 nonzero letters with absolute value below the strand count |

- **Result:** `Less`, `Equal` or `Greater`. one cell: a number; a yes-or-no answer is `TRUE` or `FALSE`. No unit.
- **Errors:**
  - The two words have different numbers of strands. The work needs more than 4096 letters.
  The cell shows `#NUM!` (the input breaks a limit, or the core has no value). Correct the range, or use a smaller diagram.
- **Example:** with the labels of the page examples (see [Quick start](#quick-start)):

<!-- example: SIGMA_COMPARE -->
```text
=KNOTS.SIGMA_COMPARE({2,1,1},{2,1,1,1})
-1
```

- **Method:** It reduces `a` inverse followed by `b` and reads the sign of the first letter of the result.

### `BURAU_MATRIX`

**In plain words:** Gives you the Burau matrix of a braid: a table of polynomials that describes the braid. You need it for algebra work on braids.

- **Call:** `=KNOTS.BURAU_MATRIX(b)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `b` | cell range of numbers | none | Braid word, read row by row: the strand count, then the letters. | 2 to 16 strands; 0 to 64 nonzero letters with absolute value below the strand count |

- **Result:** The count of entries written. The table goes in `out`, row by row. one row of cells: for each matrix entry in row order, low exponent, coefficient count and the coefficients (polynomial in t). No unit.
- **Errors:**
  - `out` is too short. A coefficient or a polynomial is too large for its type.
  The cell shows `#NUM!` (the input breaks a limit, or the core has no value). Correct the range, or use a smaller diagram.
- **Example:** with the labels of the page examples (see [Quick start](#quick-start)):

<!-- example: BURAU_MATRIX -->
```text
=KNOTS.BURAU_MATRIX({2,1,1,1})
0  4  1  -1  1  -1  1  3  1  -1  1  0  3  1  -1  1  1  2  1  -1
```

- **Method:** It multiplies one small matrix for each letter.

### `ALEXANDER_POLYNOMIAL`

**In plain words:** Gives you the Alexander polynomial, a formula that is the same for the same knot. You need it to tell two knots apart.

- **Call:** `=KNOTS.ALEXANDER_POLYNOMIAL(pd)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `pd` | cell range of numbers | none | PD code: four edge labels in each row, one row for each crossing. | 0 to 20 rows; labels are whole numbers 1 to 128; each label twice; the cells must hold numbers, not text |

- **Result:** A Laurent polynomial in `t`. The unknot gives 1. one row of cells: low exponent, number of coefficients, then the coefficients in rising exponent order. The row spills to the right. No unit.
- **Errors:**
  - The diagram is a link. It has more than 20 crossings. A number is too large for its type.
  The cell shows `#NUM!` (the input breaks a limit, or the core has no value). Correct the range, or use a smaller diagram.
- **Example:** with the labels of the page examples (see [Quick start](#quick-start)):

<!-- example: ALEXANDER_POLYNOMIAL -->
```text
=KNOTS.ALEXANDER_POLYNOMIAL(A1:D3)
-1  3  1  -1  1
```

- **Method:** It builds the Alexander matrix, removes one row and one column, and takes the determinant exactly.

### `CONWAY_POLYNOMIAL`

**In plain words:** Gives you the Conway polynomial, the same knot formula in another letter. You need it when you want small whole numbers in front of the powers of `z`.

- **Call:** `=KNOTS.CONWAY_POLYNOMIAL(pd)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `pd` | cell range of numbers | none | PD code: four edge labels in each row, one row for each crossing. | 0 to 20 rows; labels are whole numbers 1 to 128; each label twice; the cells must hold numbers, not text |

- **Result:** A polynomial in `z`. The unknot gives 1. one row of cells: low exponent, number of coefficients, then the coefficients in rising exponent order. The row spills to the right. No unit.
- **Errors:**
  - The diagram is a link. It has more than 20 crossings. A number is too large for its type, or the result has too many terms.
  The cell shows `#NUM!` (the input breaks a limit, or the core has no value). Correct the range, or use a smaller diagram.
- **Example:** with the labels of the page examples (see [Quick start](#quick-start)):

<!-- example: CONWAY_POLYNOMIAL -->
```text
=KNOTS.CONWAY_POLYNOMIAL(A1:D3)
0  3  1  0  1
```

- **Method:** It computes the Alexander polynomial and writes it in `z`.

### `KNOT_DETERMINANT`

**In plain words:** Gives you one whole number of a knot. You need it as a quick test: different numbers mean different knots.

- **Call:** `=KNOTS.KNOT_DETERMINANT(pd)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `pd` | cell range of numbers | none | PD code: four edge labels in each row, one row for each crossing. | 0 to 20 rows; labels are whole numbers 1 to 128; each label twice; the cells must hold numbers, not text |

- **Result:** A whole number. The unknot gives 1. one cell: a number; a yes-or-no answer is `TRUE` or `FALSE`. No unit.
- **Errors:**
  - The diagram is a link. It has more than 20 crossings. The number is too large for its type.
  The cell shows `#NUM!` (the input breaks a limit, or the core has no value). Correct the range, or use a smaller diagram.
- **Example:** with the labels of the page examples (see [Quick start](#quick-start)):

<!-- example: KNOT_DETERMINANT -->
```text
=KNOTS.KNOT_DETERMINANT(A1:D3)
3
```

- **Method:** It takes the absolute value of the Alexander polynomial at -1.

### `ARF_INVARIANT`

**In plain words:** Tells you the Arf invariant of a knot: 0 or 1. You need it to tell apart some knots that other numbers do not separate.

- **Call:** `=KNOTS.ARF_INVARIANT(pd)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `pd` | cell range of numbers | none | PD code: four edge labels in each row, one row for each crossing. | 0 to 20 rows; labels are whole numbers 1 to 128; each label twice; the cells must hold numbers, not text |

- **Result:** 0 or 1. one cell: a number; a yes-or-no answer is `TRUE` or `FALSE`. No unit.
- **Errors:**
  - The diagram is a link. It has more than 20 crossings. A number is too large for its type.
  The cell shows `#NUM!` (the input breaks a limit, or the core has no value). Correct the range, or use a smaller diagram.
- **Example:** with the labels of the page examples (see [Quick start](#quick-start)):

<!-- example: ARF_INVARIANT -->
```text
=KNOTS.ARF_INVARIANT(A1:D3)
1
```

- **Method:** It reads the coefficient of `z` squared in the Conway polynomial, modulo 2.

### `KAUFFMAN_BRACKET`

**In plain words:** Gives you the Kauffman bracket, a raw formula that you make from the diagram. You need it as the first step of the Jones polynomial.

- **Call:** `=KNOTS.KAUFFMAN_BRACKET(pd)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `pd` | cell range of numbers | none | PD code: four edge labels in each row, one row for each crossing. | 0 to 24 rows; labels are whole numbers 1 to 128; each label twice; the cells must hold numbers, not text |

- **Result:** A Laurent polynomial in `A`. The unknot gives 1. one row of cells: low exponent, number of coefficients, then the coefficients in rising exponent order. The row spills to the right. No unit.
- **Errors:**
  - The diagram has more than 24 crossings. A number is too large, or the result has too many terms.
  The cell shows `#NUM!` (the input breaks a limit, or the core has no value). Correct the range, or use a smaller diagram.
- **Example:** with the labels of the page examples (see [Quick start](#quick-start)):

<!-- example: KAUFFMAN_BRACKET -->
```text
=KNOTS.KAUFFMAN_BRACKET(A1:D3)
-7  13  1  0  0  0  -1  0  0  0  0  0  0  0  -1
```

- **Method:** It sums over all smoothings of all crossings. That is 2 to the power of the crossing count states.

### `JONES_POLYNOMIAL`

**In plain words:** Gives you the Jones polynomial, a well known knot formula. You need it to tell a knot from its mirror image, and to tell many knots apart.

- **Call:** `=KNOTS.JONES_POLYNOMIAL(pd)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `pd` | cell range of numbers | none | PD code: four edge labels in each row, one row for each crossing. | 0 to 24 rows; labels are whole numbers 1 to 128; each label twice; the cells must hold numbers, not text |

- **Result:** A Laurent polynomial in `s`, where `s` squared is `t`. For a knot all powers are even. one row of cells: low exponent, number of coefficients, then the coefficients in rising exponent order. The row spills to the right. No unit.
- **Errors:**
  - The diagram has more than 24 crossings. A number is too large, or the result has too many terms.
  The cell shows `#NUM!` (the input breaks a limit, or the core has no value). Correct the range, or use a smaller diagram.
- **Example:** with the labels of the page examples (see [Quick start](#quick-start)):

<!-- example: JONES_POLYNOMIAL -->
```text
=KNOTS.JONES_POLYNOMIAL(A1:D3)
2  7  1  0  0  0  1  0  -1
```

- **Method:** It computes the bracket and multiplies it by a factor that uses the writhe.

### `HOMFLY_POLYNOMIAL`

**In plain words:** Gives you the HOMFLY-PT polynomial, a formula with two letters. It holds more than the Jones and Alexander formulas. You need it for a fine test of two knots.

- **Call:** `=KNOTS.HOMFLY_POLYNOMIAL(pd)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `pd` | cell range of numbers | none | PD code: four edge labels in each row, one row for each crossing. | 0 to 20 rows; labels are whole numbers 1 to 128; each label twice; the cells must hold numbers, not text |

- **Result:** A polynomial in `v` and `z` with exact whole coefficients. The powers of `v` run from -32 to 31, and the powers of `z` from -12 to 19. one row of 2048 cells: the coefficients for v from -32 to 31, each with z from -12 to 19, zeros included. No unit.
- **Errors:**
  - The diagram has more than 20 crossings. A coefficient is too large. A power is outside the range.
  The cell shows `#NUM!` (the input breaks a limit, or the core has no value). Correct the range, or use a smaller diagram.
- **Example:** with the labels of the page examples (see [Quick start](#quick-start)):

<!-- example: HOMFLY_POLYNOMIAL -->
```text
=SUM(KNOTS.HOMFLY_POLYNOMIAL(A1:D3))
2
```

- **Method:** It uses the skein rule: it changes a crossing and smooths it, step by step.

### `BRAID_INDEX_LOWER_BOUND`

**In plain words:** Tells you the least number of strands that a braid needs to make this knot. The true number is this number or more. You need it to judge how complex a knot is.

- **Call:** `=KNOTS.BRAID_INDEX_LOWER_BOUND(pd)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `pd` | cell range of numbers | none | PD code: four edge labels in each row, one row for each crossing. | 0 to 20 rows; labels are whole numbers 1 to 128; each label twice; the cells must hold numbers, not text |

- **Result:** A whole number, at least 1. The unknot gives 1. one cell: a number; a yes-or-no answer is `TRUE` or `FALSE`. No unit.
- **Errors:**
  - The diagram has more than 20 crossings. The HOMFLY-PT polynomial does not fit its type.
  The cell shows `#NUM!` (the input breaks a limit, or the core has no value). Correct the range, or use a smaller diagram.
- **Example:** with the labels of the page examples (see [Quick start](#quick-start)):

<!-- example: BRAID_INDEX_LOWER_BOUND -->
```text
=KNOTS.BRAID_INDEX_LOWER_BOUND(A1:D3)
2
```

- **Method:** It takes the width of the `v` powers of the HOMFLY-PT polynomial, halves it and adds 1.

### `IS_ALTERNATING`

**In plain words:** Tells you if the string goes over, under, over, under all along each loop. You need it because alternating knots have simpler rules.

- **Call:** `=KNOTS.IS_ALTERNATING(pd)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `pd` | cell range of numbers | none | PD code: four edge labels in each row, one row for each crossing. | 0 to 64 rows; labels are whole numbers 1 to 128; each label twice; the cells must hold numbers, not text |

- **Result:** `true` or `false`. The empty diagram gives `true`. one cell: a number; a yes-or-no answer is `TRUE` or `FALSE`. No unit.
- **Errors:**
  - The core does not fail on a valid input. A bad cell range gives `#NUM!`: check that the cells hold numbers and follow the limits above.
- **Example:** with the labels of the page examples (see [Quick start](#quick-start)):

<!-- example: IS_ALTERNATING -->
```text
=KNOTS.IS_ALTERNATING(A1:D3)
TRUE
```

- **Method:** It follows each loop and checks that each crossing swaps over and under.

### `KINK_COUNT`

**In plain words:** Tells you how many small twists a diagram has. You need it to see if you can make the diagram simpler.

- **Call:** `=KNOTS.KINK_COUNT(pd)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `pd` | cell range of numbers | none | PD code: four edge labels in each row, one row for each crossing. | 0 to 64 rows; labels are whole numbers 1 to 128; each label twice; the cells must hold numbers, not text |

- **Result:** A whole number. one cell: a number; a yes-or-no answer is `TRUE` or `FALSE`. No unit.
- **Errors:**
  - The core does not fail on a valid input. A bad cell range gives `#NUM!`: check that the cells hold numbers and follow the limits above.
- **Example:** with the labels of the page examples (see [Quick start](#quick-start)):

<!-- example: KINK_COUNT -->
```text
=KNOTS.KINK_COUNT(K1:N1)
1
```

- **Method:** It looks for a crossing whose two edges join each other.

### `REMOVE_KINKS`

**In plain words:** Removes all small twists from a diagram. You need it as a first step, because a diagram with fewer crossings runs faster in the other functions.

- **Call:** `=KNOTS.REMOVE_KINKS(pd)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `pd` | cell range of numbers | none | PD code: four edge labels in each row, one row for each crossing. | 0 to 64 rows; labels are whole numbers 1 to 128; each label twice; the cells must hold numbers, not text |

- **Result:** A pair: the new diagram and the count of kinks that it removed. one row of cells: the diagram row (crossing count, labels, signs), then the count of dropped circles. No unit.
- **Errors:**
  - A smoothing in the work does not give a valid diagram.
  The cell shows `#NUM!` (the input breaks a limit, or the core has no value). Correct the range, or use a smaller diagram.
- **Example:** with the labels of the page examples (see [Quick start](#quick-start)):

<!-- example: REMOVE_KINKS -->
```text
=KNOTS.REMOVE_KINKS(K1:N1)
0  0
```

- **Method:** It smooths the crossing of each kink, one at a time, until none is left.

### `MIRROR`

**In plain words:** Gives you the mirror image of a diagram. You need it to test if a knot is the same as its mirror image.

- **Call:** `=KNOTS.MIRROR(pd)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `pd` | cell range of numbers | none | PD code: four edge labels in each row, one row for each crossing. | 0 to 64 rows; labels are whole numbers 1 to 128; each label twice; the cells must hold numbers, not text |

- **Result:** A new PD code with each crossing changed from over to under. The labels stay. one row of cells: the crossing count n, then 4n labels row by row, then n signs. The row spills to the right. No unit.
- **Errors:**
  - The core does not fail on a valid input. A bad cell range gives `#NUM!`: check that the cells hold numbers and follow the limits above.
- **Example:** with the labels of the page examples (see [Quick start](#quick-start)):

<!-- example: MIRROR -->
```text
=KNOTS.MIRROR(A1:D3)
3  1  4  2  5  5  2  6  3  3  6  4  1  -1  -1  -1
```

- **Method:** It swaps the over and under strand at each crossing.

### `IS_PLUS_ADEQUATE`

**In plain words:** Tells you if a diagram passes the plus adequacy test. A diagram that passes it shows its crossing count in the Jones polynomial. You need it to know how good a diagram is.

- **Call:** `=KNOTS.IS_PLUS_ADEQUATE(pd)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `pd` | cell range of numbers | none | PD code: four edge labels in each row, one row for each crossing. | 0 to 64 rows; labels are whole numbers 1 to 128; each label twice; the cells must hold numbers, not text |

- **Result:** `true` or `false`. one cell: a number; a yes-or-no answer is `TRUE` or `FALSE`. No unit.
- **Errors:**
  - The core does not fail on a valid input. A bad cell range gives `#NUM!`: check that the cells hold numbers and follow the limits above.
- **Example:** with the labels of the page examples (see [Quick start](#quick-start)):

<!-- example: IS_PLUS_ADEQUATE -->
```text
=KNOTS.IS_PLUS_ADEQUATE(A1:D3)
TRUE
```

- **Method:** It smooths each crossing the A way, and tests that the two arcs at each crossing lie on different circles.

### `IS_MINUS_ADEQUATE`

**In plain words:** Tells you if a diagram passes the minus adequacy test. It is the same test with the other smoothing. You need it together with `is_plus_adequate`.

- **Call:** `=KNOTS.IS_MINUS_ADEQUATE(pd)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `pd` | cell range of numbers | none | PD code: four edge labels in each row, one row for each crossing. | 0 to 64 rows; labels are whole numbers 1 to 128; each label twice; the cells must hold numbers, not text |

- **Result:** `true` or `false`. one cell: a number; a yes-or-no answer is `TRUE` or `FALSE`. No unit.
- **Errors:**
  - The core does not fail on a valid input. A bad cell range gives `#NUM!`: check that the cells hold numbers and follow the limits above.
- **Example:** with the labels of the page examples (see [Quick start](#quick-start)):

<!-- example: IS_MINUS_ADEQUATE -->
```text
=KNOTS.IS_MINUS_ADEQUATE(A1:D3)
TRUE
```

- **Method:** It smooths each crossing the B way, and tests that the two arcs at each crossing lie on different circles.

### `ALL_A_STATE_CIRCLES`

**In plain words:** Tells you how many circles you get when you smooth every crossing the A way. You need it for the adequacy tests and for the width of the bracket.

- **Call:** `=KNOTS.ALL_A_STATE_CIRCLES(pd)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `pd` | cell range of numbers | none | PD code: four edge labels in each row, one row for each crossing. | 0 to 64 rows; labels are whole numbers 1 to 128; each label twice; the cells must hold numbers, not text |

- **Result:** A whole number. The empty diagram gives 1. one cell: a number; a yes-or-no answer is `TRUE` or `FALSE`. No unit.
- **Errors:**
  - The core does not fail on a valid input. A bad cell range gives `#NUM!`: check that the cells hold numbers and follow the limits above.
- **Example:** with the labels of the page examples (see [Quick start](#quick-start)):

<!-- example: ALL_A_STATE_CIRCLES -->
```text
=KNOTS.ALL_A_STATE_CIRCLES(A1:D3)
2
```

- **Method:** It joins the edges of each smoothing and counts the groups.

### `ALL_B_STATE_CIRCLES`

**In plain words:** Tells you how many circles you get when you smooth every crossing the B way. You need it together with `all_a_state_circles`.

- **Call:** `=KNOTS.ALL_B_STATE_CIRCLES(pd)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `pd` | cell range of numbers | none | PD code: four edge labels in each row, one row for each crossing. | 0 to 64 rows; labels are whole numbers 1 to 128; each label twice; the cells must hold numbers, not text |

- **Result:** A whole number. The empty diagram gives 1. one cell: a number; a yes-or-no answer is `TRUE` or `FALSE`. No unit.
- **Errors:**
  - The core does not fail on a valid input. A bad cell range gives `#NUM!`: check that the cells hold numbers and follow the limits above.
- **Example:** with the labels of the page examples (see [Quick start](#quick-start)):

<!-- example: ALL_B_STATE_CIRCLES -->
```text
=KNOTS.ALL_B_STATE_CIRCLES(A1:D3)
3
```

- **Method:** It joins the edges of each smoothing and counts the groups.

### `FOX_COLORING_COUNT`

**In plain words:** Tells you how many ways you can colour the edges with numbers modulo a prime so that the colour rule holds at each crossing. You need it to tell knots apart.

- **Call:** `=KNOTS.FOX_COLORING_COUNT(pd, p)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `pd` | cell range of numbers | none | PD code: four edge labels in each row, one row for each crossing. | 0 to 64 rows; labels are whole numbers 1 to 128; each label twice; the cells must hold numbers, not text |
| `p` | number | none | Prime for the colouring. | prime, 2 to 65535 |

- **Result:** A whole number. It includes the colourings that use one colour only. The unknot gives `p`. one cell: the colour count. A count above 2^53-1 is shown as digit text. No unit.
- **Errors:**
  - `p` is not a prime below 65536. The count does not fit its type.
  The cell shows `#NUM!` (the input breaks a limit, or the core has no value). Correct the range, or use a smaller diagram.
- **Example:** with the labels of the page examples (see [Quick start](#quick-start)):

<!-- example: FOX_COLORING_COUNT -->
```text
=KNOTS.FOX_COLORING_COUNT(A1:D3,3)
9
```

- **Method:** It solves the colour rule as a set of linear equations modulo `p`.

### `FOX_COLORING_COUNT_MOD`

**In plain words:** Tells you the same count for any modulus, not only a prime. You need it when you work modulo 4, 6 or 9.

- **Call:** `=KNOTS.FOX_COLORING_COUNT_MOD(pd, n)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `pd` | cell range of numbers | none | PD code: four edge labels in each row, one row for each crossing. | 0 to 64 rows; labels are whole numbers 1 to 128; each label twice; the cells must hold numbers, not text |
| `n` | number | none | Modulus for the colouring. | whole number, 2 to 65535 |

- **Result:** A whole number. It includes the colourings that use one colour only. The unknot gives `n`. one cell: the colour count. A count above 2^53-1 is shown as digit text. No unit.
- **Errors:**
  - `n` is outside the range 2 to 65535. The count does not fit its type.
  The cell shows `#NUM!` (the input breaks a limit, or the core has no value). Correct the range, or use a smaller diagram.
- **Example:** with the labels of the page examples (see [Quick start](#quick-start)):

<!-- example: FOX_COLORING_COUNT_MOD -->
```text
=KNOTS.FOX_COLORING_COUNT_MOD(A1:D3,5)
5
```

- **Method:** It reduces the equations for each prime power of `n` and combines the results.

### `IS_FOX_COLORABLE`

**In plain words:** Tells you if a diagram has a colouring with at least two different colours modulo `n`. You need it for a quick yes or no.

- **Call:** `=KNOTS.IS_FOX_COLORABLE(pd, n)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `pd` | cell range of numbers | none | PD code: four edge labels in each row, one row for each crossing. | 0 to 64 rows; labels are whole numbers 1 to 128; each label twice; the cells must hold numbers, not text |
| `n` | number | none | Modulus for the colouring. | whole number, 2 to 65535 |

- **Result:** `true` or `false`. one cell: a number; a yes-or-no answer is `TRUE` or `FALSE`. No unit.
- **Errors:**
  - `n` is outside the range 2 to 65535.
  The cell shows `#NUM!` (the input breaks a limit, or the core has no value). Correct the range, or use a smaller diagram.
- **Example:** with the labels of the page examples (see [Quick start](#quick-start)):

<!-- example: IS_FOX_COLORABLE -->
```text
=KNOTS.IS_FOX_COLORABLE(A1:D3,3)
TRUE
```

- **Method:** It compares the number of colourings with the number of one-colour ones.

### `IS_TRICOLORABLE`

**In plain words:** Tells you if a diagram can be coloured with three colours and at least two different colours. You need it to prove that a knot is not the unknot.

- **Call:** `=KNOTS.IS_TRICOLORABLE(pd)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `pd` | cell range of numbers | none | PD code: four edge labels in each row, one row for each crossing. | 0 to 64 rows; labels are whole numbers 1 to 128; each label twice; the cells must hold numbers, not text |

- **Result:** `true` or `false`. one cell: a number; a yes-or-no answer is `TRUE` or `FALSE`. No unit.
- **Errors:**
  - The core does not fail on a valid input. A bad cell range gives `#NUM!`: check that the cells hold numbers and follow the limits above.
- **Example:** with the labels of the page examples (see [Quick start](#quick-start)):

<!-- example: IS_TRICOLORABLE -->
```text
=KNOTS.IS_TRICOLORABLE(A1:D3)
TRUE
```

- **Method:** It checks for a colouring modulo 3 that is not constant.

## Errors

| What went wrong | The cell shows |
| --- | --- |
| The input breaks a limit: a bad diagram, a bad range, a modulus that is not valid (`invalid_input`) | `#NUM!` |
| The core has no value: a link given to a knot-only function, a crossing limit, a number too large (`no_value`) | `#NUM!` |
| Any other failure, such as a wrong call or an internal fault | `#VALUE!` |

Hover over the cell for the message. It has the form `input: reason`, for example `p: must be a prime below 2^16`. To remove the error, correct the range or the number that the message names.

## Number types

Excel cells hold double numbers. The core computes exact integers. A coefficient, a determinant or a colour count outside the range -(2^53 - 1) to 2^53 - 1 comes back as **text** with all its digits. Do not turn that text into a number when you need every digit. A yes-or-no result is `TRUE` or `FALSE`. There is no single precision mode.

## Accuracy

The results were compared bit for bit with exact results from an independent calculation, for every function, with no tolerance. The largest error is 0 for every value up to 2^53 - 1. A larger value comes back as exact digit text, so it loses nothing.

## Release notes

Newest first. Only changes that an Excel user can see are listed. The full list is in [CHANGELOG.md](https://github.com/ricemath/ricemath-knots/blob/main/CHANGELOG.md).

- **Unreleased:** the `KNOTS` functions for Excel, as an Office add-in and as an XLL, with every function of the library. They are in this repository only.

## Help

Open a question or a bug report on the [issues page](https://github.com/ricemath/ricemath-knots/issues).

## Technical notes

This part is for maintainers. It tells how the add-in is made and how it is checked.

### Status

Nothing is published: no AppSource submission and no npm release. This document
covers the Office.js chain; the native XLL chain follows separately in `excel-xll/`.
The wrappers, generated metadata, manifest, shared runtime, build, and checked
example are present in this checkout.

### Function table

The Rust column names the core function. The page `docs/excel-xll.md` has the XLL table.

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

### How it works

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

### Lint and tests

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

### Example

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

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-knots/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-knots/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
