# ricemath-knots for Fortran

**Languages:** [Rust](https://github.com/ricemath/ricemath-knots/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-knots/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-knots/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-knots/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-knots/blob/main/docs/c-api.md) | [R (under construction)](https://github.com/ricemath/ricemath-knots/blob/main/docs/pages/under-construction.md#r) | [Perl](https://github.com/ricemath/ricemath-knots/blob/main/docs/perl.md) | [Java (under construction)](https://github.com/ricemath/ricemath-knots/blob/main/docs/pages/under-construction.md#java) | [Ada](https://github.com/ricemath/ricemath-knots/blob/main/docs/ada.md) | [Kotlin (under construction)](https://github.com/ricemath/ricemath-knots/blob/main/docs/pages/under-construction.md#kotlin) | [Fortran](https://github.com/ricemath/ricemath-knots/blob/main/fortran/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-knots/blob/main/docs/matlab.md) | [C# and .NET (under construction)](https://github.com/ricemath/ricemath-knots/blob/main/docs/pages/under-construction.md#csharp) | [Excel](https://github.com/ricemath/ricemath-knots/blob/main/docs/excel.md) | [PHP (under construction)](https://github.com/ricemath/ricemath-knots/blob/main/docs/pages/under-construction.md#php) | [Swift (under construction)](https://github.com/ricemath/ricemath-knots/blob/main/docs/pages/under-construction.md#swift) | [Visual Basic (under construction)](https://github.com/ricemath/ricemath-knots/blob/main/docs/pages/under-construction.md#vb)

This library answers questions about knots, links and braids with exact whole numbers. You describe a loop of string as a list of crossings. The library tells you, for example, if the loop is really knotted or how many loops there are. No result has a rounding error. This package calls the C library of `ricemath-knots` for the calculations.

The source folder of this package is https://github.com/ricemath/ricemath-knots/tree/main/fortran .

## Install

You need `gfortran`, `fpm` (the Fortran package manager), Git and Rust. Rust builds the C library that this package calls. The steps below are for Linux. Get the source and build the C library:

```sh
git clone https://github.com/ricemath/ricemath-knots
cd ricemath-knots
cargo build --release -p ricemath-knots-capi
```

Add the package to the `fpm.toml` of your own project. The path goes from your project to the `fortran` folder:

```toml
[dependencies]
ricemath-knots.path = "../ricemath-knots/fortran"
```

Then tell `fpm` where the C library is, and run your program:

```sh
export LD_LIBRARY_PATH="$PWD/../ricemath-knots/target/release"
fpm run --link-flag "-L$PWD/../ricemath-knots/target/release"
```

## Example

This program makes a trefoil, the simplest knot, from a braid. It asks three questions about the knot. Then it gives the library a wrong diagram and reads the error.

<!-- source of fortran/example/example.f90 -->
```fortran
program example
  use, intrinsic :: iso_c_binding, only: c_int64_t
  use ricemath_knots
  implicit none
  type(rm_braid) :: b
  type(rm_pd) :: pd
  type(rm_laurent) :: jones
  type(rm_detail) :: detail
  integer(c_int64_t) :: det
  integer :: status, n

  ! The closure of the braid s1 s1 s1 is the trefoil knot.
  b%strands = 2
  b%len = 3
  b%letters(1:3) = [1, 1, 1]
  call rm_braid_closure(b, pd, status)
  if (status /= 0) error stop "closure failed"

  call rm_knot_determinant(pd, det, status)
  print '(A,I0)', "determinant: ", det
  call rm_component_count(pd, n, status)
  print '(A,I0)', "components: ", n
  call rm_jones_polynomial(pd, jones, status)
  print '(A,I0,A,*(I0,1X))', "jones: low=", jones%low, " coeffs=", jones%coeffs(1:jones%len)

  ! A diagram with a wrong label gives an error, not a stop.
  pd%count = 1
  pd%crossings(:, 1) = [1, 1, 1, 1]
  call rm_knot_determinant(pd, det, status, detail)
  print '(A,A)', "error: ", rm_error_kind_name(rm_error_kind(status))
  print '(A,A)', "field: ", rm_detail_text(detail%field)
end program example
```

Output:

<!-- expected output of fortran/example/example.f90 -->
```text
determinant: 3
components: 1
jones: low=2 coeffs=1 0 0 0 1 0 -1
error: invalid_input
field: crossings
```

The first number in `jones%coeffs` belongs to the power `low`, here 2. The powers are those of `s`, where `s` squared is `t`. So this polynomial is `t + t^3 - t^4`.

## Inputs

All numbers are plain numbers without a unit.

- `rm_pd` is a PD code, a list of crossings. Set `count` to the number of crossings, from 0 to 64. Set `crossings(:, k)` to the four edge labels of crossing `k`. Start at the edge that comes in below, and go counterclockwise. The labels are the whole numbers from 1 to twice the count, and each one appears two times. A count of 0 is the unknot. The library fills `signs` in a result and does not read it.
- `rm_braid` is a braid word. Set `strands` from 2 to 16, `len` from 0 to 64, and the first `len` entries of `letters`. Letter `k` means that strand `k` and strand `k+1` cross. The sign says in which way they cross.

## Results

- `rm_laurent` is a polynomial in one letter. `coeffs(k)` is the number in front of the power `low + k - 1`, for `k` from 1 to `len`.
- `rm_poly2` is a polynomial in `v` and `z`. `coeffs(b - RM_POLY2_Z_MIN + 1, a - RM_POLY2_V_MIN + 1)` is the number in front of `v^a z^b`.

## Errors

Each routine ends with `status` and `detail`. A `status` of 0 means that the result is good. Use the result only then. A wrong input does not stop your program.

You can leave out `detail`. If you pass an `rm_detail`, it tells you more about an error:

- `rm_error_kind_name(status)` gives the kind of the error as text.
- `rm_detail_text(detail%field)` gives the name of the wrong input.
- `rm_detail_text(detail%reason)` gives the rule that the input breaks. It can be empty.

The kind `invalid_input` means that an input breaks a rule. The kind `no_value` means that the inputs are good but there is no result, for example because a number is too large. `rm_version()` gives the version of the C library.

Every function below also gives `invalid_input` when its PD code or braid word breaks a rule of the section Inputs.

## Facts about a diagram

### component_count

**In plain words:** Tells you how many separate loops the diagram has. You need it to know if you have a knot (one loop) or a link (more loops).

```fortran
call rm_component_count(pd, value, status, detail)
```

**Inputs:** `pd`: a PD code (a checked list of crossings, 0 to 64 crossings).

**Result:** `value`: a whole number: the count of loops. The empty diagram gives 1 (the unknot). `value` is of type `integer`.

**It fails when:** It does not fail.

### writhe

**In plain words:** Tells you the sum of the signs of all crossings. It shows how much the diagram twists. You need it to turn a bracket into a Jones polynomial.

```fortran
call rm_writhe(pd, value, status, detail)
```

**Inputs:** `pd`: a PD code (0 to 64 crossings).

**Result:** `value`: a whole number (positive, zero or negative). `value` is of type `integer`.

**It fails when:** It does not fail.

### linking_number

**In plain words:** Tells you how many times two loops of a link wind around each other. You need it when a link has two or more loops.

```fortran
call rm_linking_number(pd, i, j, value, status, detail)
```

**Inputs:** `pd`: a PD code (0 to 64 crossings). `i` and `j`: the numbers of two loops, counted from 0. Each must be below the loop count, and they must differ.

**Result:** `value`: a whole number: half the sum of the signs of the crossings between the two loops. `value` is of type `integer`.

**It fails when:** `i` is not below the loop count. `j` is not below the loop count, or `j` equals `i`.

### seifert_circle_count

**In plain words:** Tells you how many circles you get when you smooth every crossing along the direction of the string. You need it for questions about the genus and the braid index.

```fortran
call rm_seifert_circle_count(pd, value, status, detail)
```

**Inputs:** `pd`: a PD code (0 to 64 crossings).

**Result:** `value`: a whole number: the count of circles. The empty diagram gives 1. `value` is of type `integer`.

**It fails when:** It does not fail.

## Braids

### braid_closure

**In plain words:** Turns a braid into the diagram of its closed loop. You need it when you have a braid and want a knot invariant.

```fortran
call rm_braid_closure(b, out, status, detail)
```

**Inputs:** `b`: a braid word (2 to 16 strands, 0 to 64 letters). Each letter is a whole number with a sign. Its size is from 1 to the strand count minus 1.

**Result:** `out`: a PD code of the closure. `out` is of type `rm_pd`.

**It fails when:** A strand takes part in no letter, so the closure is not a valid diagram.

### exponent_sum

**In plain words:** Tells you the number of positive letters minus the number of negative letters of a braid word. You need it as a quick check of a braid.

```fortran
call rm_exponent_sum(b, value, status, detail)
```

**Inputs:** `b`: a braid word (2 to 16 strands, 0 to 64 letters).

**Result:** `value`: a whole number from -64 to 64. `value` is of type `integer`.

**It fails when:** It does not fail.

### handle_reduce

**In plain words:** Makes a braid word shorter without a change of the braid. You need it when you want a simpler word.

```fortran
call rm_handle_reduce(b, out, status, detail)
```

**Inputs:** `b`: a braid word (2 to 16 strands, 0 to 64 letters).

**Result:** `out`: a new braid word with the same number of strands. `out` is of type `rm_braid`.

**It fails when:** The work needs more than 4096 letters. The result has more than 64 letters.

### is_trivial_braid

**In plain words:** Tells you if a braid does nothing, so that it is the same as no crossings at all. You need it to test a long word.

```fortran
call rm_is_trivial_braid(b, value, status, detail)
```

**Inputs:** `b`: a braid word (2 to 16 strands, 0 to 64 letters).

**Result:** `value`: `.true.` when the braid is the identity, `.false.` when it is not. `value` is of type `logical`.

**It fails when:** The work needs more than 4096 letters.

### braids_equal

**In plain words:** Tells you if two braid words give the same braid, even when they look different. You need it to compare two words.

```fortran
call rm_braids_equal(a, b, value, status, detail)
```

**Inputs:** `a` and `b`: two braid words with the same number of strands (2 to 16). Each has 0 to 64 letters.

**Result:** `value`: `.true.` when both words give the same braid. `value` is of type `logical`.

**It fails when:** The two words have different numbers of strands. The work needs more than 4096 letters.

### sigma_compare

**In plain words:** Tells you which of two braids is smaller in the Dehornoy order. You need it to sort braids.

```fortran
call rm_sigma_compare(a, b, value, status, detail)
```

**Inputs:** `a` and `b`: two braid words with the same number of strands (2 to 16). Each has 0 to 64 letters.

**Result:** `value`: -1 when `a` is smaller, 0 when they are equal, 1 when `a` is larger. `value` is of type `integer`.

**It fails when:** The two words have different numbers of strands. The work needs more than 4096 letters.

### burau_matrix

**In plain words:** Gives you the Burau matrix of a braid: a table of polynomials that describes the braid. You need it for algebra work on braids.

```fortran
call rm_burau_matrix(b, out, written, status, detail)
```

**Inputs:** `b`: a braid word (2 to 16 strands, 0 to 64 letters). `out`: a buffer for the table, with at least strands times strands entries.

**Result:** `written`: the count of entries written. The table goes in `out`, row by row. `out` is an array of type `rm_laurent` and `written` is of type `integer`.

**It fails when:** `out` is too short. A coefficient or a polynomial is too large for its type.

## Polynomial invariants of a knot or link

### alexander_polynomial

**In plain words:** Gives you the Alexander polynomial, a formula that is the same for the same knot. You need it to tell two knots apart.

```fortran
call rm_alexander_polynomial(pd, out, status, detail)
```

**Inputs:** `pd`: a PD code of a knot (one loop), with 0 to 20 crossings.

**Result:** `out`: a Laurent polynomial in `t`. The unknot gives 1. `out` is of type `rm_laurent`.

**It fails when:** The diagram is a link. It has more than 20 crossings. A number is too large for its type.

### conway_polynomial

**In plain words:** Gives you the Conway polynomial, the same knot formula in another letter. You need it when you want small whole numbers in front of the powers of `z`.

```fortran
call rm_conway_polynomial(pd, out, status, detail)
```

**Inputs:** `pd`: a PD code of a knot (one loop), with 0 to 20 crossings.

**Result:** `out`: a polynomial in `z`. The unknot gives 1. `out` is of type `rm_laurent`.

**It fails when:** The diagram is a link. It has more than 20 crossings. A number is too large for its type, or the result has too many terms.

### knot_determinant

**In plain words:** Gives you one whole number of a knot. You need it as a quick test: different numbers mean different knots.

```fortran
call rm_knot_determinant(pd, value, status, detail)
```

**Inputs:** `pd`: a PD code of a knot (one loop), with 0 to 20 crossings.

**Result:** `value`: a whole number. The unknot gives 1. `value` is of type `integer(c_int64_t)`.

**It fails when:** The diagram is a link. It has more than 20 crossings. The number is too large for its type.

### arf_invariant

**In plain words:** Tells you the Arf invariant of a knot: 0 or 1. You need it to tell apart some knots that other numbers do not separate.

```fortran
call rm_arf_invariant(pd, value, status, detail)
```

**Inputs:** `pd`: a PD code of a knot (one loop), with 0 to 20 crossings.

**Result:** `value`: 0 or 1. `value` is of type `integer`.

**It fails when:** The diagram is a link. It has more than 20 crossings. A number is too large for its type.

### kauffman_bracket

**In plain words:** Gives you the Kauffman bracket, a raw formula that you make from the diagram. You need it as the first step of the Jones polynomial.

```fortran
call rm_kauffman_bracket(pd, out, status, detail)
```

**Inputs:** `pd`: a PD code with 0 to 24 crossings. It can be a link.

**Result:** `out`: a Laurent polynomial in `A`. The unknot gives 1. `out` is of type `rm_laurent`.

**It fails when:** The diagram has more than 24 crossings. A number is too large, or the result has too many terms.

### jones_polynomial

**In plain words:** Gives you the Jones polynomial, a well known knot formula. You need it to tell a knot from its mirror image, and to tell many knots apart.

```fortran
call rm_jones_polynomial(pd, out, status, detail)
```

**Inputs:** `pd`: a PD code with 0 to 24 crossings. It can be a link.

**Result:** `out`: a Laurent polynomial in `s`, where `s` squared is `t`. For a knot all powers are even. `out` is of type `rm_laurent`.

**It fails when:** The diagram has more than 24 crossings. A number is too large, or the result has too many terms.

### homfly_polynomial

**In plain words:** Gives you the HOMFLY-PT polynomial, a formula with two letters. It holds more than the Jones and Alexander formulas. You need it for a fine test of two knots.

```fortran
call rm_homfly_polynomial(pd, out, status, detail)
```

**Inputs:** `pd`: a PD code with 0 to 20 crossings. It can be a link.

**Result:** `out`: a polynomial in `v` and `z` with exact whole coefficients. The powers of `v` run from -32 to 31, and the powers of `z` from -12 to 19. `out` is of type `rm_poly2`.

**It fails when:** The diagram has more than 20 crossings. A coefficient is too large. A power is outside the range.

### braid_index_lower_bound

**In plain words:** Tells you the least number of strands that a braid needs to make this knot. The true number is this number or more. You need it to judge how complex a knot is.

```fortran
call rm_braid_index_lower_bound(pd, value, status, detail)
```

**Inputs:** `pd`: a PD code with 0 to 20 crossings.

**Result:** `value`: a whole number, at least 1. The unknot gives 1. `value` is of type `integer`.

**It fails when:** The diagram has more than 20 crossings. The HOMFLY-PT polynomial does not fit its type.

## Tests and changes on a diagram

### is_alternating

**In plain words:** Tells you if the string goes over, under, over, under all along each loop. You need it because alternating knots have simpler rules.

```fortran
call rm_is_alternating(pd, value, status, detail)
```

**Inputs:** `pd`: a PD code (0 to 64 crossings).

**Result:** `value`: `.true.` or `.false.`. The empty diagram gives `.true.`. `value` is of type `logical`.

**It fails when:** It does not fail.

### kink_count

**In plain words:** Tells you how many small twists a diagram has. You need it to see if you can make the diagram simpler.

```fortran
call rm_kink_count(pd, value, status, detail)
```

**Inputs:** `pd`: a PD code (0 to 64 crossings).

**Result:** `value`: a whole number. `value` is of type `integer`.

**It fails when:** It does not fail.

### remove_kinks

**In plain words:** Removes all small twists from a diagram. You need it as a first step, because a diagram with fewer crossings runs faster in the other functions.

```fortran
call rm_remove_kinks(pd, out, circles, status, detail)
```

**Inputs:** `pd`: a PD code (0 to 64 crossings).

**Result:** `out`: the new diagram. `circles`: the count of plain circles that came loose and that `out` does not show. `out` is of type `rm_pd` and `circles` is of type `integer`.

**It fails when:** A smoothing in the work does not give a valid diagram.

### mirror

**In plain words:** Gives you the mirror image of a diagram. You need it to test if a knot is the same as its mirror image.

```fortran
call rm_mirror(pd, out, status, detail)
```

**Inputs:** `pd`: a PD code (0 to 64 crossings).

**Result:** `out`: a new PD code with each crossing changed from over to under. The labels stay. `out` is of type `rm_pd`.

**It fails when:** It does not fail.

### is_plus_adequate

**In plain words:** Tells you if a diagram passes the plus adequacy test. A diagram that passes it shows its crossing count in the Jones polynomial. You need it to know how good a diagram is.

```fortran
call rm_is_plus_adequate(pd, value, status, detail)
```

**Inputs:** `pd`: a PD code (0 to 64 crossings).

**Result:** `value`: `.true.` or `.false.`. `value` is of type `logical`.

**It fails when:** It does not fail.

### is_minus_adequate

**In plain words:** Tells you if a diagram passes the minus adequacy test. It is the same test with the other smoothing. You need it together with `is_plus_adequate`.

```fortran
call rm_is_minus_adequate(pd, value, status, detail)
```

**Inputs:** `pd`: a PD code (0 to 64 crossings).

**Result:** `value`: `.true.` or `.false.`. `value` is of type `logical`.

**It fails when:** It does not fail.

### all_a_state_circles

**In plain words:** Tells you how many circles you get when you smooth every crossing the A way. You need it for the adequacy tests and for the width of the bracket.

```fortran
call rm_all_a_state_circles(pd, value, status, detail)
```

**Inputs:** `pd`: a PD code (0 to 64 crossings).

**Result:** `value`: a whole number. The empty diagram gives 1. `value` is of type `integer`.

**It fails when:** It does not fail.

### all_b_state_circles

**In plain words:** Tells you how many circles you get when you smooth every crossing the B way. You need it together with `all_a_state_circles`.

```fortran
call rm_all_b_state_circles(pd, value, status, detail)
```

**Inputs:** `pd`: a PD code (0 to 64 crossings).

**Result:** `value`: a whole number. The empty diagram gives 1. `value` is of type `integer`.

**It fails when:** It does not fail.

## Fox colourings

### fox_coloring_count

**In plain words:** Tells you how many ways you can colour the edges with numbers modulo a prime so that the colour rule holds at each crossing. You need it to tell knots apart.

```fortran
call rm_fox_coloring_count(pd, p, lo, hi, status, detail)
```

**Inputs:** `pd`: a PD code (0 to 64 crossings). `p`: a prime from 2 to 65535.

**Result:** `lo` and `hi`. A whole number. It includes the colourings that use one colour only. The unknot gives `p`. The count is `hi * 2**64 + lo`. Both are `integer(c_int64_t)`. When `hi` is 0 and `lo` is not negative, the count is `lo`.

**It fails when:** `p` is not a prime below 65536. The count does not fit its type.

### fox_coloring_count_mod

**In plain words:** Tells you the same count for any modulus, not only a prime. You need it when you work modulo 4, 6 or 9.

```fortran
call rm_fox_coloring_count_mod(pd, n, lo, hi, status, detail)
```

**Inputs:** `pd`: a PD code (0 to 64 crossings). `n`: a whole number from 2 to 65535.

**Result:** `lo` and `hi`. A whole number. It includes the colourings that use one colour only. The unknot gives `n`. The count is `hi * 2**64 + lo`. Both are `integer(c_int64_t)`. When `hi` is 0 and `lo` is not negative, the count is `lo`.

**It fails when:** `n` is outside the range 2 to 65535. The count does not fit its type.

### is_fox_colorable

**In plain words:** Tells you if a diagram has a colouring with at least two different colours modulo `n`. You need it for a quick yes or no.

```fortran
call rm_is_fox_colorable(pd, n, value, status, detail)
```

**Inputs:** `pd`: a PD code (0 to 64 crossings). `n`: a whole number from 2 to 65535.

**Result:** `value`: `.true.` or `.false.`. `value` is of type `logical`.

**It fails when:** `n` is outside the range 2 to 65535.

### is_tricolorable

**In plain words:** Tells you if a diagram can be coloured with three colours and at least two different colours. You need it to prove that a knot is not the unknot.

```fortran
call rm_is_tricolorable(pd, value, status, detail)
```

**Inputs:** `pd`: a PD code (0 to 64 crossings).

**Result:** `value`: `.true.` or `.false.`. `value` is of type `logical`.

**It fails when:** It does not fail.

## Release notes

### 0.1.1

First Fortran package.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-knots/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-knots/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
