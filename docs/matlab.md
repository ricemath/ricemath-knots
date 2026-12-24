# ricemath.knots, for MATLAB and Octave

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

The package name is `ricemath.knots`. It is supplied in this checkout, with no registry download.
Build from the repository root. A MEX file is a native extension loaded by MATLAB or Octave.
Use a Rust toolchain and a C compiler. Octave needs version 8 or newer and `mkoctfile`.
The commands below target Linux. Rebuild for each platform and host ABI (binary interface).
MATLAB uses the R2018a MEX API. MATLAB execution is not checked here; use a compatible
MATLAB release and compiler. The build flags for other platforms can differ.
No `import` is needed. Use the full `ricemath.knots.` name after `addpath`.

### Octave build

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
Use `pkg unload ricemath-knots` and `pkg uninstall ricemath-knots` to unload and remove the package. 

### MATLAB build

Build the static library above, create `target/matlab`, then run this Linux command in MATLAB (adapt link flags on other platforms). MATLAB is not run by the project checks; run `checkcode` in MATLAB. The package builder uses Octave.
```matlab
mex('-R2018a', '-Icapi/include', '-Imatlab/src', '-Imatlab/generated', 'CFLAGS=$CFLAGS -std=c99', 'matlab/src/mex_core.c', 'target/release/libricemath_knots_capi.a', '-ldl', '-lpthread', '-lm', '-outdir', 'target/matlab', '-output', 'ricemath_knots_mex');
addpath('matlab/src', 'matlab/generated', 'target/matlab');
```

## Quick start

[example.m](https://github.com/ricemath/ricemath-knots/blob/main/matlab/examples/example.m) closes a braid and calls other modules; `test_docs.m` compares its code and each output line with these blocks.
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

Catch a raised error with `try` and `catch`:

<!-- replay -->
```matlab
try
    ricemath.knots.linking_number(zeros(0, 4), 0, 1);
catch err
    fprintf('%s\n', err.identifier);
end
```
```text
ricemath:knots:invalid_input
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


Prefix calls with `ricemath.knots.`. Numeric inputs are converted to double; numeric results and fields are double, including booleans 0/1. All quantities are dimensionless. `pd` is real n-by-4, at most 64 crossings; `zeros(0, 4)` is one unknot. Labels determine orientation ([C API](https://github.com/ricemath/ricemath-knots/blob/main/docs/c-api.md)); pass returned `.crossings` to diagram calls. Braids have `strands` (2..16), real vector `letters` (at most 64, nonzero, absolute value below strands; empty allowed). Indices are zero-based. Integer arrays broadcast by equal element counts; the last nonscalar determines shape. Struct results need scalar parameters.

All input numbers, including `single`, are converted to double. There is no single precision output.

- [alexander_polynomial](#alexander_polynomial)
- [all_a_state_circles](#all_a_state_circles)
- [all_b_state_circles](#all_b_state_circles)
- [arf_invariant](#arf_invariant)
- [braid_closure](#braid_closure)
- [braid_index_lower_bound](#braid_index_lower_bound)
- [braids_equal](#braids_equal)
- [burau_matrix](#burau_matrix)
- [component_count](#component_count)
- [conway_polynomial](#conway_polynomial)
- [exponent_sum](#exponent_sum)
- [fox_coloring_count](#fox_coloring_count)
- [fox_coloring_count_mod](#fox_coloring_count_mod)
- [handle_reduce](#handle_reduce)
- [homfly_polynomial](#homfly_polynomial)
- [is_alternating](#is_alternating)
- [is_fox_colorable](#is_fox_colorable)
- [is_minus_adequate](#is_minus_adequate)
- [is_plus_adequate](#is_plus_adequate)
- [is_tricolorable](#is_tricolorable)
- [is_trivial_braid](#is_trivial_braid)
- [jones_polynomial](#jones_polynomial)
- [kauffman_bracket](#kauffman_bracket)
- [kink_count](#kink_count)
- [knot_determinant](#knot_determinant)
- [linking_number](#linking_number)
- [mirror](#mirror)
- [remove_kinks](#remove_kinks)
- [seifert_circle_count](#seifert_circle_count)
- [sigma_compare](#sigma_compare)
- [writhe](#writhe)
- [version](#version)

### alexander_polynomial

**In plain words:** Gives you the Alexander polynomial, a formula that is the same for the same knot. You need it to tell two knots apart.

**Call:** `out = ricemath.knots.alexander_polynomial(pd)`.

**Inputs:**

| Name | Type and size | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `pd` | Real numeric c-by-4 matrix; single or double, converted to double | None | PD code: four edge labels for each crossing | 0..20 crossings; labels 1..2c, each twice; planar and oriented; one component only |

**Result:** All values have no unit. Numeric outputs use double, including when inputs use single. Scalar struct. `low` is the lowest exponent; `len` is the coefficient count; `coeffs` is a double column of length `len`. Entry k has exponent `low+k-1` in `t`. At most 128 terms.

**Errors:** `ricemath:knots:invalid_input`: correct the input class, shape, integer ranges, diagram labels or braid rules in the table. Function limits: The diagram is a link. It has more than 20 crossings. A number is too large for its type. `ricemath:knots:no_value`: use a smaller diagram or braid when a work, knot-only, arithmetic or polynomial limit is reached. See [Errors](#errors) for how to catch an error and read its detail. Use a diagram with one component and at most 20 crossings.

**Example:**

<!-- replay -->
```matlab
b = struct('strands', 2, 'letters', [1 1 1]);
d = ricemath.knots.braid_closure(b);
pd = d.crossings;
value = ricemath.knots.alexander_polynomial(pd);
fprintf('low=%g len=%g coefficients:', value.low, value.len);
fprintf(' %g', value.coeffs);
fprintf('\n');
```
```text
low=-1 len=3 coefficients: 1 -1 1
```

**Method:** It builds the Alexander matrix, removes one row and one column, and takes the determinant exactly.

### all_a_state_circles

**In plain words:** Tells you how many circles you get when you smooth every crossing the A way. You need it for the adequacy tests and for the width of the bracket.

**Call:** `out = ricemath.knots.all_a_state_circles(pd)`.

**Inputs:**

| Name | Type and size | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `pd` | Real numeric c-by-4 matrix; single or double, converted to double | None | PD code: four edge labels for each crossing | 0..64 crossings; labels 1..2c, each twice; planar and oriented |

**Result:** All values have no unit. Numeric outputs use double, including when inputs use single. Double scalar. A whole number. The empty diagram gives 1.

**Errors:** `ricemath:knots:invalid_input`: correct the input class, shape, integer ranges, diagram labels or braid rules in the table. See [Errors](#errors) for how to catch an error and read its detail.

**Example:**

<!-- replay -->
```matlab
b = struct('strands', 2, 'letters', [1 1 1]);
d = ricemath.knots.braid_closure(b);
pd = d.crossings;
value = ricemath.knots.all_a_state_circles(pd);
fprintf('%g\n', value);
```
```text
2
```

**Method:** It joins the edges of each smoothing and counts the groups.

### all_b_state_circles

**In plain words:** Tells you how many circles you get when you smooth every crossing the B way. You need it together with `all_a_state_circles`.

**Call:** `out = ricemath.knots.all_b_state_circles(pd)`.

**Inputs:**

| Name | Type and size | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `pd` | Real numeric c-by-4 matrix; single or double, converted to double | None | PD code: four edge labels for each crossing | 0..64 crossings; labels 1..2c, each twice; planar and oriented |

**Result:** All values have no unit. Numeric outputs use double, including when inputs use single. Double scalar. A whole number. The empty diagram gives 1.

**Errors:** `ricemath:knots:invalid_input`: correct the input class, shape, integer ranges, diagram labels or braid rules in the table. See [Errors](#errors) for how to catch an error and read its detail.

**Example:**

<!-- replay -->
```matlab
b = struct('strands', 2, 'letters', [1 1 1]);
d = ricemath.knots.braid_closure(b);
pd = d.crossings;
value = ricemath.knots.all_b_state_circles(pd);
fprintf('%g\n', value);
```
```text
3
```

**Method:** It joins the edges of each smoothing and counts the groups.

### arf_invariant

**In plain words:** Tells you the Arf invariant of a knot: 0 or 1. You need it to tell apart some knots that other numbers do not separate.

**Call:** `out = ricemath.knots.arf_invariant(pd)`.

**Inputs:**

| Name | Type and size | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `pd` | Real numeric c-by-4 matrix; single or double, converted to double | None | PD code: four edge labels for each crossing | 0..20 crossings; labels 1..2c, each twice; planar and oriented; one component only |

**Result:** All values have no unit. Numeric outputs use double, including when inputs use single. Double scalar. 0 or 1.

**Errors:** `ricemath:knots:invalid_input`: correct the input class, shape, integer ranges, diagram labels or braid rules in the table. Function limits: The diagram is a link. It has more than 20 crossings. A number is too large for its type. `ricemath:knots:no_value`: use a smaller diagram or braid when a work, knot-only, arithmetic or polynomial limit is reached. See [Errors](#errors) for how to catch an error and read its detail. Use a diagram with one component and at most 20 crossings.

**Example:**

<!-- replay -->
```matlab
b = struct('strands', 2, 'letters', [1 1 1]);
d = ricemath.knots.braid_closure(b);
pd = d.crossings;
value = ricemath.knots.arf_invariant(pd);
fprintf('%g\n', value);
```
```text
1
```

**Method:** It reads the coefficient of `z` squared in the Conway polynomial, modulo 2.

### braid_closure

**In plain words:** Turns a braid into the diagram of its closed loop. You need it when you have a braid and want a knot invariant.

**Call:** `out = ricemath.knots.braid_closure(b)`.

**Inputs:**

| Name | Type and size | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `b` | Scalar struct: numeric scalar strands, real row or column vector letters; single or double, converted to double | None | Braid word: strand count and signed crossing letters | 2..16 strands; 0..64 nonzero letters; abs(letter) < strands; every strand must take part |

**Result:** All values have no unit. Numeric outputs use double, including when inputs use single. Scalar struct: `count` is the crossing count; `crossings` is a count-by-4 double matrix; `signs` is a count-by-1 double column of +1 or -1. Use `out.crossings` as a new PD input.

**Errors:** `ricemath:knots:invalid_input`: correct the input class, shape, integer ranges, diagram labels or braid rules in the table. Function limits: A strand takes part in no letter, so the closure is not a valid diagram.  See [Errors](#errors) for how to catch an error and read its detail. Include every strand in at least one crossing.

**Example:**

<!-- replay -->
```matlab
b = struct('strands', 2, 'letters', [1 1 1]);
value = ricemath.knots.braid_closure(b);
fprintf('crossings=%g signs:', value.count);
fprintf(' %g', value.signs);
fprintf('\n');
```
```text
crossings=3 signs: 1 1 1
```

**Method:** It joins the top of each strand to its bottom and numbers the edges.

### braid_index_lower_bound

**In plain words:** Tells you the least number of strands that a braid needs to make this knot. The true number is this number or more. You need it to judge how complex a knot is.

**Call:** `out = ricemath.knots.braid_index_lower_bound(pd)`.

**Inputs:**

| Name | Type and size | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `pd` | Real numeric c-by-4 matrix; single or double, converted to double | None | PD code: four edge labels for each crossing | 0..20 crossings; labels 1..2c, each twice; planar and oriented |

**Result:** All values have no unit. Numeric outputs use double, including when inputs use single. Double scalar. A whole number, at least 1. The unknot gives 1.

**Errors:** `ricemath:knots:invalid_input`: correct the input class, shape, integer ranges, diagram labels or braid rules in the table. Function limits: The diagram has more than 20 crossings. The HOMFLY-PT polynomial does not fit its type. `ricemath:knots:no_value`: use a smaller diagram or braid when a work, knot-only, arithmetic or polynomial limit is reached. See [Errors](#errors) for how to catch an error and read its detail.

**Example:**

<!-- replay -->
```matlab
b = struct('strands', 2, 'letters', [1 1 1]);
d = ricemath.knots.braid_closure(b);
pd = d.crossings;
value = ricemath.knots.braid_index_lower_bound(pd);
fprintf('%g\n', value);
```
```text
2
```

**Method:** It takes the width of the `v` powers of the HOMFLY-PT polynomial, halves it and adds 1.

### braids_equal

**In plain words:** Tells you if two braid words give the same braid, even when they look different. You need it to compare two words.

**Call:** `out = ricemath.knots.braids_equal(a, b)`.

**Inputs:**

| Name | Type and size | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `a` | Scalar struct: numeric scalar strands, real row or column vector letters; single or double, converted to double | None | Braid word: strand count and signed crossing letters | 2..16 strands; 0..64 nonzero letters; abs(letter) < strands; both strand counts must agree |
| `b` | Scalar struct: numeric scalar strands, real row or column vector letters; single or double, converted to double | None | Braid word: strand count and signed crossing letters | 2..16 strands; 0..64 nonzero letters; abs(letter) < strands; both strand counts must agree |

**Result:** All values have no unit. Numeric outputs use double, including when inputs use single. Double scalar. 0 means false and 1 means true.

**Errors:** `ricemath:knots:invalid_input`: correct the input class, shape, integer ranges, diagram labels or braid rules in the table. Function limits: The two words have different numbers of strands. The work needs more than 4096 letters. `ricemath:knots:no_value`: use a smaller diagram or braid when a work, knot-only, arithmetic or polynomial limit is reached. See [Errors](#errors) for how to catch an error and read its detail. Use the same strand count for both braids.

**Example:**

<!-- replay -->
```matlab
b = struct('strands', 2, 'letters', [1 1 1]);
a = b;
value = ricemath.knots.braids_equal(a, b);
fprintf('%g\n', value);
```
```text
1
```

**Method:** It reduces the word of `a` inverse followed by `b`, and tests whether the result is the identity.

### burau_matrix

**In plain words:** Gives you the Burau matrix of a braid: a table of polynomials that describes the braid. You need it for algebra work on braids.

**Call:** `out = ricemath.knots.burau_matrix(b)`.

**Inputs:**

| Name | Type and size | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `b` | Scalar struct: numeric scalar strands, real row or column vector letters; single or double, converted to double | None | Braid word: strand count and signed crossing letters | 2..16 strands; 0..64 nonzero letters; abs(letter) < strands |

**Result:** All values have no unit. Numeric outputs use double, including when inputs use single. A strands-squared column of Laurent structs in matrix row order. Each has double fields `low`, `len`, and column `coeffs` in t. The first two fields give the lowest exponent and term count; at most 128 terms per entry.

**Errors:** `ricemath:knots:invalid_input`: correct the input class, shape, integer ranges, diagram labels or braid rules in the table. Function limits: A coefficient or a polynomial is too large for its type. `ricemath:knots:no_value`: use a smaller diagram or braid when a work, knot-only, arithmetic or polynomial limit is reached. See [Errors](#errors) for how to catch an error and read its detail.

**Example:**

<!-- replay -->
```matlab
b = struct('strands', 2, 'letters', [1 1 1]);
value = ricemath.knots.burau_matrix(b);
fprintf('entries=%g first low=%g len=%g coefficients:', numel(value), value(1).low, value(1).len);
fprintf(' %g', value(1).coeffs);
fprintf('\n');
```
```text
entries=4 first low=0 len=4 coefficients: 1 -1 1 -1
```

**Method:** It multiplies one small matrix for each letter.

### component_count

**In plain words:** Tells you how many separate loops the diagram has. You need it to know if you have a knot (one loop) or a link (more loops).

**Call:** `out = ricemath.knots.component_count(pd)`.

**Inputs:**

| Name | Type and size | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `pd` | Real numeric c-by-4 matrix; single or double, converted to double | None | PD code: four edge labels for each crossing | 0..64 crossings; labels 1..2c, each twice; planar and oriented |

**Result:** All values have no unit. Numeric outputs use double, including when inputs use single. Double scalar. A whole number: the count of loops. The empty diagram gives 1 (the unknot).

**Errors:** `ricemath:knots:invalid_input`: correct the input class, shape, integer ranges, diagram labels or braid rules in the table. See [Errors](#errors) for how to catch an error and read its detail.

**Example:**

<!-- replay -->
```matlab
b = struct('strands', 2, 'letters', [1 1 1]);
d = ricemath.knots.braid_closure(b);
pd = d.crossings;
value = ricemath.knots.component_count(pd);
fprintf('%g\n', value);
```
```text
1
```

**Method:** It follows each loop from edge to edge and counts the loops.

### conway_polynomial

**In plain words:** Gives you the Conway polynomial, the same knot formula in another letter. You need it when you want small whole numbers in front of the powers of `z`.

**Call:** `out = ricemath.knots.conway_polynomial(pd)`.

**Inputs:**

| Name | Type and size | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `pd` | Real numeric c-by-4 matrix; single or double, converted to double | None | PD code: four edge labels for each crossing | 0..20 crossings; labels 1..2c, each twice; planar and oriented; one component only |

**Result:** All values have no unit. Numeric outputs use double, including when inputs use single. Scalar struct. `low` is the lowest exponent; `len` is the coefficient count; `coeffs` is a double column of length `len`. Entry k has exponent `low+k-1` in `z`. At most 128 terms.

**Errors:** `ricemath:knots:invalid_input`: correct the input class, shape, integer ranges, diagram labels or braid rules in the table. Function limits: The diagram is a link. It has more than 20 crossings. A number is too large for its type, or the result has too many terms. `ricemath:knots:no_value`: use a smaller diagram or braid when a work, knot-only, arithmetic or polynomial limit is reached. See [Errors](#errors) for how to catch an error and read its detail. Use a diagram with one component and at most 20 crossings.

**Example:**

<!-- replay -->
```matlab
b = struct('strands', 2, 'letters', [1 1 1]);
d = ricemath.knots.braid_closure(b);
pd = d.crossings;
value = ricemath.knots.conway_polynomial(pd);
fprintf('low=%g len=%g coefficients:', value.low, value.len);
fprintf(' %g', value.coeffs);
fprintf('\n');
```
```text
low=0 len=3 coefficients: 1 0 1
```

**Method:** It computes the Alexander polynomial and writes it in `z`.

### exponent_sum

**In plain words:** Tells you the number of positive letters minus the number of negative letters of a braid word. You need it as a quick check of a braid.

**Call:** `out = ricemath.knots.exponent_sum(b)`.

**Inputs:**

| Name | Type and size | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `b` | Scalar struct: numeric scalar strands, real row or column vector letters; single or double, converted to double | None | Braid word: strand count and signed crossing letters | 2..16 strands; 0..64 nonzero letters; abs(letter) < strands |

**Result:** All values have no unit. Numeric outputs use double, including when inputs use single. Double scalar. A whole number from -64 to 64.

**Errors:** `ricemath:knots:invalid_input`: correct the input class, shape, integer ranges, diagram labels or braid rules in the table. See [Errors](#errors) for how to catch an error and read its detail.

**Example:**

<!-- replay -->
```matlab
b = struct('strands', 2, 'letters', [1 1 1]);
value = ricemath.knots.exponent_sum(b);
fprintf('%g\n', value);
```
```text
3
```

**Method:** It counts the letters by sign.

### fox_coloring_count

**In plain words:** Tells you how many ways you can colour the edges with numbers modulo a prime so that the colour rule holds at each crossing. You need it to tell knots apart.

**Call:** `[lo, hi] = ricemath.knots.fox_coloring_count(pd, p)`.

**Inputs:**

| Name | Type and size | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `pd` | Real numeric c-by-4 matrix; single or double, converted to double | None | PD code: four edge labels for each crossing | 0..64 crossings; labels 1..2c, each twice; planar and oriented |
| `p` | Real numeric scalar or array; single or double, converted to double | None | Prime colour modulus | Prime in 2..65535 |

**Result:** All values have no unit. Numeric outputs use double, including when inputs use single. Two double outputs, `lo` and `hi`, for the low and high 64-bit words of a 128-bit count. The mathematical count is lo + 2^64*hi. Output arrays follow the scalar-argument broadcast shape.

**Errors:** `ricemath:knots:invalid_input`: correct the input class, shape, integer ranges, diagram labels or braid rules in the table. Function limits: `p` is not a prime below 65536. The count does not fit its type. `ricemath:knots:no_value`: use a smaller diagram or braid when a work, knot-only, arithmetic or polynomial limit is reached. See [Errors](#errors) for how to catch an error and read its detail. Use a prime modulus from 2 to 65535.

**Example:**

<!-- replay -->
```matlab
b = struct('strands', 2, 'letters', [1 1 1]);
d = ricemath.knots.braid_closure(b);
pd = d.crossings;
[lo, hi] = ricemath.knots.fox_coloring_count(pd, 3);
fprintf('lo=%g hi=%g\n', lo, hi);
```
```text
lo=9 hi=0
```

**Method:** It solves the colour rule as a set of linear equations modulo `p`.

### fox_coloring_count_mod

**In plain words:** Tells you the same count for any modulus, not only a prime. You need it when you work modulo 4, 6 or 9.

**Call:** `[lo, hi] = ricemath.knots.fox_coloring_count_mod(pd, n)`.

**Inputs:**

| Name | Type and size | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `pd` | Real numeric c-by-4 matrix; single or double, converted to double | None | PD code: four edge labels for each crossing | 0..64 crossings; labels 1..2c, each twice; planar and oriented |
| `n` | Real numeric scalar or array; single or double, converted to double | None | Colour modulus | Integer in 2..65535 |

**Result:** All values have no unit. Numeric outputs use double, including when inputs use single. Two double outputs, `lo` and `hi`, for the low and high 64-bit words of a 128-bit count. The mathematical count is lo + 2^64*hi. Output arrays follow the scalar-argument broadcast shape.

**Errors:** `ricemath:knots:invalid_input`: correct the input class, shape, integer ranges, diagram labels or braid rules in the table. Function limits: `n` is outside the range 2 to 65535. The count does not fit its type. `ricemath:knots:no_value`: use a smaller diagram or braid when a work, knot-only, arithmetic or polynomial limit is reached. See [Errors](#errors) for how to catch an error and read its detail. Use an integer modulus from 2 to 65535.

**Example:**

<!-- replay -->
```matlab
b = struct('strands', 2, 'letters', [1 1 1]);
d = ricemath.knots.braid_closure(b);
pd = d.crossings;
[lo, hi] = ricemath.knots.fox_coloring_count_mod(pd, 6);
fprintf('lo=%g hi=%g\n', lo, hi);
```
```text
lo=18 hi=0
```

**Method:** It reduces the equations for each prime power of `n` and combines the results.

### handle_reduce

**In plain words:** Makes a braid word shorter without a change of the braid. You need it when you want a simpler word.

**Call:** `out = ricemath.knots.handle_reduce(b)`.

**Inputs:**

| Name | Type and size | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `b` | Scalar struct: numeric scalar strands, real row or column vector letters; single or double, converted to double | None | Braid word: strand count and signed crossing letters | 2..16 strands; 0..64 nonzero letters; abs(letter) < strands |

**Result:** All values have no unit. Numeric outputs use double, including when inputs use single. Scalar struct: double `strands` is the strand count; `len` is the letter count; `letters` is a double column of signed letters. At most 64 letters.

**Errors:** `ricemath:knots:invalid_input`: correct the input class, shape, integer ranges, diagram labels or braid rules in the table. Function limits: The work needs more than 4096 letters. The result has more than 64 letters. `ricemath:knots:no_value`: use a smaller diagram or braid when a work, knot-only, arithmetic or polynomial limit is reached. See [Errors](#errors) for how to catch an error and read its detail.

**Example:**

<!-- replay -->
```matlab
b = struct('strands', 2, 'letters', [1 1 1]);
value = ricemath.knots.handle_reduce(b);
fprintf('strands=%g letters:', value.strands);
fprintf(' %g', value.letters);
fprintf('\n');
```
```text
strands=2 letters: 1 1 1
```

**Method:** It uses Dehornoy handle reduction: it removes handles one at a time.

### homfly_polynomial

**In plain words:** Gives you the HOMFLY-PT polynomial, a formula with two letters. It holds more than the Jones and Alexander formulas. You need it for a fine test of two knots.

**Call:** `out = ricemath.knots.homfly_polynomial(pd)`.

**Inputs:**

| Name | Type and size | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `pd` | Real numeric c-by-4 matrix; single or double, converted to double | None | PD code: four edge labels for each crossing | 0..20 crossings; labels 1..2c, each twice; planar and oriented |

**Result:** All values have no unit. Numeric outputs use double, including when inputs use single. Scalar struct with double `coeffs`, a 64-by-32 matrix. Entry `coeffs(e+33,f+13)` is the coefficient of `v^e*z^f`, for e=-32..31 and f=-12..19.

**Errors:** `ricemath:knots:invalid_input`: correct the input class, shape, integer ranges, diagram labels or braid rules in the table. Function limits: The diagram has more than 20 crossings. A coefficient is too large. A power is outside the range. `ricemath:knots:no_value`: use a smaller diagram or braid when a work, knot-only, arithmetic or polynomial limit is reached. See [Errors](#errors) for how to catch an error and read its detail.

**Example:**

<!-- replay -->
```matlab
b = struct('strands', 2, 'letters', [1 1 1]);
d = ricemath.knots.braid_closure(b);
pd = d.crossings;
value = ricemath.knots.homfly_polynomial(pd);
fprintf('nonzero coefficients=%g\n', nnz(value.coeffs));
```
```text
nonzero coefficients=3
```

**Method:** It uses the skein rule: it changes a crossing and smooths it, step by step.

### is_alternating

**In plain words:** Tells you if the string goes over, under, over, under all along each loop. You need it because alternating knots have simpler rules.

**Call:** `out = ricemath.knots.is_alternating(pd)`.

**Inputs:**

| Name | Type and size | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `pd` | Real numeric c-by-4 matrix; single or double, converted to double | None | PD code: four edge labels for each crossing | 0..64 crossings; labels 1..2c, each twice; planar and oriented |

**Result:** All values have no unit. Numeric outputs use double, including when inputs use single. Double scalar. 0 means false and 1 means true.

**Errors:** `ricemath:knots:invalid_input`: correct the input class, shape, integer ranges, diagram labels or braid rules in the table. See [Errors](#errors) for how to catch an error and read its detail.

**Example:**

<!-- replay -->
```matlab
b = struct('strands', 2, 'letters', [1 1 1]);
d = ricemath.knots.braid_closure(b);
pd = d.crossings;
value = ricemath.knots.is_alternating(pd);
fprintf('%g\n', value);
```
```text
1
```

**Method:** It follows each loop and checks that each crossing swaps over and under.

### is_fox_colorable

**In plain words:** Tells you if a diagram has a colouring with at least two different colours modulo `n`. You need it for a quick yes or no.

**Call:** `out = ricemath.knots.is_fox_colorable(pd, n)`.

**Inputs:**

| Name | Type and size | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `pd` | Real numeric c-by-4 matrix; single or double, converted to double | None | PD code: four edge labels for each crossing | 0..64 crossings; labels 1..2c, each twice; planar and oriented |
| `n` | Real numeric scalar or array; single or double, converted to double | None | Colour modulus | Integer in 2..65535 |

**Result:** All values have no unit. Numeric outputs use double, including when inputs use single. Double scalar or array matching the scalar input broadcast shape. 0 means false and 1 means true.

**Errors:** `ricemath:knots:invalid_input`: correct the input class, shape, integer ranges, diagram labels or braid rules in the table. Function limits: `n` is outside the range 2 to 65535.  See [Errors](#errors) for how to catch an error and read its detail. Use an integer modulus from 2 to 65535.

**Example:**

<!-- replay -->
```matlab
b = struct('strands', 2, 'letters', [1 1 1]);
d = ricemath.knots.braid_closure(b);
pd = d.crossings;
value = ricemath.knots.is_fox_colorable(pd, 6);
fprintf('%g\n', value);
```
```text
1
```

**Method:** It compares the number of colourings with the number of one-colour ones.

### is_minus_adequate

**In plain words:** Tells you if a diagram passes the minus adequacy test. It is the same test with the other smoothing. You need it together with `is_plus_adequate`.

**Call:** `out = ricemath.knots.is_minus_adequate(pd)`.

**Inputs:**

| Name | Type and size | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `pd` | Real numeric c-by-4 matrix; single or double, converted to double | None | PD code: four edge labels for each crossing | 0..64 crossings; labels 1..2c, each twice; planar and oriented |

**Result:** All values have no unit. Numeric outputs use double, including when inputs use single. Double scalar. 0 means false and 1 means true.

**Errors:** `ricemath:knots:invalid_input`: correct the input class, shape, integer ranges, diagram labels or braid rules in the table. See [Errors](#errors) for how to catch an error and read its detail.

**Example:**

<!-- replay -->
```matlab
b = struct('strands', 2, 'letters', [1 1 1]);
d = ricemath.knots.braid_closure(b);
pd = d.crossings;
value = ricemath.knots.is_minus_adequate(pd);
fprintf('%g\n', value);
```
```text
1
```

**Method:** It smooths each crossing the B way, and tests that the two arcs at each crossing lie on different circles.

### is_plus_adequate

**In plain words:** Tells you if a diagram passes the plus adequacy test. A diagram that passes it shows its crossing count in the Jones polynomial. You need it to know how good a diagram is.

**Call:** `out = ricemath.knots.is_plus_adequate(pd)`.

**Inputs:**

| Name | Type and size | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `pd` | Real numeric c-by-4 matrix; single or double, converted to double | None | PD code: four edge labels for each crossing | 0..64 crossings; labels 1..2c, each twice; planar and oriented |

**Result:** All values have no unit. Numeric outputs use double, including when inputs use single. Double scalar. 0 means false and 1 means true.

**Errors:** `ricemath:knots:invalid_input`: correct the input class, shape, integer ranges, diagram labels or braid rules in the table. See [Errors](#errors) for how to catch an error and read its detail.

**Example:**

<!-- replay -->
```matlab
b = struct('strands', 2, 'letters', [1 1 1]);
d = ricemath.knots.braid_closure(b);
pd = d.crossings;
value = ricemath.knots.is_plus_adequate(pd);
fprintf('%g\n', value);
```
```text
1
```

**Method:** It smooths each crossing the A way, and tests that the two arcs at each crossing lie on different circles.

### is_tricolorable

**In plain words:** Tells you if a diagram can be coloured with three colours and at least two different colours. You need it to prove that a knot is not the unknot.

**Call:** `out = ricemath.knots.is_tricolorable(pd)`.

**Inputs:**

| Name | Type and size | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `pd` | Real numeric c-by-4 matrix; single or double, converted to double | None | PD code: four edge labels for each crossing | 0..64 crossings; labels 1..2c, each twice; planar and oriented |

**Result:** All values have no unit. Numeric outputs use double, including when inputs use single. Double scalar. 0 means false and 1 means true.

**Errors:** `ricemath:knots:invalid_input`: correct the input class, shape, integer ranges, diagram labels or braid rules in the table. See [Errors](#errors) for how to catch an error and read its detail.

**Example:**

<!-- replay -->
```matlab
b = struct('strands', 2, 'letters', [1 1 1]);
d = ricemath.knots.braid_closure(b);
pd = d.crossings;
value = ricemath.knots.is_tricolorable(pd);
fprintf('%g\n', value);
```
```text
1
```

**Method:** It checks for a colouring modulo 3 that is not constant.

### is_trivial_braid

**In plain words:** Tells you if a braid does nothing, so that it is the same as no crossings at all. You need it to test a long word.

**Call:** `out = ricemath.knots.is_trivial_braid(b)`.

**Inputs:**

| Name | Type and size | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `b` | Scalar struct: numeric scalar strands, real row or column vector letters; single or double, converted to double | None | Braid word: strand count and signed crossing letters | 2..16 strands; 0..64 nonzero letters; abs(letter) < strands |

**Result:** All values have no unit. Numeric outputs use double, including when inputs use single. Double scalar. 0 means false and 1 means true.

**Errors:** `ricemath:knots:invalid_input`: correct the input class, shape, integer ranges, diagram labels or braid rules in the table. Function limits: The work needs more than 4096 letters. Correct invalid indices, moduli or strand counts. For knot-only calls, supply one component. `ricemath:knots:no_value`: use a smaller diagram or braid when a work, knot-only, arithmetic or polynomial limit is reached. See [Errors](#errors) for how to catch an error and read its detail.

**Example:**

<!-- replay -->
```matlab
b = struct('strands', 2, 'letters', [1 1 1]);
value = ricemath.knots.is_trivial_braid(b);
fprintf('%g\n', value);
```
```text
0
```

**Method:** It reduces the word by handle reduction and tests whether no letters stay.

### jones_polynomial

**In plain words:** Gives you the Jones polynomial, a well known knot formula. You need it to tell a knot from its mirror image, and to tell many knots apart.

**Call:** `out = ricemath.knots.jones_polynomial(pd)`.

**Inputs:**

| Name | Type and size | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `pd` | Real numeric c-by-4 matrix; single or double, converted to double | None | PD code: four edge labels for each crossing | 0..24 crossings; labels 1..2c, each twice; planar and oriented |

**Result:** All values have no unit. Numeric outputs use double, including when inputs use single. Scalar struct. `low` is the lowest exponent; `len` is the coefficient count; `coeffs` is a double column of length `len`. Entry k has exponent `low+k-1` in `s = t^(1/2)`. At most 128 terms.

**Errors:** `ricemath:knots:invalid_input`: correct the input class, shape, integer ranges, diagram labels or braid rules in the table. Function limits: The diagram has more than 24 crossings. A number is too large, or the result has too many terms. `ricemath:knots:no_value`: use a smaller diagram or braid when a work, knot-only, arithmetic or polynomial limit is reached. See [Errors](#errors) for how to catch an error and read its detail.

**Example:**

<!-- replay -->
```matlab
b = struct('strands', 2, 'letters', [1 1 1]);
d = ricemath.knots.braid_closure(b);
pd = d.crossings;
value = ricemath.knots.jones_polynomial(pd);
fprintf('low=%g len=%g coefficients:', value.low, value.len);
fprintf(' %g', value.coeffs);
fprintf('\n');
```
```text
low=2 len=7 coefficients: 1 0 0 0 1 0 -1
```

**Method:** It computes the bracket and multiplies it by a factor that uses the writhe.

### kauffman_bracket

**In plain words:** Gives you the Kauffman bracket, a raw formula that you make from the diagram. You need it as the first step of the Jones polynomial.

**Call:** `out = ricemath.knots.kauffman_bracket(pd)`.

**Inputs:**

| Name | Type and size | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `pd` | Real numeric c-by-4 matrix; single or double, converted to double | None | PD code: four edge labels for each crossing | 0..24 crossings; labels 1..2c, each twice; planar and oriented |

**Result:** All values have no unit. Numeric outputs use double, including when inputs use single. Scalar struct. `low` is the lowest exponent; `len` is the coefficient count; `coeffs` is a double column of length `len`. Entry k has exponent `low+k-1` in `A`. At most 128 terms.

**Errors:** `ricemath:knots:invalid_input`: correct the input class, shape, integer ranges, diagram labels or braid rules in the table. Function limits: The diagram has more than 24 crossings. A number is too large, or the result has too many terms. `ricemath:knots:no_value`: use a smaller diagram or braid when a work, knot-only, arithmetic or polynomial limit is reached. See [Errors](#errors) for how to catch an error and read its detail.

**Example:**

<!-- replay -->
```matlab
b = struct('strands', 2, 'letters', [1 1 1]);
d = ricemath.knots.braid_closure(b);
pd = d.crossings;
value = ricemath.knots.kauffman_bracket(pd);
fprintf('low=%g len=%g coefficients:', value.low, value.len);
fprintf(' %g', value.coeffs);
fprintf('\n');
```
```text
low=-7 len=13 coefficients: 1 0 0 0 -1 0 0 0 0 0 0 0 -1
```

**Method:** It sums over all smoothings of all crossings. That is 2 to the power of the crossing count states.

### kink_count

**In plain words:** Tells you how many small twists a diagram has. You need it to see if you can make the diagram simpler.

**Call:** `out = ricemath.knots.kink_count(pd)`.

**Inputs:**

| Name | Type and size | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `pd` | Real numeric c-by-4 matrix; single or double, converted to double | None | PD code: four edge labels for each crossing | 0..64 crossings; labels 1..2c, each twice; planar and oriented |

**Result:** All values have no unit. Numeric outputs use double, including when inputs use single. Double scalar. A whole number.

**Errors:** `ricemath:knots:invalid_input`: correct the input class, shape, integer ranges, diagram labels or braid rules in the table. See [Errors](#errors) for how to catch an error and read its detail.

**Example:**

<!-- replay -->
```matlab
b = struct('strands', 2, 'letters', [1 1 1]);
d = ricemath.knots.braid_closure(b);
pd = d.crossings;
value = ricemath.knots.kink_count(pd);
fprintf('%g\n', value);
```
```text
0
```

**Method:** It looks for a crossing whose two edges join each other.

### knot_determinant

**In plain words:** Gives you one whole number of a knot. You need it as a quick test: different numbers mean different knots.

**Call:** `out = ricemath.knots.knot_determinant(pd)`.

**Inputs:**

| Name | Type and size | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `pd` | Real numeric c-by-4 matrix; single or double, converted to double | None | PD code: four edge labels for each crossing | 0..20 crossings; labels 1..2c, each twice; planar and oriented; one component only |

**Result:** All values have no unit. Numeric outputs use double, including when inputs use single. Double scalar. A whole number. The unknot gives 1.

**Errors:** `ricemath:knots:invalid_input`: correct the input class, shape, integer ranges, diagram labels or braid rules in the table. Function limits: The diagram is a link. It has more than 20 crossings. The number is too large for its type. `ricemath:knots:no_value`: use a smaller diagram or braid when a work, knot-only, arithmetic or polynomial limit is reached. See [Errors](#errors) for how to catch an error and read its detail. Use a diagram with one component and at most 20 crossings.

**Example:**

<!-- replay -->
```matlab
b = struct('strands', 2, 'letters', [1 1 1]);
d = ricemath.knots.braid_closure(b);
pd = d.crossings;
value = ricemath.knots.knot_determinant(pd);
fprintf('%g\n', value);
```
```text
3
```

**Method:** It takes the absolute value of the Alexander polynomial at -1.

### linking_number

**In plain words:** Tells you how many times two loops of a link wind around each other. You need it when a link has two or more loops.

**Call:** `out = ricemath.knots.linking_number(pd, i, j)`.

**Inputs:**

| Name | Type and size | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `pd` | Real numeric c-by-4 matrix; single or double, converted to double | None | PD code: four edge labels for each crossing | 0..64 crossings; labels 1..2c, each twice; planar and oriented |
| `i` | Real numeric scalar or array; single or double, converted to double | None | First component index | Integer from 0 to component_count(pd)-1; i and j differ |
| `j` | Real numeric scalar or array; single or double, converted to double | None | Second component index | Integer from 0 to component_count(pd)-1; i and j differ |

**Result:** All values have no unit. Numeric outputs use double, including when inputs use single. Double scalar or array matching the scalar input broadcast shape. A whole number: half the sum of the signs of the crossings between the two loops.

**Errors:** `ricemath:knots:invalid_input`: correct the input class, shape, integer ranges, diagram labels or braid rules in the table. Function limits: `i` is not below the loop count. `j` is not below the loop count, or `j` equals `i`.  See [Errors](#errors) for how to catch an error and read its detail. Choose two different component indices below the component count.

**Example:**

<!-- replay -->
```matlab
b = struct('strands', 2, 'letters', [1 1 1]);
b.letters = [1 1];
d = ricemath.knots.braid_closure(b);
pd = d.crossings;
value = ricemath.knots.linking_number(pd, 0, 1);
fprintf('%g\n', value);
```
```text
1
```

**Method:** It adds the signs of the crossings that join loop `i` and loop `j`, and halves the sum.

### mirror

**In plain words:** Gives you the mirror image of a diagram. You need it to test if a knot is the same as its mirror image.

**Call:** `out = ricemath.knots.mirror(pd)`.

**Inputs:**

| Name | Type and size | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `pd` | Real numeric c-by-4 matrix; single or double, converted to double | None | PD code: four edge labels for each crossing | 0..64 crossings; labels 1..2c, each twice; planar and oriented |

**Result:** All values have no unit. Numeric outputs use double, including when inputs use single. Scalar struct: `count` is the crossing count; `crossings` is a count-by-4 double matrix; `signs` is a count-by-1 double column of +1 or -1. Use `out.crossings` as a new PD input.

**Errors:** `ricemath:knots:invalid_input`: correct the input class, shape, integer ranges, diagram labels or braid rules in the table. See [Errors](#errors) for how to catch an error and read its detail.

**Example:**

<!-- replay -->
```matlab
b = struct('strands', 2, 'letters', [1 1 1]);
d = ricemath.knots.braid_closure(b);
pd = d.crossings;
value = ricemath.knots.mirror(pd);
fprintf('crossings=%g signs:', value.count);
fprintf(' %g', value.signs);
fprintf('\n');
```
```text
crossings=3 signs: -1 -1 -1
```

**Method:** It swaps the over and under strand at each crossing.

### remove_kinks

**In plain words:** Removes all small twists from a diagram. You need it as a first step, because a diagram with fewer crossings runs faster in the other functions.

**Call:** `[out, out_circles] = ricemath.knots.remove_kinks(pd)`.

**Inputs:**

| Name | Type and size | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `pd` | Real numeric c-by-4 matrix; single or double, converted to double | None | PD code: four edge labels for each crossing | 0..64 crossings; labels 1..2c, each twice; planar and oriented |

**Result:** All values have no unit. Numeric outputs use double, including when inputs use single. Scalar struct: `count` is the crossing count; `crossings` is a count-by-4 double matrix; `signs` is a count-by-1 double column of +1 or -1. Use `out.crossings` as a new PD input. A second double output, `out_circles`, counts dropped crossing-free circles (less one when the result is empty). It is not the number of removed kinks.

**Errors:** `ricemath:knots:invalid_input`: correct the input class, shape, integer ranges, diagram labels or braid rules in the table. Function limits: A smoothing in the work does not give a valid diagram. `ricemath:knots:no_value`: use a smaller diagram or braid when a work, knot-only, arithmetic or polynomial limit is reached. See [Errors](#errors) for how to catch an error and read its detail. Supply a valid oriented diagram whose kink smoothings remain valid.

**Example:**

<!-- replay -->
```matlab
b = struct('strands', 2, 'letters', [1 1 1]);
d = ricemath.knots.braid_closure(b);
pd = d.crossings;
[value, circles] = ricemath.knots.remove_kinks(pd);
fprintf('crossings=%g circles=%g\n', value.count, circles);
```
```text
crossings=3 circles=0
```

**Method:** It smooths the crossing of each kink, one at a time, until none is left.

### seifert_circle_count

**In plain words:** Tells you how many circles you get when you smooth every crossing along the direction of the string. You need it for questions about the genus and the braid index.

**Call:** `out = ricemath.knots.seifert_circle_count(pd)`.

**Inputs:**

| Name | Type and size | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `pd` | Real numeric c-by-4 matrix; single or double, converted to double | None | PD code: four edge labels for each crossing | 0..64 crossings; labels 1..2c, each twice; planar and oriented |

**Result:** All values have no unit. Numeric outputs use double, including when inputs use single. Double scalar. A whole number: the count of circles. The empty diagram gives 1.

**Errors:** `ricemath:knots:invalid_input`: correct the input class, shape, integer ranges, diagram labels or braid rules in the table. See [Errors](#errors) for how to catch an error and read its detail.

**Example:**

<!-- replay -->
```matlab
b = struct('strands', 2, 'letters', [1 1 1]);
d = ricemath.knots.braid_closure(b);
pd = d.crossings;
value = ricemath.knots.seifert_circle_count(pd);
fprintf('%g\n', value);
```
```text
2
```

**Method:** It joins the edges that meet at each smoothed crossing and counts the groups.

### sigma_compare

**In plain words:** Tells you which of two braids is smaller in the Dehornoy order. You need it to sort braids.

**Call:** `out = ricemath.knots.sigma_compare(a, b)`.

**Inputs:**

| Name | Type and size | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `a` | Scalar struct: numeric scalar strands, real row or column vector letters; single or double, converted to double | None | Braid word: strand count and signed crossing letters | 2..16 strands; 0..64 nonzero letters; abs(letter) < strands; both strand counts must agree |
| `b` | Scalar struct: numeric scalar strands, real row or column vector letters; single or double, converted to double | None | Braid word: strand count and signed crossing letters | 2..16 strands; 0..64 nonzero letters; abs(letter) < strands; both strand counts must agree |

**Result:** All values have no unit. Numeric outputs use double, including when inputs use single. Double scalar. -1 means less, 0 means equal, 1 means greater.

**Errors:** `ricemath:knots:invalid_input`: correct the input class, shape, integer ranges, diagram labels or braid rules in the table. Function limits: The two words have different numbers of strands. The work needs more than 4096 letters. `ricemath:knots:no_value`: use a smaller diagram or braid when a work, knot-only, arithmetic or polynomial limit is reached. See [Errors](#errors) for how to catch an error and read its detail. Use the same strand count for both braids.

**Example:**

<!-- replay -->
```matlab
b = struct('strands', 2, 'letters', [1 1 1]);
a = b;
value = ricemath.knots.sigma_compare(a, b);
fprintf('%g\n', value);
```
```text
0
```

**Method:** It reduces `a` inverse followed by `b` and reads the sign of the first letter of the result.

### writhe

**In plain words:** Tells you the sum of the signs of all crossings. It shows how much the diagram twists. You need it to turn a bracket into a Jones polynomial.

**Call:** `out = ricemath.knots.writhe(pd)`.

**Inputs:**

| Name | Type and size | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `pd` | Real numeric c-by-4 matrix; single or double, converted to double | None | PD code: four edge labels for each crossing | 0..64 crossings; labels 1..2c, each twice; planar and oriented |

**Result:** All values have no unit. Numeric outputs use double, including when inputs use single. Double scalar. A whole number (positive, zero or negative).

**Errors:** `ricemath:knots:invalid_input`: correct the input class, shape, integer ranges, diagram labels or braid rules in the table. See [Errors](#errors) for how to catch an error and read its detail.

**Example:**

<!-- replay -->
```matlab
b = struct('strands', 2, 'letters', [1 1 1]);
d = ricemath.knots.braid_closure(b);
pd = d.crossings;
value = ricemath.knots.writhe(pd);
fprintf('%g\n', value);
```
```text
3
```

**Method:** It adds the sign of each crossing.

### version

**In plain words:** Tells you which version of the C library you use.

**Call:** `out = ricemath.knots.version()`.

**Inputs:**

| Name | Type and size | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| None | None | None | No input | None |

**Result:** All values have no unit. Character row vector: the C library version.

**Errors:** No input or core computation error.

**Example:**

<!-- replay -->
```matlab
fprintf('%s\n', ricemath.knots.version());
```
```text
0.1.2
```

**Method:** It reads the C library version string.

## Errors

`result = ricemath.knots.writhe(pd)` raises on failure; `[result, err] = ricemath.knots.writhe(pd)` returns empty `err` on success, empty results and copied error detail on failure. Existing two-result calls append `err`: `[lo, hi, err] = ricemath.knots.fox_coloring_count(pd, p)` and `[diagram, circles, err] = ricemath.knots.remove_kinks(pd)`. Omitting `err` preserves exceptions; `version` supports optional empty `err`. Identifiers are `ricemath:knots:` plus `invalid_input`, `no_value`, `null_pointer`, `panic`, `unknown_error` or `unknown`. Gateway name/arity errors raise. The first failed array element empties all results; no error state persists.
Error fields: `code`, `kind`, `kind_name`, `position` (zero-based C argument, -1 if absent), `field`, `reason`, `set`, `expected`, `found`, `index`, `expected_value`, `found_value`. Full status is `kind+256*(position+1)` when an argument is identified. Presence bits 1,2,4,8,16 select the five numeric detail fields; current errors have zero bits and numeric payloads. Conversion failures also return detail.

## Number types

Laurent `coeffs` is a column: entry k has exponent `low+k-1`; variables are A (bracket), s=t^(1/2) (Jones), t (Alexander/Burau), z (Conway). HOMFLY-PT `coeffs(v+33,z+13)` covers v=-32..31, z=-12..19. Burau entries form a row-major column. Diagram `crossings` is n-by-4 and `signs` n-by-1; braid `letters` is a column. Fox counts are `lo+2^64*hi`. Bracket/Jones allow 24 crossings; Alexander, Conway, determinant and HOMFLY-PT allow 20; knot-only calls reject links. Capacity and arithmetic overflow give `no_value`. Exponential algorithms have no execution-time guarantee.

Single precision inputs have already rounded before conversion to double. Use double inputs for labels and integer parameters. Numeric outputs and struct fields use double.

## Accuracy

The core uses exact integer arithmetic, with checked overflow. The largest error in
exact core comparisons is zero. Binding replay compares the converted values exactly.
This does not bound rounding of a large integer converted to double. MATLAB itself
is not run by these checks. The core uses exact integers; binary64 boundary conversions can lose precision above 2^53, including coefficients, determinants and either Fox word. Combining words can lose further precision; arbitrary-precision output is unavailable. Replay compares double values bit for bit, with no tolerance.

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

Fixture replay in `test_docs.m` compares `num2hex` bits after decoding native integer words and converting to double, with no tolerance. It checks full status and detail fields; the producer supplies no reason text. Named coverage assertions detect functions without rows or bindings (currently neither).

The `ricemath.knots` functions are not published; no File Exchange upload or registry release exists. Octave 8 or newer is required. One MEX gateway calls the Rust C library. Binary packages require the same platform and Octave ABI as their MEX file.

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

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-knots/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-knots/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
