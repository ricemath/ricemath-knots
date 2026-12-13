# ricemath.knots, for MATLAB and Octave

**Languages:** [Rust](https://github.com/ricemath/ricemath-knots/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-knots/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-knots/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-knots/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-knots/blob/main/docs/c-api.md) | [R (under construction)](https://github.com/ricemath/ricemath-knots/blob/main/docs/pages/under-construction.md#r) | [Perl](https://github.com/ricemath/ricemath-knots/blob/main/docs/perl.md) | [Java (under construction)](https://github.com/ricemath/ricemath-knots/blob/main/docs/pages/under-construction.md#java) | [Ada (under construction)](https://github.com/ricemath/ricemath-knots/blob/main/docs/pages/under-construction.md#ada) | [Kotlin (under construction)](https://github.com/ricemath/ricemath-knots/blob/main/docs/pages/under-construction.md#kotlin) | [Fortran (under construction)](https://github.com/ricemath/ricemath-knots/blob/main/docs/pages/under-construction.md#fortran) | [MATLAB and Octave](https://github.com/ricemath/ricemath-knots/blob/main/docs/matlab.md) | [C# and .NET (under construction)](https://github.com/ricemath/ricemath-knots/blob/main/docs/pages/under-construction.md#csharp) | [Excel](https://github.com/ricemath/ricemath-knots/blob/main/docs/excel.md) | [PHP (under construction)](https://github.com/ricemath/ricemath-knots/blob/main/docs/pages/under-construction.md#php) | [Swift (under construction)](https://github.com/ricemath/ricemath-knots/blob/main/docs/pages/under-construction.md#swift) | [Visual Basic (under construction)](https://github.com/ricemath/ricemath-knots/blob/main/docs/pages/under-construction.md#vb)

`ricemath-knots` is a library that answers questions about knots. Take a piece of string and tie a knot in it. Join the two ends. You now have a closed loop with a knot in it. You describe the loop as a list of crossings. The library returns exact whole numbers and formulas (called invariants) that stay the same for the same knot. In MATLAB and Octave you call it as the package `ricemath.knots`.

Words to know: a **PD code** is a list of crossings, with four edge labels in each row. A **braid** is several strands that go up and cross each other. A **Laurent polynomial** is a sum of powers of a letter that may have negative powers. Each function section below says what its inputs mean.

## Install

The package is not in a registry: no File Exchange upload exists. Build it from a checkout of the repository. It needs Rust (to build the C library), and Octave 8 or newer, or MATLAB (the `mex` command with the `-R2018a` interface). The commands below are for Linux. One MEX gateway calls the Rust C library. A binary package works only on the platform and Octave ABI of its MEX file.

There is no import line. Add the folders to the path, then call every function with the prefix `ricemath.knots.`:

```octave
addpath('matlab/src', 'matlab/generated', 'target/matlab');
```

### Build with Octave

```sh
nice -n 10 cargo build --offline --locked -j 2 --release -p ricemath-knots-capi
mkdir -p target/matlab
CFLAGS="-std=c99 -Wall -Wextra -Werror" mkoctfile --mex -Icapi/include -Imatlab/src -Imatlab/generated matlab/src/mex_core.c target/release/libricemath_knots_capi.a -ldl -lpthread -lm -o target/matlab/ricemath_knots_mex.mex
```
In Octave, use absolute paths; choose package output outside the checkout. The builder stages there, generates INDEX from `--list`, includes both licences (MIT also as COPYING), and removes staging on return or error.
```octave
addpath(fullfile(pwd(), 'matlab/src'), fullfile(pwd(), 'matlab/generated'), fullfile(pwd(), 'target/matlab'), fullfile(pwd(), 'matlab/pkg'));
run('matlab/examples/example.m');
archive = build_pkg(tempname(), fullfile(pwd(), 'target/matlab/ricemath_knots_mex.mex'));
pkg('install', '-local', archive);
pkg('load', 'ricemath-knots');
```
Use `pkg unload ricemath-knots` and `pkg uninstall ricemath-knots` to unload and remove the package. Tests install in a separate process with temporary prefix, package list and configuration directory, then uninstall and clean up.

### Build with MATLAB

Build the static library above, create `target/matlab`, then run this Linux command in MATLAB (adapt link flags on other platforms). No MATLAB licence is available: the gate does not run MATLAB; `checkcode` remains an owner step . The package builder uses Octave.
```matlab
mex('-R2018a', '-Icapi/include', '-Imatlab/src', '-Imatlab/generated', 'CFLAGS=$CFLAGS -std=c99', 'matlab/src/mex_core.c', 'target/release/libricemath_knots_capi.a', '-ldl', '-lpthread', '-lm', '-outdir', 'target/matlab', '-output', 'ricemath_knots_mex');
addpath('matlab/src', 'matlab/generated', 'target/matlab');
```

### What differs between MATLAB and Octave

- Octave 8 or newer is needed. The package installer (`pkg install`) is an Octave tool; MATLAB uses `addpath`.
- The gate builds and tests with Octave. No MATLAB licence is available for the gate, so the MATLAB build is a checked recipe, not a tested one.
- The calls, the result classes and the error identifiers are the same in both.
- Results are double in both. Octave and MATLAB print doubles in different layouts, so the examples print with `fprintf`.

## Quick start

This program closes a braid, asks for four results, and then shows an error that the caller owns (a second result `err`). It is the file [example.m](https://github.com/ricemath/ricemath-knots/blob/main/matlab/examples/example.m).

```matlab
% EXAMPLE Compute invariants and inspect a caller-owned error.
% Copyright (c) 2026 Kevin J. Rice
braid = struct('strands', 2, 'letters', [1 1 1]);
pd = ricemath.knots.braid_closure(braid);
fprintf('crossings: %.12g\n', pd.count);
fprintf('writhe: %.12g\n', ricemath.knots.writhe(pd.crossings));
fprintf('determinant: %.12g\n', ricemath.knots.knot_determinant(pd.crossings));
fprintf('tricolorable: %.12g\n', ricemath.knots.is_tricolorable(pd.crossings));
[unused, err] = ricemath.knots.linking_number(pd.crossings, 0, 1);
fprintf('linking: code=%.12g kind=%.12g position=%.12g field=%s\n', ...
        err.code, err.kind, err.position, err.field);
```
<!-- expected output of matlab/examples/example.m -->
```text
crossings: 3
writhe: 3
determinant: 3
tricolorable: 1
linking: code=769 kind=1 position=2 field=j
```

This program catches an error with `try` and `catch`:

<!-- example: error-catch -->
```matlab
try
  ricemath.knots.linking_number(zeros(0, 4), 0, 1);
catch err
  disp(err.identifier);
end
```
```text
ricemath:knots:invalid_input
```

## Functions

All inputs and results are dimensionless. Numeric inputs become double. Numeric results and fields are double, and a yes-or-no result is 1 or 0. Indices start at zero. `pd` is a real n-by-4 matrix with at most 64 crossings. `zeros(0, 4)` is one unknot. A braid is a struct with `strands` (2 to 16) and `letters` (a real vector of at most 64 nonzero whole numbers, each with absolute value below `strands`). Integer arrays broadcast by equal element count. Struct results need scalar parameters.

A Laurent `coeffs` column holds the coefficients: entry k has exponent `low+k-1`. The variable is A for the bracket, s = t^(1/2) for Jones, t for Alexander and Burau, and z for Conway. Bracket and Jones accept 24 crossings. Alexander, Conway, determinant and HOMFLY-PT accept 20. Functions for knots only reject links.

Index of the functions:

- [`component_count`](#component_count)
- [`writhe`](#writhe)
- [`linking_number`](#linking_number)
- [`seifert_circle_count`](#seifert_circle_count)
- [`braid_closure`](#braid_closure)
- [`exponent_sum`](#exponent_sum)
- [`handle_reduce`](#handle_reduce)
- [`is_trivial_braid`](#is_trivial_braid)
- [`braids_equal`](#braids_equal)
- [`sigma_compare`](#sigma_compare)
- [`burau_matrix`](#burau_matrix)
- [`alexander_polynomial`](#alexander_polynomial)
- [`conway_polynomial`](#conway_polynomial)
- [`knot_determinant`](#knot_determinant)
- [`arf_invariant`](#arf_invariant)
- [`kauffman_bracket`](#kauffman_bracket)
- [`jones_polynomial`](#jones_polynomial)
- [`homfly_polynomial`](#homfly_polynomial)
- [`braid_index_lower_bound`](#braid_index_lower_bound)
- [`is_alternating`](#is_alternating)
- [`kink_count`](#kink_count)
- [`remove_kinks`](#remove_kinks)
- [`mirror`](#mirror)
- [`is_plus_adequate`](#is_plus_adequate)
- [`is_minus_adequate`](#is_minus_adequate)
- [`all_a_state_circles`](#all_a_state_circles)
- [`all_b_state_circles`](#all_b_state_circles)
- [`fox_coloring_count`](#fox_coloring_count)
- [`fox_coloring_count_mod`](#fox_coloring_count_mod)
- [`is_fox_colorable`](#is_fox_colorable)
- [`is_tricolorable`](#is_tricolorable)
- [`version`](#version)

### `component_count`

**In plain words:** Tells you how many separate loops the diagram has. You need it to know if you have a knot (one loop) or a link (more loops).

- **Call:** `result = ricemath.knots.component_count(pd)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `pd` | real double matrix, n-by-4 | none | PD code: four edge labels in each row, one row for each crossing. `zeros(0, 4)` is the unknot. | 0 to 64 rows; whole-number labels, each used twice; a valid planar diagram |

- **Result:** A whole number: the count of loops. The empty diagram gives 1 (the unknot). double scalar (a yes-or-no answer is 1 or 0). No unit.
- **Errors:**
  - The core does not fail on a valid input. A bad argument (wrong size, class or label) raises `ricemath:knots:invalid_input`.
  Catch it with `try ... catch err`, or ask for the second result `err`.
- **Example:**

<!-- example: component_count -->
```matlab
trefoil = ricemath.knots.braid_closure(struct('strands', 2, 'letters', [1 1 1]));
fprintf('%.12g\n', ricemath.knots.component_count(trefoil.crossings));
```
```text
1
```

- **Method:** It follows each loop from edge to edge and counts the loops.

### `writhe`

**In plain words:** Tells you the sum of the signs of all crossings. It shows how much the diagram twists. You need it to turn a bracket into a Jones polynomial.

- **Call:** `result = ricemath.knots.writhe(pd)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `pd` | real double matrix, n-by-4 | none | PD code: four edge labels in each row, one row for each crossing. `zeros(0, 4)` is the unknot. | 0 to 64 rows; whole-number labels, each used twice; a valid planar diagram |

- **Result:** A whole number (positive, zero or negative). double scalar (a yes-or-no answer is 1 or 0). No unit.
- **Errors:**
  - The core does not fail on a valid input. A bad argument (wrong size, class or label) raises `ricemath:knots:invalid_input`.
  Catch it with `try ... catch err`, or ask for the second result `err`.
- **Example:**

<!-- example: writhe -->
```matlab
trefoil = ricemath.knots.braid_closure(struct('strands', 2, 'letters', [1 1 1]));
fprintf('%.12g\n', ricemath.knots.writhe(trefoil.crossings));
```
```text
3
```

- **Method:** It adds the sign of each crossing.

### `linking_number`

**In plain words:** Tells you how many times two loops of a link wind around each other. You need it when a link has two or more loops.

- **Call:** `result = ricemath.knots.linking_number(pd, i, j)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `pd` | real double matrix, n-by-4 | none | PD code: four edge labels in each row, one row for each crossing. `zeros(0, 4)` is the unknot. | 0 to 64 rows; whole-number labels, each used twice; a valid planar diagram |
| `i` | double, scalar or array | none | Zero-based number of a loop. | below the loop count; `i` and `j` differ; arrays broadcast |
| `j` | double, scalar or array | none | Zero-based number of a loop. | below the loop count; `i` and `j` differ; arrays broadcast |

- **Result:** A whole number: half the sum of the signs of the crossings between the two loops. double scalar (a yes-or-no answer is 1 or 0). No unit.
- **Errors:**
  - `i` is not below the loop count. `j` is not below the loop count, or `j` equals `i`.
  The identifier is `ricemath:knots:no_value` when the core has no value for the input, and `ricemath:knots:invalid_input` when an argument breaks the limits above.
  Catch it with `try ... catch err`, or ask for the second result `err`.
- **Example:**

<!-- example: linking_number -->
```matlab
hopf = ricemath.knots.braid_closure(struct('strands', 2, 'letters', [1 1]));
fprintf('%.12g\n', ricemath.knots.linking_number(hopf.crossings, 0, 1));
```
```text
1
```

- **Method:** It adds the signs of the crossings that join loop `i` and loop `j`, and halves the sum.

### `seifert_circle_count`

**In plain words:** Tells you how many circles you get when you smooth every crossing along the direction of the string. You need it for questions about the genus and the braid index.

- **Call:** `result = ricemath.knots.seifert_circle_count(pd)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `pd` | real double matrix, n-by-4 | none | PD code: four edge labels in each row, one row for each crossing. `zeros(0, 4)` is the unknot. | 0 to 64 rows; whole-number labels, each used twice; a valid planar diagram |

- **Result:** A whole number: the count of circles. The empty diagram gives 1. double scalar (a yes-or-no answer is 1 or 0). No unit.
- **Errors:**
  - The core does not fail on a valid input. A bad argument (wrong size, class or label) raises `ricemath:knots:invalid_input`.
  Catch it with `try ... catch err`, or ask for the second result `err`.
- **Example:**

<!-- example: seifert_circle_count -->
```matlab
trefoil = ricemath.knots.braid_closure(struct('strands', 2, 'letters', [1 1 1]));
fprintf('%.12g\n', ricemath.knots.seifert_circle_count(trefoil.crossings));
```
```text
2
```

- **Method:** It joins the edges that meet at each smoothed crossing and counts the groups.

### `braid_closure`

**In plain words:** Turns a braid into the diagram of its closed loop. You need it when you have a braid and want a knot invariant.

- **Call:** `result = ricemath.knots.braid_closure(b)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `b` | struct with `strands` (scalar double) and `letters` (real double vector) | none | Braid word: strand count and the letters. | `strands` 2 to 16; `letters` has 0 to 64 nonzero whole numbers with absolute value below `strands` |

- **Result:** A PD code of the closure. struct with `count` (number of crossings), `crossings` (count-by-4 PD code) and `signs` (count-by-1 column of +1 or -1). No unit.
- **Errors:**
  - A strand takes part in no letter, so the closure is not a valid diagram.
  The identifier is `ricemath:knots:no_value` when the core has no value for the input, and `ricemath:knots:invalid_input` when an argument breaks the limits above.
  Catch it with `try ... catch err`, or ask for the second result `err`.
- **Example:**

<!-- example: braid_closure -->
```matlab
braid_b = struct('strands', 2, 'letters', [1, 1, 1]);
d = ricemath.knots.braid_closure(braid_b);
fprintf('count=%.12g\n', d.count);
fprintf('crossings: %s\n', strtrim(sprintf('%.12g ', d.crossings')));
fprintf('signs: %s\n', strtrim(sprintf('%.12g ', d.signs)));
```
```text
count=3
crossings: 4 2 5 1 2 6 3 5 6 4 1 3
signs: 1 1 1
```

- **Method:** It joins the top of each strand to its bottom and numbers the edges.

### `exponent_sum`

**In plain words:** Tells you the number of positive letters minus the number of negative letters of a braid word. You need it as a quick check of a braid.

- **Call:** `result = ricemath.knots.exponent_sum(b)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `b` | struct with `strands` (scalar double) and `letters` (real double vector) | none | Braid word: strand count and the letters. | `strands` 2 to 16; `letters` has 0 to 64 nonzero whole numbers with absolute value below `strands` |

- **Result:** A whole number from -64 to 64. double scalar (a yes-or-no answer is 1 or 0). No unit.
- **Errors:**
  - The core does not fail on a valid input. A bad argument (wrong size, class or label) raises `ricemath:knots:invalid_input`.
  Catch it with `try ... catch err`, or ask for the second result `err`.
- **Example:**

<!-- example: exponent_sum -->
```matlab
braid_b = struct('strands', 2, 'letters', [1, 1, 1]);
fprintf('%.12g\n', ricemath.knots.exponent_sum(braid_b));
```
```text
3
```

- **Method:** It counts the letters by sign.

### `handle_reduce`

**In plain words:** Makes a braid word shorter without a change of the braid. You need it when you want a simpler word.

- **Call:** `result = ricemath.knots.handle_reduce(b)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `b` | struct with `strands` (scalar double) and `letters` (real double vector) | none | Braid word: strand count and the letters. | `strands` 2 to 16; `letters` has 0 to 64 nonzero whole numbers with absolute value below `strands` |

- **Result:** A new braid word with the same number of strands. struct with `strands`, `len` and `letters` (column of the new braid word). No unit.
- **Errors:**
  - The work needs more than 4096 letters. The result has more than 64 letters.
  The identifier is `ricemath:knots:no_value` when the core has no value for the input, and `ricemath:knots:invalid_input` when an argument breaks the limits above.
  Catch it with `try ... catch err`, or ask for the second result `err`.
- **Example:**

<!-- example: handle_reduce -->
```matlab
braid_b = struct('strands', 2, 'letters', [1, 1, 1]);
h = ricemath.knots.handle_reduce(braid_b);
fprintf('strands=%.12g len=%.12g letters=%s\n', h.strands, h.len, ...
        strtrim(sprintf('%.12g ', h.letters)));
```
```text
strands=2 len=3 letters=1 1 1
```

- **Method:** It uses Dehornoy handle reduction: it removes handles one at a time.

### `is_trivial_braid`

**In plain words:** Tells you if a braid does nothing, so that it is the same as no crossings at all. You need it to test a long word.

- **Call:** `result = ricemath.knots.is_trivial_braid(b)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `b` | struct with `strands` (scalar double) and `letters` (real double vector) | none | Braid word: strand count and the letters. | `strands` 2 to 16; `letters` has 0 to 64 nonzero whole numbers with absolute value below `strands` |

- **Result:** `true` when the braid is the identity, `false` when it is not. double scalar (a yes-or-no answer is 1 or 0). No unit.
- **Errors:**
  - The work needs more than 4096 letters.
  The identifier is `ricemath:knots:no_value` when the core has no value for the input, and `ricemath:knots:invalid_input` when an argument breaks the limits above.
  Catch it with `try ... catch err`, or ask for the second result `err`.
- **Example:**

<!-- example: is_trivial_braid -->
```matlab
braid_b = struct('strands', 2, 'letters', [1, 1, 1]);
fprintf('%.12g\n', ricemath.knots.is_trivial_braid(braid_b));
```
```text
0
```

- **Method:** It reduces the word by handle reduction and tests whether no letters stay.

### `braids_equal`

**In plain words:** Tells you if two braid words give the same braid, even when they look different. You need it to compare two words.

- **Call:** `result = ricemath.knots.braids_equal(a, b)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `a` | struct with `strands` (scalar double) and `letters` (real double vector) | none | Braid word: strand count and the letters. | `strands` 2 to 16; `letters` has 0 to 64 nonzero whole numbers with absolute value below `strands` |
| `b` | struct with `strands` (scalar double) and `letters` (real double vector) | none | Braid word: strand count and the letters. | `strands` 2 to 16; `letters` has 0 to 64 nonzero whole numbers with absolute value below `strands` |

- **Result:** `true` when both words give the same braid. double scalar (a yes-or-no answer is 1 or 0). No unit.
- **Errors:**
  - The two words have different numbers of strands. The work needs more than 4096 letters.
  The identifier is `ricemath:knots:no_value` when the core has no value for the input, and `ricemath:knots:invalid_input` when an argument breaks the limits above.
  Catch it with `try ... catch err`, or ask for the second result `err`.
- **Example:**

<!-- example: braids_equal -->
```matlab
braid_a = struct('strands', 2, 'letters', [1, 1]);
braid_b = struct('strands', 2, 'letters', [1, 1, 1]);
fprintf('%.12g\n', ricemath.knots.braids_equal(braid_a, braid_b));
```
```text
0
```

- **Method:** It reduces the word of `a` inverse followed by `b`, and tests whether the result is the identity.

### `sigma_compare`

**In plain words:** Tells you which of two braids is smaller in the Dehornoy order. You need it to sort braids.

- **Call:** `result = ricemath.knots.sigma_compare(a, b)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `a` | struct with `strands` (scalar double) and `letters` (real double vector) | none | Braid word: strand count and the letters. | `strands` 2 to 16; `letters` has 0 to 64 nonzero whole numbers with absolute value below `strands` |
| `b` | struct with `strands` (scalar double) and `letters` (real double vector) | none | Braid word: strand count and the letters. | `strands` 2 to 16; `letters` has 0 to 64 nonzero whole numbers with absolute value below `strands` |

- **Result:** `Less`, `Equal` or `Greater`. double scalar (a yes-or-no answer is 1 or 0). No unit.
- **Errors:**
  - The two words have different numbers of strands. The work needs more than 4096 letters.
  The identifier is `ricemath:knots:no_value` when the core has no value for the input, and `ricemath:knots:invalid_input` when an argument breaks the limits above.
  Catch it with `try ... catch err`, or ask for the second result `err`.
- **Example:**

<!-- example: sigma_compare -->
```matlab
braid_a = struct('strands', 2, 'letters', [1, 1]);
braid_b = struct('strands', 2, 'letters', [1, 1, 1]);
fprintf('%.12g\n', ricemath.knots.sigma_compare(braid_a, braid_b));
```
```text
-1
```

- **Method:** It reduces `a` inverse followed by `b` and reads the sign of the first letter of the result.

### `burau_matrix`

**In plain words:** Gives you the Burau matrix of a braid: a table of polynomials that describes the braid. You need it for algebra work on braids.

- **Call:** `result = ricemath.knots.burau_matrix(b)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `b` | struct with `strands` (scalar double) and `letters` (real double vector) | none | Braid word: strand count and the letters. | `strands` 2 to 16; `letters` has 0 to 64 nonzero whole numbers with absolute value below `strands` |

- **Result:** The count of entries written. The table goes in `out`, row by row. column of structs, `strands`-squared long, in row-by-row order. Each has `low`, `len` and `coeffs` (a polynomial in t). No unit.
- **Errors:**
  - `out` is too short. A coefficient or a polynomial is too large for its type.
  The identifier is `ricemath:knots:no_value` when the core has no value for the input, and `ricemath:knots:invalid_input` when an argument breaks the limits above.
  Catch it with `try ... catch err`, or ask for the second result `err`.
- **Example:**

<!-- example: burau_matrix -->
```matlab
braid_b = struct('strands', 2, 'letters', [1, 1, 1]);
m = ricemath.knots.burau_matrix(braid_b);
for k = 1:numel(m)
  fprintf('entry %d: low=%.12g len=%.12g coeffs=%s\n', k, m(k).low, ...
          m(k).len, strtrim(sprintf('%.12g ', m(k).coeffs)));
end
```
```text
entry 1: low=0 len=4 coeffs=1 -1 1 -1
entry 2: low=1 len=3 coeffs=1 -1 1
entry 3: low=0 len=3 coeffs=1 -1 1
entry 4: low=1 len=2 coeffs=1 -1
```

- **Method:** It multiplies one small matrix for each letter.

### `alexander_polynomial`

**In plain words:** Gives you the Alexander polynomial, a formula that is the same for the same knot. You need it to tell two knots apart.

- **Call:** `result = ricemath.knots.alexander_polynomial(pd)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `pd` | real double matrix, n-by-4 | none | PD code: four edge labels in each row, one row for each crossing. `zeros(0, 4)` is the unknot. | 0 to 20 rows; whole-number labels, each used twice; a valid planar diagram |

- **Result:** A Laurent polynomial in `t`. The unknot gives 1. struct with `low` (lowest exponent), `len` (number of coefficients) and `coeffs` (column of coefficients; entry k has exponent `low+k-1`). No unit.
- **Errors:**
  - The diagram is a link. It has more than 20 crossings. A number is too large for its type.
  The identifier is `ricemath:knots:no_value` when the core has no value for the input, and `ricemath:knots:invalid_input` when an argument breaks the limits above.
  Catch it with `try ... catch err`, or ask for the second result `err`.
- **Example:**

<!-- example: alexander_polynomial -->
```matlab
trefoil = ricemath.knots.braid_closure(struct('strands', 2, 'letters', [1 1 1]));
r = ricemath.knots.alexander_polynomial(trefoil.crossings);
fprintf('low=%.12g len=%.12g coeffs=%s\n', r.low, r.len, ...
        strtrim(sprintf('%.12g ', r.coeffs)));
```
```text
low=-1 len=3 coeffs=1 -1 1
```

- **Method:** It builds the Alexander matrix, removes one row and one column, and takes the determinant exactly.

### `conway_polynomial`

**In plain words:** Gives you the Conway polynomial, the same knot formula in another letter. You need it when you want small whole numbers in front of the powers of `z`.

- **Call:** `result = ricemath.knots.conway_polynomial(pd)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `pd` | real double matrix, n-by-4 | none | PD code: four edge labels in each row, one row for each crossing. `zeros(0, 4)` is the unknot. | 0 to 20 rows; whole-number labels, each used twice; a valid planar diagram |

- **Result:** A polynomial in `z`. The unknot gives 1. struct with `low` (lowest exponent), `len` (number of coefficients) and `coeffs` (column of coefficients; entry k has exponent `low+k-1`). No unit.
- **Errors:**
  - The diagram is a link. It has more than 20 crossings. A number is too large for its type, or the result has too many terms.
  The identifier is `ricemath:knots:no_value` when the core has no value for the input, and `ricemath:knots:invalid_input` when an argument breaks the limits above.
  Catch it with `try ... catch err`, or ask for the second result `err`.
- **Example:**

<!-- example: conway_polynomial -->
```matlab
trefoil = ricemath.knots.braid_closure(struct('strands', 2, 'letters', [1 1 1]));
r = ricemath.knots.conway_polynomial(trefoil.crossings);
fprintf('low=%.12g len=%.12g coeffs=%s\n', r.low, r.len, ...
        strtrim(sprintf('%.12g ', r.coeffs)));
```
```text
low=0 len=3 coeffs=1 0 1
```

- **Method:** It computes the Alexander polynomial and writes it in `z`.

### `knot_determinant`

**In plain words:** Gives you one whole number of a knot. You need it as a quick test: different numbers mean different knots.

- **Call:** `result = ricemath.knots.knot_determinant(pd)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `pd` | real double matrix, n-by-4 | none | PD code: four edge labels in each row, one row for each crossing. `zeros(0, 4)` is the unknot. | 0 to 20 rows; whole-number labels, each used twice; a valid planar diagram |

- **Result:** A whole number. The unknot gives 1. double scalar (a yes-or-no answer is 1 or 0). No unit.
- **Errors:**
  - The diagram is a link. It has more than 20 crossings. The number is too large for its type.
  The identifier is `ricemath:knots:no_value` when the core has no value for the input, and `ricemath:knots:invalid_input` when an argument breaks the limits above.
  Catch it with `try ... catch err`, or ask for the second result `err`.
- **Example:**

<!-- example: knot_determinant -->
```matlab
trefoil = ricemath.knots.braid_closure(struct('strands', 2, 'letters', [1 1 1]));
fprintf('%.12g\n', ricemath.knots.knot_determinant(trefoil.crossings));
```
```text
3
```

- **Method:** It takes the absolute value of the Alexander polynomial at -1.

### `arf_invariant`

**In plain words:** Tells you the Arf invariant of a knot: 0 or 1. You need it to tell apart some knots that other numbers do not separate.

- **Call:** `result = ricemath.knots.arf_invariant(pd)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `pd` | real double matrix, n-by-4 | none | PD code: four edge labels in each row, one row for each crossing. `zeros(0, 4)` is the unknot. | 0 to 20 rows; whole-number labels, each used twice; a valid planar diagram |

- **Result:** 0 or 1. double scalar (a yes-or-no answer is 1 or 0). No unit.
- **Errors:**
  - The diagram is a link. It has more than 20 crossings. A number is too large for its type.
  The identifier is `ricemath:knots:no_value` when the core has no value for the input, and `ricemath:knots:invalid_input` when an argument breaks the limits above.
  Catch it with `try ... catch err`, or ask for the second result `err`.
- **Example:**

<!-- example: arf_invariant -->
```matlab
trefoil = ricemath.knots.braid_closure(struct('strands', 2, 'letters', [1 1 1]));
fprintf('%.12g\n', ricemath.knots.arf_invariant(trefoil.crossings));
```
```text
1
```

- **Method:** It reads the coefficient of `z` squared in the Conway polynomial, modulo 2.

### `kauffman_bracket`

**In plain words:** Gives you the Kauffman bracket, a raw formula that you make from the diagram. You need it as the first step of the Jones polynomial.

- **Call:** `result = ricemath.knots.kauffman_bracket(pd)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `pd` | real double matrix, n-by-4 | none | PD code: four edge labels in each row, one row for each crossing. `zeros(0, 4)` is the unknot. | 0 to 24 rows; whole-number labels, each used twice; a valid planar diagram |

- **Result:** A Laurent polynomial in `A`. The unknot gives 1. struct with `low` (lowest exponent), `len` (number of coefficients) and `coeffs` (column of coefficients; entry k has exponent `low+k-1`). No unit.
- **Errors:**
  - The diagram has more than 24 crossings. A number is too large, or the result has too many terms.
  The identifier is `ricemath:knots:no_value` when the core has no value for the input, and `ricemath:knots:invalid_input` when an argument breaks the limits above.
  Catch it with `try ... catch err`, or ask for the second result `err`.
- **Example:**

<!-- example: kauffman_bracket -->
```matlab
trefoil = ricemath.knots.braid_closure(struct('strands', 2, 'letters', [1 1 1]));
r = ricemath.knots.kauffman_bracket(trefoil.crossings);
fprintf('low=%.12g len=%.12g coeffs=%s\n', r.low, r.len, ...
        strtrim(sprintf('%.12g ', r.coeffs)));
```
```text
low=-7 len=13 coeffs=1 0 0 0 -1 0 0 0 0 0 0 0 -1
```

- **Method:** It sums over all smoothings of all crossings. That is 2 to the power of the crossing count states.

### `jones_polynomial`

**In plain words:** Gives you the Jones polynomial, a well known knot formula. You need it to tell a knot from its mirror image, and to tell many knots apart.

- **Call:** `result = ricemath.knots.jones_polynomial(pd)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `pd` | real double matrix, n-by-4 | none | PD code: four edge labels in each row, one row for each crossing. `zeros(0, 4)` is the unknot. | 0 to 24 rows; whole-number labels, each used twice; a valid planar diagram |

- **Result:** A Laurent polynomial in `s`, where `s` squared is `t`. For a knot all powers are even. struct with `low` (lowest exponent), `len` (number of coefficients) and `coeffs` (column of coefficients; entry k has exponent `low+k-1`). No unit.
- **Errors:**
  - The diagram has more than 24 crossings. A number is too large, or the result has too many terms.
  The identifier is `ricemath:knots:no_value` when the core has no value for the input, and `ricemath:knots:invalid_input` when an argument breaks the limits above.
  Catch it with `try ... catch err`, or ask for the second result `err`.
- **Example:**

<!-- example: jones_polynomial -->
```matlab
trefoil = ricemath.knots.braid_closure(struct('strands', 2, 'letters', [1 1 1]));
r = ricemath.knots.jones_polynomial(trefoil.crossings);
fprintf('low=%.12g len=%.12g coeffs=%s\n', r.low, r.len, ...
        strtrim(sprintf('%.12g ', r.coeffs)));
```
```text
low=2 len=7 coeffs=1 0 0 0 1 0 -1
```

- **Method:** It computes the bracket and multiplies it by a factor that uses the writhe.

### `homfly_polynomial`

**In plain words:** Gives you the HOMFLY-PT polynomial, a formula with two letters. It holds more than the Jones and Alexander formulas. You need it for a fine test of two knots.

- **Call:** `result = ricemath.knots.homfly_polynomial(pd)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `pd` | real double matrix, n-by-4 | none | PD code: four edge labels in each row, one row for each crossing. `zeros(0, 4)` is the unknot. | 0 to 20 rows; whole-number labels, each used twice; a valid planar diagram |

- **Result:** A polynomial in `v` and `z` with exact whole coefficients. The powers of `v` run from -32 to 31, and the powers of `z` from -12 to 19. struct with `coeffs`, a 64-by-32 matrix. `coeffs(v+33, z+13)` is the coefficient of v^v z^z, for v from -32 to 31 and z from -12 to 19. No unit.
- **Errors:**
  - The diagram has more than 20 crossings. A coefficient is too large. A power is outside the range.
  The identifier is `ricemath:knots:no_value` when the core has no value for the input, and `ricemath:knots:invalid_input` when an argument breaks the limits above.
  Catch it with `try ... catch err`, or ask for the second result `err`.
- **Example:**

<!-- example: homfly_polynomial -->
```matlab
trefoil = ricemath.knots.braid_closure(struct('strands', 2, 'letters', [1 1 1]));
h = ricemath.knots.homfly_polynomial(trefoil.crossings);
fprintf('sum of coefficients: %.12g\n', sum(h.coeffs(:)));
```
```text
sum of coefficients: 2
```

- **Method:** It uses the skein rule: it changes a crossing and smooths it, step by step.

### `braid_index_lower_bound`

**In plain words:** Tells you the least number of strands that a braid needs to make this knot. The true number is this number or more. You need it to judge how complex a knot is.

- **Call:** `result = ricemath.knots.braid_index_lower_bound(pd)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `pd` | real double matrix, n-by-4 | none | PD code: four edge labels in each row, one row for each crossing. `zeros(0, 4)` is the unknot. | 0 to 20 rows; whole-number labels, each used twice; a valid planar diagram |

- **Result:** A whole number, at least 1. The unknot gives 1. double scalar (a yes-or-no answer is 1 or 0). No unit.
- **Errors:**
  - The diagram has more than 20 crossings. The HOMFLY-PT polynomial does not fit its type.
  The identifier is `ricemath:knots:no_value` when the core has no value for the input, and `ricemath:knots:invalid_input` when an argument breaks the limits above.
  Catch it with `try ... catch err`, or ask for the second result `err`.
- **Example:**

<!-- example: braid_index_lower_bound -->
```matlab
trefoil = ricemath.knots.braid_closure(struct('strands', 2, 'letters', [1 1 1]));
fprintf('%.12g\n', ricemath.knots.braid_index_lower_bound(trefoil.crossings));
```
```text
2
```

- **Method:** It takes the width of the `v` powers of the HOMFLY-PT polynomial, halves it and adds 1.

### `is_alternating`

**In plain words:** Tells you if the string goes over, under, over, under all along each loop. You need it because alternating knots have simpler rules.

- **Call:** `result = ricemath.knots.is_alternating(pd)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `pd` | real double matrix, n-by-4 | none | PD code: four edge labels in each row, one row for each crossing. `zeros(0, 4)` is the unknot. | 0 to 64 rows; whole-number labels, each used twice; a valid planar diagram |

- **Result:** `true` or `false`. The empty diagram gives `true`. double scalar (a yes-or-no answer is 1 or 0). No unit.
- **Errors:**
  - The core does not fail on a valid input. A bad argument (wrong size, class or label) raises `ricemath:knots:invalid_input`.
  Catch it with `try ... catch err`, or ask for the second result `err`.
- **Example:**

<!-- example: is_alternating -->
```matlab
trefoil = ricemath.knots.braid_closure(struct('strands', 2, 'letters', [1 1 1]));
fprintf('%.12g\n', ricemath.knots.is_alternating(trefoil.crossings));
```
```text
1
```

- **Method:** It follows each loop and checks that each crossing swaps over and under.

### `kink_count`

**In plain words:** Tells you how many small twists a diagram has. You need it to see if you can make the diagram simpler.

- **Call:** `result = ricemath.knots.kink_count(pd)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `pd` | real double matrix, n-by-4 | none | PD code: four edge labels in each row, one row for each crossing. `zeros(0, 4)` is the unknot. | 0 to 64 rows; whole-number labels, each used twice; a valid planar diagram |

- **Result:** A whole number. double scalar (a yes-or-no answer is 1 or 0). No unit.
- **Errors:**
  - The core does not fail on a valid input. A bad argument (wrong size, class or label) raises `ricemath:knots:invalid_input`.
  Catch it with `try ... catch err`, or ask for the second result `err`.
- **Example:**

<!-- example: kink_count -->
```matlab
curl = ricemath.knots.braid_closure(struct('strands', 2, 'letters', [1]));
fprintf('%.12g\n', ricemath.knots.kink_count(curl.crossings));
```
```text
1
```

- **Method:** It looks for a crossing whose two edges join each other.

### `remove_kinks`

**In plain words:** Removes all small twists from a diagram. You need it as a first step, because a diagram with fewer crossings runs faster in the other functions.

- **Call:** `[diagram, circles] = ricemath.knots.remove_kinks(pd)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `pd` | real double matrix, n-by-4 | none | PD code: four edge labels in each row, one row for each crossing. `zeros(0, 4)` is the unknot. | 0 to 64 rows; whole-number labels, each used twice; a valid planar diagram |

- **Result:** A pair: the new diagram and the count of kinks that it removed. two results: a struct `count`, `crossings`, `signs` (the new diagram) and `circles` (a double: the dropped circles). No unit.
- **Errors:**
  - A smoothing in the work does not give a valid diagram.
  The identifier is `ricemath:knots:no_value` when the core has no value for the input, and `ricemath:knots:invalid_input` when an argument breaks the limits above.
  Catch it with `try ... catch err`, or ask for the second result `err`.
- **Example:**

<!-- example: remove_kinks -->
```matlab
curl = ricemath.knots.braid_closure(struct('strands', 2, 'letters', [1]));
[d, circles] = ricemath.knots.remove_kinks(curl.crossings);
fprintf('count=%.12g\n', d.count);
fprintf('crossings: %s\n', strtrim(sprintf('%.12g ', d.crossings')));
fprintf('signs: %s\n', strtrim(sprintf('%.12g ', d.signs)));
fprintf('dropped circles: %.12g\n', circles);
```
```text
count=0
crossings: 
signs: 
dropped circles: 0
```

- **Method:** It smooths the crossing of each kink, one at a time, until none is left.

### `mirror`

**In plain words:** Gives you the mirror image of a diagram. You need it to test if a knot is the same as its mirror image.

- **Call:** `result = ricemath.knots.mirror(pd)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `pd` | real double matrix, n-by-4 | none | PD code: four edge labels in each row, one row for each crossing. `zeros(0, 4)` is the unknot. | 0 to 64 rows; whole-number labels, each used twice; a valid planar diagram |

- **Result:** A new PD code with each crossing changed from over to under. The labels stay. struct with `count` (number of crossings), `crossings` (count-by-4 PD code) and `signs` (count-by-1 column of +1 or -1). No unit.
- **Errors:**
  - The core does not fail on a valid input. A bad argument (wrong size, class or label) raises `ricemath:knots:invalid_input`.
  Catch it with `try ... catch err`, or ask for the second result `err`.
- **Example:**

<!-- example: mirror -->
```matlab
trefoil = ricemath.knots.braid_closure(struct('strands', 2, 'letters', [1 1 1]));
d = ricemath.knots.mirror(trefoil.crossings);
fprintf('count=%.12g\n', d.count);
fprintf('crossings: %s\n', strtrim(sprintf('%.12g ', d.crossings')));
fprintf('signs: %s\n', strtrim(sprintf('%.12g ', d.signs)));
```
```text
count=3
crossings: 1 4 2 5 5 2 6 3 3 6 4 1
signs: -1 -1 -1
```

- **Method:** It swaps the over and under strand at each crossing.

### `is_plus_adequate`

**In plain words:** Tells you if a diagram passes the plus adequacy test. A diagram that passes it shows its crossing count in the Jones polynomial. You need it to know how good a diagram is.

- **Call:** `result = ricemath.knots.is_plus_adequate(pd)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `pd` | real double matrix, n-by-4 | none | PD code: four edge labels in each row, one row for each crossing. `zeros(0, 4)` is the unknot. | 0 to 64 rows; whole-number labels, each used twice; a valid planar diagram |

- **Result:** `true` or `false`. double scalar (a yes-or-no answer is 1 or 0). No unit.
- **Errors:**
  - The core does not fail on a valid input. A bad argument (wrong size, class or label) raises `ricemath:knots:invalid_input`.
  Catch it with `try ... catch err`, or ask for the second result `err`.
- **Example:**

<!-- example: is_plus_adequate -->
```matlab
trefoil = ricemath.knots.braid_closure(struct('strands', 2, 'letters', [1 1 1]));
fprintf('%.12g\n', ricemath.knots.is_plus_adequate(trefoil.crossings));
```
```text
1
```

- **Method:** It smooths each crossing the A way, and tests that the two arcs at each crossing lie on different circles.

### `is_minus_adequate`

**In plain words:** Tells you if a diagram passes the minus adequacy test. It is the same test with the other smoothing. You need it together with `is_plus_adequate`.

- **Call:** `result = ricemath.knots.is_minus_adequate(pd)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `pd` | real double matrix, n-by-4 | none | PD code: four edge labels in each row, one row for each crossing. `zeros(0, 4)` is the unknot. | 0 to 64 rows; whole-number labels, each used twice; a valid planar diagram |

- **Result:** `true` or `false`. double scalar (a yes-or-no answer is 1 or 0). No unit.
- **Errors:**
  - The core does not fail on a valid input. A bad argument (wrong size, class or label) raises `ricemath:knots:invalid_input`.
  Catch it with `try ... catch err`, or ask for the second result `err`.
- **Example:**

<!-- example: is_minus_adequate -->
```matlab
trefoil = ricemath.knots.braid_closure(struct('strands', 2, 'letters', [1 1 1]));
fprintf('%.12g\n', ricemath.knots.is_minus_adequate(trefoil.crossings));
```
```text
1
```

- **Method:** It smooths each crossing the B way, and tests that the two arcs at each crossing lie on different circles.

### `all_a_state_circles`

**In plain words:** Tells you how many circles you get when you smooth every crossing the A way. You need it for the adequacy tests and for the width of the bracket.

- **Call:** `result = ricemath.knots.all_a_state_circles(pd)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `pd` | real double matrix, n-by-4 | none | PD code: four edge labels in each row, one row for each crossing. `zeros(0, 4)` is the unknot. | 0 to 64 rows; whole-number labels, each used twice; a valid planar diagram |

- **Result:** A whole number. The empty diagram gives 1. double scalar (a yes-or-no answer is 1 or 0). No unit.
- **Errors:**
  - The core does not fail on a valid input. A bad argument (wrong size, class or label) raises `ricemath:knots:invalid_input`.
  Catch it with `try ... catch err`, or ask for the second result `err`.
- **Example:**

<!-- example: all_a_state_circles -->
```matlab
trefoil = ricemath.knots.braid_closure(struct('strands', 2, 'letters', [1 1 1]));
fprintf('%.12g\n', ricemath.knots.all_a_state_circles(trefoil.crossings));
```
```text
2
```

- **Method:** It joins the edges of each smoothing and counts the groups.

### `all_b_state_circles`

**In plain words:** Tells you how many circles you get when you smooth every crossing the B way. You need it together with `all_a_state_circles`.

- **Call:** `result = ricemath.knots.all_b_state_circles(pd)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `pd` | real double matrix, n-by-4 | none | PD code: four edge labels in each row, one row for each crossing. `zeros(0, 4)` is the unknot. | 0 to 64 rows; whole-number labels, each used twice; a valid planar diagram |

- **Result:** A whole number. The empty diagram gives 1. double scalar (a yes-or-no answer is 1 or 0). No unit.
- **Errors:**
  - The core does not fail on a valid input. A bad argument (wrong size, class or label) raises `ricemath:knots:invalid_input`.
  Catch it with `try ... catch err`, or ask for the second result `err`.
- **Example:**

<!-- example: all_b_state_circles -->
```matlab
trefoil = ricemath.knots.braid_closure(struct('strands', 2, 'letters', [1 1 1]));
fprintf('%.12g\n', ricemath.knots.all_b_state_circles(trefoil.crossings));
```
```text
3
```

- **Method:** It joins the edges of each smoothing and counts the groups.

### `fox_coloring_count`

**In plain words:** Tells you how many ways you can colour the edges with numbers modulo a prime so that the colour rule holds at each crossing. You need it to tell knots apart.

- **Call:** `[lo, hi] = ricemath.knots.fox_coloring_count(pd, p)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `pd` | real double matrix, n-by-4 | none | PD code: four edge labels in each row, one row for each crossing. `zeros(0, 4)` is the unknot. | 0 to 64 rows; whole-number labels, each used twice; a valid planar diagram |
| `p` | double, scalar or array | none | Prime for the colouring. | prime, 2 to 65535; arrays of equal size broadcast |

- **Result:** A whole number. It includes the colourings that use one colour only. The unknot gives `p`. two results `lo` and `hi` (doubles). The count is `lo + 2^64 * hi`. No unit.
- **Errors:**
  - `p` is not a prime below 65536. The count does not fit its type.
  The identifier is `ricemath:knots:no_value` when the core has no value for the input, and `ricemath:knots:invalid_input` when an argument breaks the limits above.
  Catch it with `try ... catch err`, or ask for the second result `err`.
- **Example:**

<!-- example: fox_coloring_count -->
```matlab
trefoil = ricemath.knots.braid_closure(struct('strands', 2, 'letters', [1 1 1]));
[lo, hi] = ricemath.knots.fox_coloring_count(trefoil.crossings, 3);
fprintf('%.12g\n', lo + 2^64 * hi);
```
```text
9
```

- **Method:** It solves the colour rule as a set of linear equations modulo `p`.

### `fox_coloring_count_mod`

**In plain words:** Tells you the same count for any modulus, not only a prime. You need it when you work modulo 4, 6 or 9.

- **Call:** `[lo, hi] = ricemath.knots.fox_coloring_count_mod(pd, n)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `pd` | real double matrix, n-by-4 | none | PD code: four edge labels in each row, one row for each crossing. `zeros(0, 4)` is the unknot. | 0 to 64 rows; whole-number labels, each used twice; a valid planar diagram |
| `n` | double, scalar or array | none | Modulus for the colouring. | whole number, 2 to 65535; arrays broadcast |

- **Result:** A whole number. It includes the colourings that use one colour only. The unknot gives `n`. two results `lo` and `hi` (doubles). The count is `lo + 2^64 * hi`. No unit.
- **Errors:**
  - `n` is outside the range 2 to 65535. The count does not fit its type.
  The identifier is `ricemath:knots:no_value` when the core has no value for the input, and `ricemath:knots:invalid_input` when an argument breaks the limits above.
  Catch it with `try ... catch err`, or ask for the second result `err`.
- **Example:**

<!-- example: fox_coloring_count_mod -->
```matlab
trefoil = ricemath.knots.braid_closure(struct('strands', 2, 'letters', [1 1 1]));
[lo, hi] = ricemath.knots.fox_coloring_count_mod(trefoil.crossings, 5);
fprintf('%.12g\n', lo + 2^64 * hi);
```
```text
5
```

- **Method:** It reduces the equations for each prime power of `n` and combines the results.

### `is_fox_colorable`

**In plain words:** Tells you if a diagram has a colouring with at least two different colours modulo `n`. You need it for a quick yes or no.

- **Call:** `result = ricemath.knots.is_fox_colorable(pd, n)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `pd` | real double matrix, n-by-4 | none | PD code: four edge labels in each row, one row for each crossing. `zeros(0, 4)` is the unknot. | 0 to 64 rows; whole-number labels, each used twice; a valid planar diagram |
| `n` | double, scalar or array | none | Modulus for the colouring. | whole number, 2 to 65535; arrays broadcast |

- **Result:** `true` or `false`. double scalar (a yes-or-no answer is 1 or 0). No unit.
- **Errors:**
  - `n` is outside the range 2 to 65535.
  The identifier is `ricemath:knots:no_value` when the core has no value for the input, and `ricemath:knots:invalid_input` when an argument breaks the limits above.
  Catch it with `try ... catch err`, or ask for the second result `err`.
- **Example:**

<!-- example: is_fox_colorable -->
```matlab
trefoil = ricemath.knots.braid_closure(struct('strands', 2, 'letters', [1 1 1]));
fprintf('%.12g\n', ricemath.knots.is_fox_colorable(trefoil.crossings, 3));
```
```text
1
```

- **Method:** It compares the number of colourings with the number of one-colour ones.

### `is_tricolorable`

**In plain words:** Tells you if a diagram can be coloured with three colours and at least two different colours. You need it to prove that a knot is not the unknot.

- **Call:** `result = ricemath.knots.is_tricolorable(pd)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `pd` | real double matrix, n-by-4 | none | PD code: four edge labels in each row, one row for each crossing. `zeros(0, 4)` is the unknot. | 0 to 64 rows; whole-number labels, each used twice; a valid planar diagram |

- **Result:** `true` or `false`. double scalar (a yes-or-no answer is 1 or 0). No unit.
- **Errors:**
  - The core does not fail on a valid input. A bad argument (wrong size, class or label) raises `ricemath:knots:invalid_input`.
  Catch it with `try ... catch err`, or ask for the second result `err`.
- **Example:**

<!-- example: is_tricolorable -->
```matlab
trefoil = ricemath.knots.braid_closure(struct('strands', 2, 'letters', [1 1 1]));
fprintf('%.12g\n', ricemath.knots.is_tricolorable(trefoil.crossings));
```
```text
1
```

- **Method:** It checks for a colouring modulo 3 that is not constant.

### `version`

**In plain words:** Gives you the version text of the library.

- **Call:** `text = ricemath.knots.version()`
- **Inputs:** none.
- **Result:** char row vector, the version of the Rust core.
- **Errors:** none in normal use. `[text, err] = ricemath.knots.version()` is accepted, and `err` is empty.
- **Example:**

<!-- example: version -->
```matlab
disp(ricemath.knots.version());
```
```text
0.1.1
```

- **Method:** It returns the version text that the Rust core holds.

## Errors

A call that fails raises an error. `result = ricemath.knots.writhe(pd)` raises it. `[result, err] = ricemath.knots.writhe(pd)` returns empty results and a struct `err` instead of raising. When a function has two results already, `err` is the last one: `[lo, hi, err] = ricemath.knots.fox_coloring_count(pd, p)` and `[diagram, circles, err] = ricemath.knots.remove_kinks(pd)`.

- **Identifiers:** `ricemath:knots:` plus `invalid_input` (an argument breaks a limit), `no_value` (the core has no value: a link given to a knot-only function, a crossing limit, a number too large), `null_pointer`, `panic`, `unknown_error` or `unknown`.
- **How to catch:** `try ... catch err`, then read `err.identifier`. A wrong function name or argument count also raises.
- **Fields of `err`:** `code`, `kind`, `kind_name`, `position` (zero-based argument, -1 if none), `field`, `reason`, `set`, `expected`, `found`, `index`, `expected_value`, `found_value`.
- The first failed array element empties all results. No error state stays after the call.

## Number types

All results are double. The core uses exact integers. A double holds a whole number exactly only up to 2^53 (9007199254740991). Above that, a coefficient, a determinant or a Fox count can lose digits. A Fox count is `lo + 2^64 * hi`; combining the two words can lose more. There is no single precision mode, and no arbitrary-precision output.

## Accuracy

The results were compared bit for bit with exact results from an independent calculation, for every function, with no tolerance. The largest error is 0 for every value up to 2^53 - 1. Above that limit, the conversion to double rounds to the nearest double (see Number types).

## Release notes

Newest first. Only changes that a MATLAB or Octave user can see are listed. The full list is in [CHANGELOG.md](https://github.com/ricemath/ricemath-knots/blob/main/CHANGELOG.md).

- **Unreleased:** the `ricemath.knots` package for MATLAB and Octave, with every function of the library. It is in this repository only. It is not in a registry.

## Help

Open a question or a bug report on the [issues page](https://github.com/ricemath/ricemath-knots/issues).

## Technical notes

This part is for maintainers. It tells how the binding is made and how it is checked.

### Status

The `ricemath.knots` functions are not published; no File Exchange upload or registry release exists. Octave 8 or newer is required. One MEX gateway calls the Rust C library. Binary packages require the same platform and Octave ABI as their MEX file.

### Build details

```sh
nice -n 10 cargo build --offline --locked -j 2 --release -p ricemath-knots-capi
mkdir -p target/matlab
CFLAGS="-std=c99 -Wall -Wextra -Werror" mkoctfile --mex -Icapi/include -Imatlab/src -Imatlab/generated matlab/src/mex_core.c target/release/libricemath_knots_capi.a -ldl -lpthread -lm -o target/matlab/ricemath_knots_mex.mex
```

### Gateway and layers

One MEX gateway (`matlab/src/mex_core.c`) calls the Rust C library. The wrappers in `matlab/generated/+ricemath/+knots/` come from `tools/matlab/gen_mex.py`. Change them only through that tool.

### API table

Prefix calls with `ricemath.knots.`. Numeric inputs are converted to double; numeric results and fields are double, including booleans 0/1. All quantities are dimensionless. `pd` is real n-by-4, at most 64 crossings; `zeros(0, 4)` is one unknot. Labels determine orientation ([C API](c-api.md)); pass returned `.crossings` to diagram calls. Braids have `strands` (2..16), real vector `letters` (at most 64, nonzero, absolute value below strands; empty allowed). Indices are zero-based. Integer arrays broadcast by equal element counts; the last nonscalar determines shape. Struct results need scalar parameters.

| C export | MATLAB call (prefix omitted) | Arguments | Results |
|---|---|---|---|
| `rm_knots_version` | `version()` | none | text |
| `rm_knots_alexander_polynomial`<br>`rm_knots_conway_polynomial`<br>`rm_knots_jones_polynomial`<br>`rm_knots_kauffman_bracket` | `alexander_polynomial(pd)`<br>`conway_polynomial(pd)`<br>`jones_polynomial(pd)`<br>`kauffman_bracket(pd)` | pd: PD code, real n-by-4 matrix (no unit).<br>pd: PD code, real n-by-4 matrix (no unit).<br>pd: PD code, real n-by-4 matrix (no unit).<br>pd: PD code, real n-by-4 matrix (no unit). | out: struct low, len, coeffs. |
| `rm_knots_all_a_state_circles`<br>`rm_knots_all_b_state_circles`<br>`rm_knots_braid_index_lower_bound`<br>`rm_knots_component_count`<br>`rm_knots_kink_count`<br>`rm_knots_seifert_circle_count` | `all_a_state_circles(pd)`<br>`all_b_state_circles(pd)`<br>`braid_index_lower_bound(pd)`<br>`component_count(pd)`<br>`kink_count(pd)`<br>`seifert_circle_count(pd)` | pd: PD code, real n-by-4 matrix (no unit).<br>pd: PD code, real n-by-4 matrix (no unit).<br>pd: PD code, real n-by-4 matrix (no unit).<br>pd: PD code, real n-by-4 matrix (no unit).<br>pd: PD code, real n-by-4 matrix (no unit).<br>pd: PD code, real n-by-4 matrix (no unit). | out: count, as double. |
| `rm_knots_arf_invariant`<br>`rm_knots_is_alternating`<br>`rm_knots_is_minus_adequate`<br>`rm_knots_is_plus_adequate`<br>`rm_knots_is_tricolorable`<br>`rm_knots_writhe` | `arf_invariant(pd)`<br>`is_alternating(pd)`<br>`is_minus_adequate(pd)`<br>`is_plus_adequate(pd)`<br>`is_tricolorable(pd)`<br>`writhe(pd)` | pd: PD code, real n-by-4 matrix (no unit).<br>pd: PD code, real n-by-4 matrix (no unit).<br>pd: PD code, real n-by-4 matrix (no unit).<br>pd: PD code, real n-by-4 matrix (no unit).<br>pd: PD code, real n-by-4 matrix (no unit).<br>pd: PD code, real n-by-4 matrix (no unit). | out: integer, as double. |
| `rm_knots_braid_closure` | `braid_closure(b)` | b: braid, struct strands, letters. | out: struct count, crossings, signs. |
| `rm_knots_braids_equal`<br>`rm_knots_sigma_compare` | `braids_equal(a, b)`<br>`sigma_compare(a, b)` | a: braid, struct strands, letters.; b: braid, struct strands, letters.<br>a: braid, struct strands, letters.; b: braid, struct strands, letters. | out: integer, as double. |
| `rm_knots_burau_matrix` | `burau_matrix(b)` | b: braid, struct strands, letters (real vector; empty allowed). | out: strands-squared column of structs low, len, coeffs. |
| `rm_knots_exponent_sum`<br>`rm_knots_is_trivial_braid` | `exponent_sum(b)`<br>`is_trivial_braid(b)` | b: braid, struct strands, letters.<br>b: braid, struct strands, letters. | out: integer, as double. |
| `rm_knots_fox_coloring_count`<br>`rm_knots_fox_coloring_count_mod` | `fox_coloring_count(pd, p)`<br>`fox_coloring_count_mod(pd, n)` | pd: PD code, real n-by-4 matrix (no unit).; p: unsigned integer (no unit); arrays broadcast.<br>pd: PD code, real n-by-4 matrix (no unit).; n: unsigned integer (no unit); arrays broadcast. | out_lo: unsigned integer, as double.; out_hi: unsigned integer, as double. |
| `rm_knots_handle_reduce` | `handle_reduce(b)` | b: braid, struct strands, letters. | out: struct strands, len, letters. |
| `rm_knots_homfly_polynomial` | `homfly_polynomial(pd)` | pd: PD code, real n-by-4 matrix (no unit). | out: struct coeffs, 64-by-32. |
| `rm_knots_is_fox_colorable` | `is_fox_colorable(pd, n)` | pd: PD code, real n-by-4 matrix (no unit).; n: unsigned integer (no unit); arrays broadcast. | out: integer, as double. |
| `rm_knots_knot_determinant` | `knot_determinant(pd)` | pd: PD code, real n-by-4 matrix (no unit). | out: unsigned integer, as double. |
| `rm_knots_linking_number` | `linking_number(pd, i, j)` | pd: PD code, real n-by-4 matrix (no unit).; i: zero-based index (no unit); arrays broadcast.; j: zero-based index (no unit); arrays broadcast. | out: integer, as double. |
| `rm_knots_mirror` | `mirror(pd)` | pd: PD code, real n-by-4 matrix (no unit). | out: struct count, crossings, signs. |
| `rm_knots_remove_kinks` | `remove_kinks(pd)` | pd: PD code, real n-by-4 matrix (no unit). | out: struct count, crossings, signs.; out_circles: count, as double. |
Laurent `coeffs` is a column: entry k has exponent `low+k-1`; variables are A (bracket), s=t^(1/2) (Jones), t (Alexander/Burau), z (Conway). HOMFLY-PT `coeffs(v+33,z+13)` covers v=-32..31, z=-12..19. Burau entries form a row-major column. Diagram `crossings` is n-by-4 and `signs` n-by-1; braid `letters` is a column. Fox counts are `lo+2^64*hi`. Bracket/Jones allow 24 crossings; Alexander, Conway, determinant and HOMFLY-PT allow 20; knot-only calls reject links. Capacity and arithmetic overflow give `no_value`. Exponential algorithms have no execution-time guarantee.
`result = ricemath.knots.writhe(pd)` raises on failure; `[result, err] = ricemath.knots.writhe(pd)` returns empty `err` on success, empty results and copied error detail on failure. Existing two-result calls append `err`: `[lo, hi, err] = ricemath.knots.fox_coloring_count(pd, p)` and `[diagram, circles, err] = ricemath.knots.remove_kinks(pd)`. Omitting `err` preserves exceptions; `version` supports optional empty `err`. Identifiers are `ricemath:knots:` plus `invalid_input`, `no_value`, `null_pointer`, `panic`, `unknown_error` or `unknown`. Gateway name/arity errors raise. The first failed array element empties all results; no error state persists.
Error fields: `code`, `kind`, `kind_name`, `position` (zero-based C argument, -1 if absent), `field`, `reason`, `set`, `expected`, `found`, `index`, `expected_value`, `found_value`. Full status is `kind+256*(position+1)` when an argument is identified. Presence bits 1,2,4,8,16 select the five numeric detail fields; current errors have zero bits and numeric payloads. Conversion failures also return detail.


### Lint and tests

```sh
python3 -I tools/matlab/gen_mex.py --check
mh_style matlab
mh_lint matlab
mh_metric --ci matlab
nice -n 10 cargo run --offline --locked -j 2 --quiet -p ricemath-knots-wasm --example fixture_results > target/matlab/fixture_results.tsv
RICEMATH_KNOTS_RESULTS="$PWD/target/matlab/fixture_results.tsv" octave --no-gui --no-window-system --norc --quiet --eval "addpath('matlab/src', 'matlab/generated', 'target/matlab', 'matlab/tests'); exit(run_tests())"
tools/gate.sh
```
The gate checks generation, installed miss_hit tools, strict GCC gateway lint and installed clang-tidy/cppcheck, builds the MEX, and runs every `matlab/tests/test_*.m` through `run_tests.m`. Tests cover shapes, errors, replay, example equality and package installation; Octave tests must finish within one minute. Exceptions use `% mh:ignore_style -- <reason>` or `%| pragma Justify(mh_metric, "<metric>", "<reason>");` on the smallest item. Change generated wrappers only through `tools/matlab/gen_mex.py`.

### Precision tests

The core uses exact integers; binary64 boundary conversions can lose precision above 2^53, including coefficients, determinants and either Fox word. Combining words can lose further precision; arbitrary-precision output is unavailable. Fixture replay in `test_docs.m` compares `num2hex` bits after decoding native integer words and converting to double, with no tolerance. It checks full status and detail fields; the producer supplies no reason text. Named coverage assertions detect functions without rows or bindings (currently neither).

### Example files

[example.m](https://github.com/ricemath/ricemath-knots/blob/main/matlab/examples/example.m) closes a braid and calls other modules. `test_docs.m` compares its code and each output line with the blocks in Quick start, and replays every block marked `example:` in this page.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-knots/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-knots/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
