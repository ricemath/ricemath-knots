# ricemathknots (R)

**Languages:** [Rust](https://github.com/ricemath/ricemath-knots/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-knots/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-knots/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-knots/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-knots/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-knots/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-knots/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-knots/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-knots/blob/main/docs/ada.md) | [Kotlin (under construction)](https://github.com/ricemath/ricemath-knots/blob/main/docs/pages/under-construction.md#kotlin) | [Fortran](https://github.com/ricemath/ricemath-knots/blob/main/fortran/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-knots/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-knots/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-knots/blob/main/docs/excel.md) | [PHP (under construction)](https://github.com/ricemath/ricemath-knots/blob/main/docs/pages/under-construction.md#php) | [Swift (under construction)](https://github.com/ricemath/ricemath-knots/blob/main/docs/pages/under-construction.md#swift) | [Visual Basic (under construction)](https://github.com/ricemath/ricemath-knots/blob/main/docs/pages/under-construction.md#vb)

## In plain words

This package tells you facts about [knots](https://en.wikipedia.org/wiki/Knot_theory) and [braids](https://en.wikipedia.org/wiki/Braid_group). You give it a flat drawing of a knot as a table of crossings, or a braid as a list of letters. It gives back exact whole numbers and [polynomials](https://en.wikipedia.org/wiki/Polynomial) that tell one knot from another.

It is a thin layer over the C library of `ricemath-knots`. The C library does all the work.

## Install

The package is not on CRAN. You build it from the repository. You need R, GNU make, a C compiler and the Rust tool `cargo`.

```sh
cargo build --release -p ricemath-knots-capi
export RICEMATH_KNOTS_INCLUDE="$PWD/capi/include"
export RICEMATH_KNOTS_LIB="$PWD/target/release/libricemath_knots_capi.a"
R CMD INSTALL r
```

Then load it in R:

```r
library(ricemathknots)
```

The optional tests need the package `testthat`.

## Quick start

This program closes the braid word `sigma_1^3` to a trefoil knot (the simplest knot, with three crossings). It prints three results.

```r
library(ricemathknots)
knot <- braid_closure(braid_word(2, c(1, 1, 1)))
print(writhe(knot))
print(jones_polynomial(knot))
print(knot_determinant(knot))
```

The example prints this output:

```text
[1] 3
$low
[1] 2

$coeffs
[1]  1  0  0  0  1  0 -1

[1] 3
```

The Jones polynomial uses the variable `s = t^(1/2)`. `low` is the lowest power. Coefficient `i` of `coeffs` multiplies `s^(low+i)`. So the output means `s^2 + s^6 - s^8`.

## Functions

All results are exact. No value has a physical unit, so the unit of each input and result is `none`.

A diagram is an integer matrix with 4 columns and one row per crossing. Each row holds the four edge labels of one crossing (0 to 255). Make it with `pd_code(c(a, b, c, d), ...)`. A diagram has at most 64 rows.

A braid is a list made with `braid_word(strands, letters)`. A letter `i` or `-i` tells which two neighbouring strands cross. A braid has at most 64 letters.

A polynomial is a list with `low` (the lowest power) and `coeffs` (the coefficients from `low` upward). `knots_version()` gives the version of the C library as a string.

Every function of the library is in this package. The package has no `_f32` forms: it uses exact integers only.

**Setup:**

The examples use two diagrams, `trefoil` and `hopf`. Run this block first, before the first example, to define them:

```r
trefoil <- pd_code(c(4,2,5,1), c(2,6,3,5), c(6,4,1,3))
hopf <- pd_code(c(1,3,2,4), c(3,1,4,2))
```

| Function | What it does |
|---|---|
| [`alexander_polynomial`](#alexander_polynomial) | Gives you the Alexander polynomial, a formula that is the same for the same knot. |
| [`conway_polynomial`](#conway_polynomial) | Gives you the Conway polynomial, the same knot formula in another letter. |
| [`knot_determinant`](#knot_determinant) | Gives you one whole number of a knot. |
| [`arf_invariant`](#arf_invariant) | Tells you the Arf invariant of a knot: 0 or 1. |
| [`braid_closure`](#braid_closure) | Turns a braid into the diagram of its closed loop. |
| [`exponent_sum`](#exponent_sum) | Tells you the number of positive letters minus the number of negative letters of a braid word. |
| [`fox_coloring_count`](#fox_coloring_count) | Tells you how many ways you can colour the edges with numbers modulo a prime so that the colour rule holds at each crossing. |
| [`is_tricolorable`](#is_tricolorable) | Tells you if a diagram can be coloured with three colours and at least two different colours. |
| [`fox_coloring_count_mod`](#fox_coloring_count_mod) | Tells you the same count for any modulus, not only a prime. |
| [`is_fox_colorable`](#is_fox_colorable) | Tells you if a diagram has a colouring with at least two different colours modulo `n`. |
| [`handle_reduce`](#handle_reduce) | Makes a braid word shorter without a change of the braid. |
| [`is_trivial_braid`](#is_trivial_braid) | Tells you if a braid does nothing, so that it is the same as no crossings at all. |
| [`braids_equal`](#braids_equal) | Tells you if two braid words give the same braid, even when they look different. |
| [`sigma_compare`](#sigma_compare) | Tells you which of two braids is smaller in the Dehornoy order. |
| [`burau_matrix`](#burau_matrix) | Gives you the Burau matrix of a braid: a table of polynomials that describes the braid. |
| [`component_count`](#component_count) | Tells you how many separate loops the diagram has. |
| [`writhe`](#writhe) | Tells you the sum of the signs of all crossings. |
| [`linking_number`](#linking_number) | Tells you how many times two loops of a link wind around each other. |
| [`kauffman_bracket`](#kauffman_bracket) | Gives you the Kauffman bracket, a raw formula that you make from the diagram. |
| [`jones_polynomial`](#jones_polynomial) | Gives you the Jones polynomial, a well known knot formula. |
| [`all_a_state_circles`](#all_a_state_circles) | Tells you how many circles you get when you smooth every crossing the A way. |
| [`all_b_state_circles`](#all_b_state_circles) | Tells you how many circles you get when you smooth every crossing the B way. |
| [`is_plus_adequate`](#is_plus_adequate) | Tells you if a diagram passes the plus adequacy test. |
| [`is_minus_adequate`](#is_minus_adequate) | Tells you if a diagram passes the minus adequacy test. |
| [`homfly_polynomial`](#homfly_polynomial) | Gives you the HOMFLY-PT polynomial, a formula with two letters. |
| [`braid_index_lower_bound`](#braid_index_lower_bound) | Tells you the least number of strands that a braid needs to make this knot. |
| [`mirror`](#mirror) | Gives you the mirror image of a diagram. |
| [`seifert_circle_count`](#seifert_circle_count) | Tells you how many circles you get when you smooth every crossing along the direction of the string. |
| [`is_alternating`](#is_alternating) | Tells you if the string goes over, under, over, under all along each loop. |
| [`kink_count`](#kink_count) | Tells you how many small twists a diagram has. |
| [`remove_kinks`](#remove_kinks) | Removes all small twists from a diagram. |

### `alexander_polynomial`

**In plain words:** Gives you the Alexander polynomial, a formula that is the same for the same knot. You need it to tell two knots apart.

**Call:**

```r
alexander_polynomial(pd)
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `pd` | matrix | none | The diagram: an integer matrix, one row per crossing, 4 labels per row. Make it with `pd_code()` or take it from `braid_closure()`. | 0 to 20 crossings (64 rows at most are read) |

**Result:** Polynomial in `t`, no unit: a list with `low` (the lowest power) and `coeffs` (the coefficients from `low` upward). The unknot gives 1.

**Errors:** a rejected input stops with an error of class `ricemath_knots_error` (see [Errors](#errors)).

**Example:**

```r
alexander_polynomial(trefoil)
```

The example prints this output:

```text
$low
[1] -1

$coeffs
[1]  1 -1  1
```

### `conway_polynomial`

**In plain words:** Gives you the Conway polynomial, the same knot formula in another letter. You need it when you want small whole numbers in front of the powers of `z`.

**Call:**

```r
conway_polynomial(pd)
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `pd` | matrix | none | The diagram: an integer matrix, one row per crossing, 4 labels per row. Make it with `pd_code()` or take it from `braid_closure()`. | 0 to 20 crossings (64 rows at most are read) |

**Result:** Polynomial in `z`, no unit: a list with `low` (the lowest power) and `coeffs` (the coefficients from `low` upward).

**Errors:** a rejected input stops with an error of class `ricemath_knots_error` (see [Errors](#errors)).

**Example:**

```r
conway_polynomial(trefoil)
```

The example prints this output:

```text
$low
[1] 0

$coeffs
[1] 1 0 1
```

### `knot_determinant`

**In plain words:** Gives you one whole number of a knot. You need it as a quick test: different numbers mean different knots.

**Call:**

```r
knot_determinant(pd)
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `pd` | matrix | none | The diagram: an integer matrix, one row per crossing, 4 labels per row. Make it with `pd_code()` or take it from `braid_closure()`. | 0 to 20 crossings (64 rows at most are read) |

**Result:** A whole number, no unit.

**Errors:** a rejected input stops with an error of class `ricemath_knots_error` (see [Errors](#errors)).

**Example:**

```r
knot_determinant(trefoil)
```

The example prints this output:

```text
[1] 3
```

### `arf_invariant`

**In plain words:** Tells you the Arf invariant of a knot: 0 or 1. You need it to tell apart some knots that other numbers do not separate.

**Call:**

```r
arf_invariant(pd)
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `pd` | matrix | none | The diagram: an integer matrix, one row per crossing, 4 labels per row. Make it with `pd_code()` or take it from `braid_closure()`. | 0 to 20 crossings (64 rows at most are read) |

**Result:** The whole number 0 or 1, no unit.

**Errors:** a rejected input stops with an error of class `ricemath_knots_error` (see [Errors](#errors)).

**Example:**

```r
arf_invariant(trefoil)
```

The example prints this output:

```text
[1] 1
```

### `braid_closure`

**In plain words:** Turns a braid into the diagram of its closed loop. You need it when you have a braid and want a knot invariant.

**Call:**

```r
braid_closure(b)
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `b` | list | none | A braid made with `braid_word()`. | at most 64 letters |

**Result:** A diagram (a list with `crossings` and `signs`), no unit. Pass it to any function that takes `pd`.

**Errors:** a rejected input stops with an error of class `ricemath_knots_error` (see [Errors](#errors)).

**Example:**

```r
braid_closure(braid_word(2, c(1, 1, 1)))$crossings
```

The example prints this output:

```text
     [,1] [,2] [,3] [,4]
[1,]    4    2    5    1
[2,]    2    6    3    5
[3,]    6    4    1    3
```

### `exponent_sum`

**In plain words:** Tells you the number of positive letters minus the number of negative letters of a braid word. You need it as a quick check of a braid.

**Call:**

```r
exponent_sum(b)
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `b` | list | none | A braid made with `braid_word()`. | at most 64 letters |

**Result:** A whole number, no unit.

**Errors:** a rejected input stops with an error of class `ricemath_knots_error` (see [Errors](#errors)).

**Example:**

```r
exponent_sum(braid_word(3, c(1, -2, 1)))
```

The example prints this output:

```text
[1] 1
```

### `fox_coloring_count`

**In plain words:** Tells you how many ways you can colour the edges with numbers modulo a prime so that the colour rule holds at each crossing. You need it to tell knots apart.

**Call:**

```r
fox_coloring_count(pd, p)
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `pd` | matrix | none | The diagram: an integer matrix, one row per crossing, 4 labels per row. Make it with `pd_code()` or take it from `braid_closure()`. | 0 to 20 crossings (64 rows at most are read) |
| `p` | whole number | none | The modulus. | a prime below 2^16 |

**Result:** A count as a decimal string, no unit (a count can be larger than 2^53).

**Errors:** a rejected input stops with an error of class `ricemath_knots_error` (see [Errors](#errors)).

**Example:**

```r
fox_coloring_count(trefoil, 3)
```

The example prints this output:

```text
[1] "9"
```

### `is_tricolorable`

**In plain words:** Tells you if a diagram can be coloured with three colours and at least two different colours. You need it to prove that a knot is not the unknot.

**Call:**

```r
is_tricolorable(pd)
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `pd` | matrix | none | The diagram: an integer matrix, one row per crossing, 4 labels per row. Make it with `pd_code()` or take it from `braid_closure()`. | 0 to 20 crossings (64 rows at most are read) |

**Result:** `TRUE` or `FALSE`.

**Errors:** a rejected input stops with an error of class `ricemath_knots_error` (see [Errors](#errors)).

**Example:**

```r
is_tricolorable(trefoil)
```

The example prints this output:

```text
[1] TRUE
```

### `fox_coloring_count_mod`

**In plain words:** Tells you the same count for any modulus, not only a prime. You need it when you work modulo 4, 6 or 9.

**Call:**

```r
fox_coloring_count_mod(pd, n)
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `pd` | matrix | none | The diagram: an integer matrix, one row per crossing, 4 labels per row. Make it with `pd_code()` or take it from `braid_closure()`. | 0 to 20 crossings (64 rows at most are read) |
| `n` | whole number | none | The modulus. | 2 to 2^16 - 1 (see the error reason) |

**Result:** A count as a decimal string, no unit.

**Errors:** a rejected input stops with an error of class `ricemath_knots_error` (see [Errors](#errors)).

**Example:**

```r
fox_coloring_count_mod(trefoil, 4)
```

The example prints this output:

```text
[1] "4"
```

### `is_fox_colorable`

**In plain words:** Tells you if a diagram has a colouring with at least two different colours modulo `n`. You need it for a quick yes or no.

**Call:**

```r
is_fox_colorable(pd, n)
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `pd` | matrix | none | The diagram: an integer matrix, one row per crossing, 4 labels per row. Make it with `pd_code()` or take it from `braid_closure()`. | 0 to 20 crossings (64 rows at most are read) |
| `n` | whole number | none | The modulus. | 2 to 2^16 - 1 (see the error reason) |

**Result:** `TRUE` or `FALSE`.

**Errors:** a rejected input stops with an error of class `ricemath_knots_error` (see [Errors](#errors)).

**Example:**

```r
is_fox_colorable(trefoil, 5)
```

The example prints this output:

```text
[1] FALSE
```

### `handle_reduce`

**In plain words:** Makes a braid word shorter without a change of the braid. You need it when you want a simpler word.

**Call:**

```r
handle_reduce(b)
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `b` | list | none | A braid made with `braid_word()`. | at most 64 letters |

**Result:** A braid (a list with `strands` and `letters`), no unit.

**Errors:** a rejected input stops with an error of class `ricemath_knots_error` (see [Errors](#errors)).

**Example:**

```r
handle_reduce(braid_word(2, c(1, -1, 1)))
```

The example prints this output:

```text
$strands
[1] 2

$letters
[1] 1
```

### `is_trivial_braid`

**In plain words:** Tells you if a braid does nothing, so that it is the same as no crossings at all. You need it to test a long word.

**Call:**

```r
is_trivial_braid(b)
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `b` | list | none | A braid made with `braid_word()`. | at most 64 letters |

**Result:** `TRUE` or `FALSE`.

**Errors:** a rejected input stops with an error of class `ricemath_knots_error` (see [Errors](#errors)).

**Example:**

```r
is_trivial_braid(braid_word(2, c(1, -1)))
```

The example prints this output:

```text
[1] TRUE
```

### `braids_equal`

**In plain words:** Tells you if two braid words give the same braid, even when they look different. You need it to compare two words.

**Call:**

```r
braids_equal(a, b)
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `a` | list | none | A braid made with `braid_word()`. | at most 64 letters |
| `b` | list | none | A braid made with `braid_word()`. | at most 64 letters |

**Result:** `TRUE` or `FALSE`.

**Errors:** a rejected input stops with an error of class `ricemath_knots_error` (see [Errors](#errors)).

**Example:**

```r
braids_equal(braid_word(3, c(1, 2, 1)), braid_word(3, c(2, 1, 2)))
```

The example prints this output:

```text
[1] TRUE
```

### `sigma_compare`

**In plain words:** Tells you which of two braids is smaller in the Dehornoy order. You need it to sort braids.

**Call:**

```r
sigma_compare(a, b)
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `a` | list | none | A braid made with `braid_word()`. | at most 64 letters |
| `b` | list | none | A braid made with `braid_word()`. | at most 64 letters |

**Result:** A whole number, no unit: -1 if `a` is smaller, 0 if equal, 1 if `a` is larger (Dehornoy order).

**Errors:** a rejected input stops with an error of class `ricemath_knots_error` (see [Errors](#errors)).

**Example:**

```r
sigma_compare(braid_word(2, 1), braid_word(2, -1))
```

The example prints this output:

```text
[1] 1
```

### `burau_matrix`

**In plain words:** Gives you the Burau matrix of a braid: a table of polynomials that describes the braid. You need it for algebra work on braids.

**Call:**

```r
burau_matrix(b)
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `b` | list | none | A braid made with `braid_word()`. | at most 64 letters |

**Result:** A list of strands x strands polynomials (each with `low` and `coeffs`), row by row, no unit.

**Errors:** a rejected input stops with an error of class `ricemath_knots_error` (see [Errors](#errors)).

**Example:**

```r
length(burau_matrix(braid_word(3, c(1, -2))))
```

The example prints this output:

```text
[1] 9
```

### `component_count`

**In plain words:** Tells you how many separate loops the diagram has. You need it to know if you have a knot (one loop) or a link (more loops).

**Call:**

```r
component_count(pd)
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `pd` | matrix | none | The diagram: an integer matrix, one row per crossing, 4 labels per row. Make it with `pd_code()` or take it from `braid_closure()`. | 0 to 20 crossings (64 rows at most are read) |

**Result:** A number, no unit (the count of separate loops).

**Errors:** a rejected input stops with an error of class `ricemath_knots_error` (see [Errors](#errors)).

**Example:**

```r
component_count(trefoil)
```

The example prints this output:

```text
[1] 1
```

### `writhe`

**In plain words:** Tells you the sum of the signs of all crossings. It shows how much the diagram twists. You need it to turn a bracket into a Jones polynomial.

**Call:**

```r
writhe(pd)
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `pd` | matrix | none | The diagram: an integer matrix, one row per crossing, 4 labels per row. Make it with `pd_code()` or take it from `braid_closure()`. | 0 to 20 crossings (64 rows at most are read) |

**Result:** A whole number, no unit.

**Errors:** a rejected input stops with an error of class `ricemath_knots_error` (see [Errors](#errors)).

**Example:**

```r
writhe(trefoil)
```

The example prints this output:

```text
[1] 3
```

### `linking_number`

**In plain words:** Tells you how many times two loops of a link wind around each other. You need it when a link has two or more loops.

**Call:**

```r
linking_number(pd, i, j)
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `pd` | matrix | none | The diagram: an integer matrix, one row per crossing, 4 labels per row. Make it with `pd_code()` or take it from `braid_closure()`. | 0 to 20 crossings (64 rows at most are read) |
| `i` | whole number | none | Index of the first loop. | below the component count |
| `j` | whole number | none | Index of the second loop. | below the component count, not equal to `i` |

**Result:** A whole number, no unit.

**Errors:** a rejected input stops with an error of class `ricemath_knots_error` (see [Errors](#errors)).

**Example:**

```r
linking_number(hopf, 0, 1)
```

The example prints this output:

```text
[1] 1
```

### `kauffman_bracket`

**In plain words:** Gives you the Kauffman bracket, a raw formula that you make from the diagram. You need it as the first step of the Jones polynomial.

**Call:**

```r
kauffman_bracket(pd)
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `pd` | matrix | none | The diagram: an integer matrix, one row per crossing, 4 labels per row. Make it with `pd_code()` or take it from `braid_closure()`. | 0 to 20 crossings (64 rows at most are read) |

**Result:** Polynomial in `A`, no unit: a list with `low` (the lowest power) and `coeffs` (the coefficients from `low` upward).

**Errors:** a rejected input stops with an error of class `ricemath_knots_error` (see [Errors](#errors)).

**Example:**

```r
kauffman_bracket(trefoil)
```

The example prints this output:

```text
$low
[1] -7

$coeffs
 [1]  1  0  0  0 -1  0  0  0  0  0  0  0 -1
```

### `jones_polynomial`

**In plain words:** Gives you the Jones polynomial, a well known knot formula. You need it to tell a knot from its mirror image, and to tell many knots apart.

**Call:**

```r
jones_polynomial(pd)
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `pd` | matrix | none | The diagram: an integer matrix, one row per crossing, 4 labels per row. Make it with `pd_code()` or take it from `braid_closure()`. | 0 to 20 crossings (64 rows at most are read) |

**Result:** Polynomial in `s = t^(1/2)`, no unit: a list with `low` (the lowest power) and `coeffs` (the coefficients from `low` upward).

**Errors:** a rejected input stops with an error of class `ricemath_knots_error` (see [Errors](#errors)).

**Example:**

```r
jones_polynomial(trefoil)
```

The example prints this output:

```text
$low
[1] 2

$coeffs
[1]  1  0  0  0  1  0 -1
```

### `all_a_state_circles`

**In plain words:** Tells you how many circles you get when you smooth every crossing the A way. You need it for the adequacy tests and for the width of the bracket.

**Call:**

```r
all_a_state_circles(pd)
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `pd` | matrix | none | The diagram: an integer matrix, one row per crossing, 4 labels per row. Make it with `pd_code()` or take it from `braid_closure()`. | 0 to 20 crossings (64 rows at most are read) |

**Result:** A number, no unit (the count of circles).

**Errors:** a rejected input stops with an error of class `ricemath_knots_error` (see [Errors](#errors)).

**Example:**

```r
all_a_state_circles(trefoil)
```

The example prints this output:

```text
[1] 2
```

### `all_b_state_circles`

**In plain words:** Tells you how many circles you get when you smooth every crossing the B way. You need it together with `all_a_state_circles`.

**Call:**

```r
all_b_state_circles(pd)
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `pd` | matrix | none | The diagram: an integer matrix, one row per crossing, 4 labels per row. Make it with `pd_code()` or take it from `braid_closure()`. | 0 to 20 crossings (64 rows at most are read) |

**Result:** A number, no unit (the count of circles).

**Errors:** a rejected input stops with an error of class `ricemath_knots_error` (see [Errors](#errors)).

**Example:**

```r
all_b_state_circles(trefoil)
```

The example prints this output:

```text
[1] 3
```

### `is_plus_adequate`

**In plain words:** Tells you if a diagram passes the plus adequacy test. A diagram that passes it shows its crossing count in the Jones polynomial. You need it to know how good a diagram is.

**Call:**

```r
is_plus_adequate(pd)
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `pd` | matrix | none | The diagram: an integer matrix, one row per crossing, 4 labels per row. Make it with `pd_code()` or take it from `braid_closure()`. | 0 to 20 crossings (64 rows at most are read) |

**Result:** `TRUE` or `FALSE`.

**Errors:** a rejected input stops with an error of class `ricemath_knots_error` (see [Errors](#errors)).

**Example:**

```r
is_plus_adequate(trefoil)
```

The example prints this output:

```text
[1] TRUE
```

### `is_minus_adequate`

**In plain words:** Tells you if a diagram passes the minus adequacy test. It is the same test with the other smoothing. You need it together with `is_plus_adequate`.

**Call:**

```r
is_minus_adequate(pd)
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `pd` | matrix | none | The diagram: an integer matrix, one row per crossing, 4 labels per row. Make it with `pd_code()` or take it from `braid_closure()`. | 0 to 20 crossings (64 rows at most are read) |

**Result:** `TRUE` or `FALSE`.

**Errors:** a rejected input stops with an error of class `ricemath_knots_error` (see [Errors](#errors)).

**Example:**

```r
is_minus_adequate(trefoil)
```

The example prints this output:

```text
[1] TRUE
```

### `homfly_polynomial`

**In plain words:** Gives you the HOMFLY-PT polynomial, a formula with two letters. It holds more than the Jones and Alexander formulas. You need it for a fine test of two knots.

**Call:**

```r
homfly_polynomial(pd)
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `pd` | matrix | none | The diagram: an integer matrix, one row per crossing, 4 labels per row. Make it with `pd_code()` or take it from `braid_closure()`. | 0 to 20 crossings (64 rows at most are read) |

**Result:** A polynomial in two letters, no unit, as the list that the package returns (see the example).

**Errors:** a rejected input stops with an error of class `ricemath_knots_error` (see [Errors](#errors)).

**Example:**

```r
names(homfly_polynomial(trefoil))
```

The example prints this output:

```text
[1] "v_min"  "z_min"  "coeffs"
```

### `braid_index_lower_bound`

**In plain words:** Tells you the least number of strands that a braid needs to make this knot. The true number is this number or more. You need it to judge how complex a knot is.

**Call:**

```r
braid_index_lower_bound(pd)
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `pd` | matrix | none | The diagram: an integer matrix, one row per crossing, 4 labels per row. Make it with `pd_code()` or take it from `braid_closure()`. | 0 to 20 crossings (64 rows at most are read) |

**Result:** A number, no unit (a count of strands).

**Errors:** a rejected input stops with an error of class `ricemath_knots_error` (see [Errors](#errors)).

**Example:**

```r
braid_index_lower_bound(trefoil)
```

The example prints this output:

```text
[1] 2
```

### `mirror`

**In plain words:** Gives you the mirror image of a diagram. You need it to test if a knot is the same as its mirror image.

**Call:**

```r
mirror(pd)
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `pd` | matrix | none | The diagram: an integer matrix, one row per crossing, 4 labels per row. Make it with `pd_code()` or take it from `braid_closure()`. | 0 to 20 crossings (64 rows at most are read) |

**Result:** A diagram, no unit.

**Errors:** a rejected input stops with an error of class `ricemath_knots_error` (see [Errors](#errors)).

**Example:**

```r
mirror(trefoil)$crossings
```

The example prints this output:

```text
     [,1] [,2] [,3] [,4]
[1,]    1    4    2    5
[2,]    5    2    6    3
[3,]    3    6    4    1
```

### `seifert_circle_count`

**In plain words:** Tells you how many circles you get when you smooth every crossing along the direction of the string. You need it for questions about the genus and the braid index.

**Call:**

```r
seifert_circle_count(pd)
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `pd` | matrix | none | The diagram: an integer matrix, one row per crossing, 4 labels per row. Make it with `pd_code()` or take it from `braid_closure()`. | 0 to 20 crossings (64 rows at most are read) |

**Result:** A number, no unit (the count of circles).

**Errors:** a rejected input stops with an error of class `ricemath_knots_error` (see [Errors](#errors)).

**Example:**

```r
seifert_circle_count(trefoil)
```

The example prints this output:

```text
[1] 2
```

### `is_alternating`

**In plain words:** Tells you if the string goes over, under, over, under all along each loop. You need it because alternating knots have simpler rules.

**Call:**

```r
is_alternating(pd)
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `pd` | matrix | none | The diagram: an integer matrix, one row per crossing, 4 labels per row. Make it with `pd_code()` or take it from `braid_closure()`. | 0 to 20 crossings (64 rows at most are read) |

**Result:** `TRUE` or `FALSE`.

**Errors:** a rejected input stops with an error of class `ricemath_knots_error` (see [Errors](#errors)).

**Example:**

```r
is_alternating(trefoil)
```

The example prints this output:

```text
[1] TRUE
```

### `kink_count`

**In plain words:** Tells you how many small twists a diagram has. You need it to see if you can make the diagram simpler.

**Call:**

```r
kink_count(pd)
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `pd` | matrix | none | The diagram: an integer matrix, one row per crossing, 4 labels per row. Make it with `pd_code()` or take it from `braid_closure()`. | 0 to 20 crossings (64 rows at most are read) |

**Result:** A number, no unit.

**Errors:** a rejected input stops with an error of class `ricemath_knots_error` (see [Errors](#errors)).

**Example:**

```r
kink_count(trefoil)
```

The example prints this output:

```text
[1] 0
```

### `remove_kinks`

**In plain words:** Removes all small twists from a diagram. You need it as a first step, because a diagram with fewer crossings runs faster in the other functions.

**Call:**

```r
remove_kinks(pd)
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `pd` | matrix | none | The diagram: an integer matrix, one row per crossing, 4 labels per row. Make it with `pd_code()` or take it from `braid_closure()`. | 0 to 20 crossings (64 rows at most are read) |

**Result:** A list with the shorter diagram in `$pd`, no unit.

**Errors:** a rejected input stops with an error of class `ricemath_knots_error` (see [Errors](#errors)).

**Example:**

```r
remove_kinks(trefoil)$pd$crossings
```

The example prints this output:

```text
     [,1] [,2] [,3] [,4]
[1,]    4    2    5    1
[2,]    2    6    3    5
[3,]    6    4    1    3
```

## Errors

When the C library rejects an input, the function stops with an R error of class `ricemath_knots_error`. The same class is used when the package itself rejects an input, for example a braid with more than 64 letters. The error is a normal R condition, so the session goes on. It has these fields:

- `kind`: the kind of fault, for example `invalid_input`.
- `field`: the name of the input that is wrong.
- `reason`: a short text that tells why.
- `status`: a non-zero whole number.

This program gives a function a wrong input and reads the error:

```r
library(ricemathknots)
knot <- braid_closure(braid_word(2, c(1, 1, 1)))
e <- tryCatch(fox_coloring_count(knot, 4), ricemath_knots_error = function(e) e)
print(e$kind)
print(e$reason)
print(conditionMessage(e))
```

The example prints this output:

```text
[1] "invalid_input"
[1] "must be a prime below 2^16"
[1] "must be a prime below 2^16 (invalid_input): p"
```

A wrong shape of argument (for example a text where a matrix is needed) is a plain R error with a short message.

## Number types

Polynomial coefficients and counts are whole numbers. Counts that can be larger than 2^53 (the Fox colouring counts) are decimal strings, so no digit is lost. Other small counts are numbers, and the signs and flags are whole numbers or `TRUE` and `FALSE`.

## Accuracy

Every result is an exact integer, so the tests compare results for equality. They use no tolerance. The package tests replay every case of the library test table through R.

## Sources

The [formulas and the references](https://github.com/ricemath/ricemath-knots/blob/main/docs/pages/functions.md) are on the shared function page.

## Release notes

Newest first. The [full change log](https://github.com/ricemath/ricemath-knots/blob/main/CHANGELOG.md) has the rest.

- **0.1.2 (2026-12-24):** this page. Each function has a section in plain words with its inputs, its result, its errors and an example with its real output. No change to the functions or their results.
- **0.1.1:** the R package in source form, with all functions of the library.

## Help

If something is wrong or unclear, open an issue on the [issues page](https://github.com/ricemath/ricemath-knots/issues).

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-knots/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-knots/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
