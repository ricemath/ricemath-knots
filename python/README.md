# pyrmathknots

`pyrmathknots` calculates exact knot and braid invariants in Python.
It is for engineering and scientific work with knot diagrams and braid words.
It gives the Jones, Alexander, Conway and HOMFLY-PT polynomials, the Kauffman bracket, Fox colourings and the Dehornoy order.
The input is a planar diagram (PD) code or an Artin braid word.
Every calculation uses exact integers, not floating-point numbers.

## Install

```sh
pip install pyrmathknots
```

The package supports Python 3.11 and newer (`requires-python = ">=3.11"`).
Wheels are built for these platforms:

- Linux x86_64 and aarch64
- macOS x86_64 and arm64
- Windows AMD64

A wheel has no runtime dependency. It uses only the Python standard library.

Read the [install guide](https://github.com/ricemath/ricemath-knots/blob/main/docs/python-install.md), the [wheel notes](https://github.com/ricemath/ricemath-knots/blob/main/docs/python-wheels.md) and the [notes for Python users](https://github.com/ricemath/ricemath-knots/blob/main/docs/python-notes.md).

## Example

This example closes the braid word `sigma_1^3` to a trefoil knot.

```python
import pyrmathknots as k

knot = k.braid_closure(k.BraidWord(2, (1, 1, 1)))
print("writhe:", k.writhe(knot))
print(k.jones_polynomial(knot))
print("determinant:", k.knot_determinant(knot))
```

The example prints this output:

```text
writhe: 3
LaurentPoly(low=2, coeffs=(1, 0, 0, 0, 1, 0, -1))
determinant: 3
```

The Jones polynomial uses the variable `s = t^(1/2)`.
The value `low` is the lowest exponent. Coefficient `i` multiplies `s^(low+i)`.
Thus the output means `s^2 + s^6 - s^8`.

## What you can calculate

All quantities are dimensionless. There are no physical units.

- Diagram counts: `component_count`, `writhe`, `linking_number` (zero-based component indices).
- Bracket and Jones: `kauffman_bracket`, `jones_polynomial` (at most 24 crossings).
- State circles and adequacy: `all_a_state_circles`, `all_b_state_circles`, `is_plus_adequate`, `is_minus_adequate`.
- Knot polynomials and invariants: `alexander_polynomial`, `conway_polynomial`, `knot_determinant`, `arf_invariant` (one component, at most 20 crossings).
- HOMFLY-PT: `homfly_polynomial`, `braid_index_lower_bound` (at most 20 crossings).
- Fox colourings: `fox_coloring_count`, `is_tricolorable`, `fox_coloring_count_mod`, `is_fox_colorable`.
- Braids: `braid_closure`, `exponent_sum`, `burau_matrix`.
- Braid word problem and Dehornoy order: `handle_reduce`, `is_trivial_braid`, `braids_equal`, `sigma_compare`.
- Diagram tools: `mirror`, `seifert_circle_count`, `is_alternating`, `kink_count`, `remove_kinks`.

The data types are `PdCode`, `BraidWord`, `LaurentPoly`, `Poly2` and `Ordering`.
The [Python guide](https://github.com/ricemath/ricemath-knots/blob/main/docs/python.md) gives each result type and limit.

## Errors and number types

The package has these exception classes:

| Exception | Meaning |
|---|---|
| `KnotsError` | Base class for errors from the core. |
| `InvalidInputError` | The input is not valid. It is also a `ValueError`. |
| `NoValueError` | The result or the work exceeds a capacity. It is also an `ArithmeticError`. |
| `NullPointerError` | A required C pointer is null. |
| `PanicError` | The package caught a Rust panic. |
| `UnknownError` | The error kind is unknown. |
| `LibraryNotFoundError` | The C library did not load. It is an `OSError`. |

The conversion of an input can also raise `ValueError`, `TypeError` or `OverflowError`.

Give integers as Python `int` values. The functions do not have floating-point forms.

- A PD code has at most 64 crossings, with four labels in each crossing.
- You can give a PD code as a `PdCode` or as a sequence of four-label sequences.
- You can also give a flat, one-dimensional, C-contiguous buffer of format `B`, for example `bytes`.
- A `BraidWord` has 2 to 16 strands and at most 64 letters.
- A letter is `+i` or `-i`, with `1 <= i < strands`.
- `fox_coloring_count` needs a prime `p` below 65536.
- `fox_coloring_count_mod` and `is_fox_colorable` need a modulus `n` with `2 <= n < 65536`.
- Polynomial coefficients are signed 64-bit integers. An overflow raises `NoValueError`.
- Fox colouring counts are exact integers of at most 128 bits.

The cost of the bracket and of HOMFLY-PT can grow exponentially.
The crossing limits are input limits, not time limits.

## Accuracy

Results are exact, so the tests compare them for equality and use no tolerance.
The [validation report](https://github.com/ricemath/ricemath-knots/blob/main/docs/validation-report.json) records 1,853 rows across 20 functions of the Rust core.
It has 1,531 exact matches with Python integer definitions and 322 error rows.
These counts are cases checked. They do not guarantee accuracy or coverage.

## Rust core

The package calls the Rust crate [`ricemath-knots`](https://crates.io/crates/ricemath-knots).

## Licence

`MIT OR Apache-2.0`
