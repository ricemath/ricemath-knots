# pyrmathknots

**Languages:** [Rust](https://github.com/ricemath/ricemath-knots/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-knots/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-knots/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-knots/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-knots/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-knots/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-knots/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-knots/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-knots/blob/main/docs/ada.md) | [Kotlin (under construction)](https://github.com/ricemath/ricemath-knots/blob/main/docs/pages/under-construction.md#kotlin) | [Fortran](https://github.com/ricemath/ricemath-knots/blob/main/fortran/README.md) | [COBOL](https://github.com/ricemath/ricemath-knots/blob/main/cobol/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-knots/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-knots/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-knots/blob/main/docs/excel.md) | [PHP (under construction)](https://github.com/ricemath/ricemath-knots/blob/main/docs/pages/under-construction.md#php) | [Swift (under construction)](https://github.com/ricemath/ricemath-knots/blob/main/docs/pages/under-construction.md#swift) | [Visual Basic (under construction)](https://github.com/ricemath/ricemath-knots/blob/main/docs/pages/under-construction.md#vb)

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
pip install pyrmathknots
```

The package supports Python 3.11 and newer.
It has no other Python package to install.
Wheels exist for these platforms:

- Linux x86_64 and aarch64
- macOS x86_64 and arm64
- Windows AMD64

| Platform | Package | State |
| --- | --- | --- |
| Linux, macOS and Windows with Python 3.11 or newer | wheels (abi3) | on PyPI |
| Other platforms with Rust, such as FreeBSD, riscv64 or ppc64le | source package | not on PyPI yet |
| Free-threaded Python 3.14t on Linux, macOS and Windows | wheels (not abi3) | built by the workflow, not on PyPI yet |

Use this line to load the package:

```python
import pyrmathknots as k
```

Read the [install guide](https://github.com/ricemath/ricemath-knots/blob/main/docs/python-install.md), the [wheel notes](https://github.com/ricemath/ricemath-knots/blob/main/docs/python-wheels.md) and the [notes for Python users](https://github.com/ricemath/ricemath-knots/blob/main/docs/python-notes.md).
The [Python guide](https://github.com/ricemath/ricemath-knots/blob/main/docs/python.md) gives the details of how the package works.

## Quick start

This program closes the braid word `sigma_1^3` to a trefoil knot (the simplest knot, with three crossings).
It prints three results.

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
The value `low` is the lowest power. Coefficient `i` multiplies `s^(low+i)`.
Thus the output means `s^2 + s^6 - s^8`.

This program gives a function a wrong input. The function raises an error, and the program prints its reason.

```python
import pyrmathknots as k

knot = k.braid_closure(k.BraidWord(2, (1, 1, 1)))
try:
    k.fox_coloring_count(knot, 4)
except k.InvalidInputError as error:
    print("error:", error.reason)
```

The example prints this output:

```text
error: must be a prime below 2^16
```

## Functions

All results are exact whole numbers. No value has a physical unit, so the unit of each input and result is `none`.
A PD code is a list of crossings. Each crossing is four edge labels. The functions that read a diagram take a `PdCode` or a sequence of four-label sequences.
A braid word is a `BraidWord`. A letter `+i` or `-i` tells which two neighbouring strands cross.

The Python package has no `_f32` forms. It uses exact integers only.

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

```python
alexander_polynomial(pd: PdCode | Sequence[Sequence[int]]) -> LaurentPoly
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `pd` | `PdCode` or sequence of four-label sequences | none | The diagram. Each crossing has four edge labels. | one component, 0 to 20 crossings |

**Class `PdCode`:** `crossings` is a tuple of tuples. Each inner tuple holds the four edge labels of one crossing. `signs` is a tuple with +1 or -1 for each crossing. You can leave `signs` empty: the package finds the signs from the labels.

**Result:** `LaurentPoly`, no unit: the Alexander polynomial in `t`. The unknot gives 1.

**Class `LaurentPoly`:** a polynomial that can have negative powers. `low` is the lowest power. `coeffs` is a tuple of `int` values. Coefficient `i` multiplies the variable to the power `low + i`.

**Errors:**

| Exception | Cause | What to correct |
|---|---|---|
| `InvalidInputError` (also a `ValueError`) | The diagram is a link, or has more than 20 crossings. | Give a knot (one component) with at most 20 crossings. |
| `NoValueError` (also an `ArithmeticError`) | A number is too large for its type. | Give a smaller diagram. |

**Example:**

```python
import pyrmathknots as k

trefoil = k.braid_closure(k.BraidWord(2, (1, 1, 1)))
print(k.alexander_polynomial(trefoil))
```

The example prints this output:

```text
LaurentPoly(low=-1, coeffs=(1, -1, 1))
```

**Method:** It builds the Alexander matrix, removes one row and one column, and takes the determinant exactly.

### `conway_polynomial`

**In plain words:** Gives you the Conway polynomial, the same knot formula in another letter. You need it when you want small whole numbers in front of the powers of `z`.

**Call:**

```python
conway_polynomial(pd: PdCode | Sequence[Sequence[int]]) -> LaurentPoly
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `pd` | `PdCode` or sequence of four-label sequences | none | The diagram. Each crossing has four edge labels. | one component, 0 to 20 crossings |

**Result:** `LaurentPoly`, no unit: the Conway polynomial in `z`. The unknot gives 1.

**Errors:**

| Exception | Cause | What to correct |
|---|---|---|
| `InvalidInputError` (also a `ValueError`) | The diagram is a link, or has more than 20 crossings. | Give a knot (one component) with at most 20 crossings. |
| `NoValueError` (also an `ArithmeticError`) | A number is too large for its type, or the result has too many terms. | Give a smaller diagram. |

**Example:**

```python
import pyrmathknots as k

trefoil = k.braid_closure(k.BraidWord(2, (1, 1, 1)))
print(k.conway_polynomial(trefoil))
```

The example prints this output:

```text
LaurentPoly(low=0, coeffs=(1, 0, 1))
```

**Method:** It computes the Alexander polynomial and writes it in `z`.

### `knot_determinant`

**In plain words:** Gives you one whole number of a knot. You need it as a quick test: different numbers mean different knots.

**Call:**

```python
knot_determinant(pd: PdCode | Sequence[Sequence[int]]) -> int
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `pd` | `PdCode` or sequence of four-label sequences | none | The diagram. Each crossing has four edge labels. | one component, 0 to 20 crossings |

**Result:** `int`, no unit: the determinant. The unknot gives 1.

**Errors:**

| Exception | Cause | What to correct |
|---|---|---|
| `InvalidInputError` (also a `ValueError`) | The diagram is a link, or has more than 20 crossings. | Give a knot (one component) with at most 20 crossings. |
| `NoValueError` (also an `ArithmeticError`) | The number is too large for its type. | Give a smaller diagram. |

**Example:**

```python
import pyrmathknots as k

trefoil = k.braid_closure(k.BraidWord(2, (1, 1, 1)))
print(k.knot_determinant(trefoil))
```

The example prints this output:

```text
3
```

**Method:** It takes the absolute value of the Alexander polynomial at -1.

### `arf_invariant`

**In plain words:** Tells you the Arf invariant of a knot: 0 or 1. You need it to tell apart some knots that other numbers do not separate.

**Call:**

```python
arf_invariant(pd: PdCode | Sequence[Sequence[int]]) -> int
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `pd` | `PdCode` or sequence of four-label sequences | none | The diagram. Each crossing has four edge labels. | one component, 0 to 20 crossings |

**Result:** `int`, no unit: 0 or 1.

**Errors:**

| Exception | Cause | What to correct |
|---|---|---|
| `InvalidInputError` (also a `ValueError`) | The diagram is a link, or has more than 20 crossings. | Give a knot (one component) with at most 20 crossings. |
| `NoValueError` (also an `ArithmeticError`) | A number is too large for its type. | Give a smaller diagram. |

**Example:**

```python
import pyrmathknots as k

trefoil = k.braid_closure(k.BraidWord(2, (1, 1, 1)))
print(k.arf_invariant(trefoil))
```

The example prints this output:

```text
1
```

**Method:** It reads the coefficient of `z` squared in the Conway polynomial, modulo 2.

### `braid_closure`

**In plain words:** Turns a braid into the diagram of its closed loop. You need it when you have a braid and want a knot invariant.

**Call:**

```python
braid_closure(b: BraidWord) -> PdCode
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `b` | `BraidWord` | none | The braid word. | 2 to 16 strands, 0 to 64 letters |

**Class `BraidWord`:** `strands` is the number of strands (2 to 16). `letters` is a tuple of non-zero `int` values. Letter `+i` crosses strand `i` and strand `i+1` one way. Letter `-i` crosses them the other way.

**Result:** `PdCode`, no unit: the closure of the braid. Its `crossings` field holds one tuple of four edge labels for each crossing. Its `signs` field holds the sign (+1 or -1) of each crossing, in the same order.

**Errors:**

| Exception | Cause | What to correct |
|---|---|---|
| `InvalidInputError` (also a `ValueError`) | A strand takes part in no letter, or the braid word is not valid. | Use every strand position in at least one letter. |

**Example:**

```python
import pyrmathknots as k

braid = k.BraidWord(2, (1, 1, 1))
print(k.braid_closure(braid))
```

The example prints this output:

```text
PdCode(crossings=((4, 2, 5, 1), (2, 6, 3, 5), (6, 4, 1, 3)), signs=(1, 1, 1))
```

**Method:** It joins the top of each strand to its bottom and numbers the edges.

### `exponent_sum`

**In plain words:** Tells you the number of positive letters minus the number of negative letters of a braid word. You need it as a quick check of a braid.

**Call:**

```python
exponent_sum(b: BraidWord) -> int
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `b` | `BraidWord` | none | The braid word. | 2 to 16 strands, 0 to 64 letters |

**Result:** `int`, no unit: the sum of the signs of the letters, from -64 to 64.

**Errors:**

| Exception | Cause | What to correct |
|---|---|---|
| `InvalidInputError` (also a `ValueError`) | The braid word is not valid. For example, a letter is 0 or too large, or a strand takes part in no letter. | Give 2 to 16 strands, at most 64 letters, and letters from 1 to strands minus 1 (with a sign). |

**Example:**

```python
import pyrmathknots as k

print(k.exponent_sum(k.BraidWord(3, (1, 2, -1, 1))))
```

The example prints this output:

```text
2
```

**Method:** It counts the letters by sign.

### `fox_coloring_count`

**In plain words:** Tells you how many ways you can colour the edges with numbers modulo a prime so that the colour rule holds at each crossing. You need it to tell knots apart.

**Call:**

```python
fox_coloring_count(pd: PdCode | Sequence[Sequence[int]], p: int) -> int
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `pd` | `PdCode` or sequence of four-label sequences | none | The diagram. Each crossing has four edge labels. | 0 to 64 crossings |
| `p` | `int` | none | The prime for the colours. | a prime from 2 to 65535 |

**Result:** `int`, no unit: the count of Fox colourings modulo `p`. It includes the colourings with one colour. The unknot gives `p`.

**Errors:**

| Exception | Cause | What to correct |
|---|---|---|
| `InvalidInputError` (also a `ValueError`) | `p` is not a prime below 65536, or `pd` is not valid. | Give a prime `p` from 2 to 65535. |
| `NoValueError` (also an `ArithmeticError`) | The count does not fit its type. | Give a smaller diagram. |

**Example:**

```python
import pyrmathknots as k

trefoil = k.braid_closure(k.BraidWord(2, (1, 1, 1)))
print(k.fox_coloring_count(trefoil, 3))
```

The example prints this output:

```text
9
```

**Method:** It solves the colour rule as a set of linear equations modulo `p`.

### `is_tricolorable`

**In plain words:** Tells you if a diagram can be coloured with three colours and at least two different colours. You need it to prove that a knot is not the unknot.

**Call:**

```python
is_tricolorable(pd: PdCode | Sequence[Sequence[int]]) -> bool
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `pd` | `PdCode` or sequence of four-label sequences | none | The diagram. Each crossing has four edge labels. | 0 to 64 crossings |

**Result:** `bool`: `True` when a colouring modulo 3 uses at least two colours.

**Errors:**

| Exception | Cause | What to correct |
|---|---|---|
| `InvalidInputError` (also a `ValueError`) | `pd` is not a valid PD code. For example, a label is outside 1 to 2n, or there are more than 64 crossings. | Check the labels of the PD code. |

**Example:**

```python
import pyrmathknots as k

trefoil = k.braid_closure(k.BraidWord(2, (1, 1, 1)))
print(k.is_tricolorable(trefoil))
```

The example prints this output:

```text
True
```

**Method:** It checks for a colouring modulo 3 that is not constant.

### `fox_coloring_count_mod`

**In plain words:** Tells you the same count for any modulus, not only a prime. You need it when you work modulo 4, 6 or 9.

**Call:**

```python
fox_coloring_count_mod(pd: PdCode | Sequence[Sequence[int]], n: int) -> int
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `pd` | `PdCode` or sequence of four-label sequences | none | The diagram. Each crossing has four edge labels. | 0 to 64 crossings |
| `n` | `int` | none | The modulus. | 2 to 65535 |

**Result:** `int`, no unit: the count of Fox colourings modulo `n`. It includes the colourings with one colour. The unknot gives `n`.

**Errors:**

| Exception | Cause | What to correct |
|---|---|---|
| `InvalidInputError` (also a `ValueError`) | `n` is outside 2 to 65535, or `pd` is not valid. | Give `n` from 2 to 65535. |
| `NoValueError` (also an `ArithmeticError`) | The count does not fit its type. | Give a smaller diagram. |

**Example:**

```python
import pyrmathknots as k

trefoil = k.braid_closure(k.BraidWord(2, (1, 1, 1)))
print(k.fox_coloring_count_mod(trefoil, 6))
```

The example prints this output:

```text
18
```

**Method:** It reduces the equations for each prime power of `n` and combines the results.

### `is_fox_colorable`

**In plain words:** Tells you if a diagram has a colouring with at least two different colours modulo `n`. You need it for a quick yes or no.

**Call:**

```python
is_fox_colorable(pd: PdCode | Sequence[Sequence[int]], n: int) -> bool
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `pd` | `PdCode` or sequence of four-label sequences | none | The diagram. Each crossing has four edge labels. | 0 to 64 crossings |
| `n` | `int` | none | The modulus. | 2 to 65535 |

**Result:** `bool`: `True` when a colouring modulo `n` uses more than one colour.

**Errors:**

| Exception | Cause | What to correct |
|---|---|---|
| `InvalidInputError` (also a `ValueError`) | `n` is outside 2 to 65535, or `pd` is not valid. | Give `n` from 2 to 65535. |

**Example:**

```python
import pyrmathknots as k

trefoil = k.braid_closure(k.BraidWord(2, (1, 1, 1)))
print(k.is_fox_colorable(trefoil, 5))
```

The example prints this output:

```text
False
```

**Method:** It compares the number of colourings with the number of one-colour ones.

### `handle_reduce`

**In plain words:** Makes a braid word shorter without a change of the braid. You need it when you want a simpler word.

**Call:**

```python
handle_reduce(b: BraidWord) -> BraidWord
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `b` | `BraidWord` | none | The braid word. | 2 to 16 strands, 0 to 64 letters |

**Result:** `BraidWord`: a reduced word with the same number of strands.

**Errors:**

| Exception | Cause | What to correct |
|---|---|---|
| `InvalidInputError` (also a `ValueError`) | The braid word is not valid. For example, a letter is 0 or too large, or a strand takes part in no letter. | Give 2 to 16 strands, at most 64 letters, and letters from 1 to strands minus 1 (with a sign). |
| `NoValueError` (also an `ArithmeticError`) | The work needs more than 4096 letters. | Give a shorter braid word. |
| `NoValueError` (also an `ArithmeticError`) | The result has more than 64 letters. | Give a smaller diagram. |

**Example:**

```python
import pyrmathknots as k

print(k.handle_reduce(k.BraidWord(2, (1, 1, -1))))
```

The example prints this output:

```text
BraidWord(strands=2, letters=(1,))
```

**Method:** It uses Dehornoy handle reduction: it removes handles one at a time.

### `is_trivial_braid`

**In plain words:** Tells you if a braid does nothing, so that it is the same as no crossings at all. You need it to test a long word.

**Call:**

```python
is_trivial_braid(b: BraidWord) -> bool
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `b` | `BraidWord` | none | The braid word. | 2 to 16 strands, 0 to 64 letters |

**Result:** `bool`: `True` when the braid is the identity.

**Errors:**

| Exception | Cause | What to correct |
|---|---|---|
| `InvalidInputError` (also a `ValueError`) | The braid word is not valid. For example, a letter is 0 or too large, or a strand takes part in no letter. | Give 2 to 16 strands, at most 64 letters, and letters from 1 to strands minus 1 (with a sign). |
| `NoValueError` (also an `ArithmeticError`) | The work needs more than 4096 letters. | Give a shorter braid word. |

**Example:**

```python
import pyrmathknots as k

print(k.is_trivial_braid(k.BraidWord(2, (1, -1))))
```

The example prints this output:

```text
True
```

**Method:** It reduces the word by handle reduction and tests whether no letters stay.

### `braids_equal`

**In plain words:** Tells you if two braid words give the same braid, even when they look different. You need it to compare two words.

**Call:**

```python
braids_equal(a: BraidWord, b: BraidWord) -> bool
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `a` | `BraidWord` | none | The first braid word. | 2 to 16 strands, 0 to 64 letters |
| `b` | `BraidWord` | none | The second braid word. | same strand count as `a` |

**Result:** `bool`: `True` when both words give the same braid.

**Errors:**

| Exception | Cause | What to correct |
|---|---|---|
| `InvalidInputError` (also a `ValueError`) | The two braid words have different numbers of strands. | Give two words with the same number of strands. |
| `NoValueError` (also an `ArithmeticError`) | The work needs more than 4096 letters. | Give a shorter braid word. |

**Example:**

```python
import pyrmathknots as k

a = k.BraidWord(3, (1, 2, 1))
b = k.BraidWord(3, (2, 1, 2))
print(k.braids_equal(a, b))
```

The example prints this output:

```text
True
```

**Method:** It reduces the word of `a` inverse followed by `b`, and tests whether the result is the identity.

### `sigma_compare`

**In plain words:** Tells you which of two braids is smaller in the Dehornoy order. You need it to sort braids.

**Call:**

```python
sigma_compare(a: BraidWord, b: BraidWord) -> Ordering
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `a` | `BraidWord` | none | The first braid word. | 2 to 16 strands, 0 to 64 letters |
| `b` | `BraidWord` | none | The second braid word. | same strand count as `a` |

**Class `Ordering`:** an `IntEnum` with the members `LESS` (-1), `EQUAL` (0) and `GREATER` (1).

**Result:** `Ordering`: `Ordering.LESS` (-1), `Ordering.EQUAL` (0) or `Ordering.GREATER` (1). `Ordering` is an `IntEnum`.

**Errors:**

| Exception | Cause | What to correct |
|---|---|---|
| `InvalidInputError` (also a `ValueError`) | The two braid words have different numbers of strands. | Give two words with the same number of strands. |
| `NoValueError` (also an `ArithmeticError`) | The work needs more than 4096 letters. | Give a shorter braid word. |

**Example:**

```python
import pyrmathknots as k

a = k.BraidWord(3, (1, 2))
b = k.BraidWord(3, (2, 1))
print(k.sigma_compare(a, b))
```

The example prints this output:

```text
-1
```

**Method:** It reduces `a` inverse followed by `b` and reads the sign of the first letter of the result.

### `burau_matrix`

**In plain words:** Gives you the Burau matrix of a braid: a table of polynomials that describes the braid. You need it for algebra work on braids.

**Call:**

```python
burau_matrix(b: BraidWord, out: list[LaurentPoly]) -> int
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `b` | `BraidWord` | none | The braid word. | 2 to 16 strands, 0 to 64 letters |
| `out` | `list[LaurentPoly]` | none | A list that the function fills in place, row by row. | at least strands times strands items |

**Result:** `int`, no unit: the count of entries written. The matrix is in `out`, row by row. The entries are `LaurentPoly` values.

**Errors:**

| Exception | Cause | What to correct |
|---|---|---|
| `InvalidInputError` (also a `ValueError`) | `out` has fewer than strands times strands items, or the braid word is not valid. | Give a longer list. |
| `NoValueError` (also an `ArithmeticError`) | A coefficient or a polynomial is too large for its type. | Give a smaller diagram. |

**Example:**

```python
import pyrmathknots as k

braid = k.BraidWord(2, (1,))
out = [k.LaurentPoly(0, (0,))] * 4
count = k.burau_matrix(braid, out)
print(count)
print(out)
```

The example prints this output:

```text
4
[LaurentPoly(low=0, coeffs=(1, -1)), LaurentPoly(low=1, coeffs=(1,)), LaurentPoly(low=0, coeffs=(1,)), LaurentPoly(low=0, coeffs=())]
```

**Method:** It multiplies one small matrix for each letter.

### `component_count`

**In plain words:** Tells you how many separate loops the diagram has. You need it to know if you have a knot (one loop) or a link (more loops).

**Call:**

```python
component_count(pd: PdCode | Sequence[Sequence[int]]) -> int
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `pd` | `PdCode` or sequence of four-label sequences | none | The diagram. Each crossing has four edge labels. | 0 to 64 crossings |

**Result:** `int`, no unit: the number of loops. The empty diagram gives 1.

**Errors:**

| Exception | Cause | What to correct |
|---|---|---|
| `InvalidInputError` (also a `ValueError`) | `pd` is not a valid PD code. For example, a label is outside 1 to 2n, or there are more than 64 crossings. | Check the labels of the PD code. |

**Example:**

```python
import pyrmathknots as k

hopf = k.braid_closure(k.BraidWord(2, (1, 1)))
print(k.component_count(hopf))
```

The example prints this output:

```text
2
```

**Method:** It follows each loop from edge to edge and counts the loops.

### `writhe`

**In plain words:** Tells you the sum of the signs of all crossings. It shows how much the diagram twists. You need it to turn a bracket into a Jones polynomial.

**Call:**

```python
writhe(pd: PdCode | Sequence[Sequence[int]]) -> int
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `pd` | `PdCode` or sequence of four-label sequences | none | The diagram. Each crossing has four edge labels. | 0 to 64 crossings |

**Result:** `int`, no unit: the sum of the signs of the crossings.

**Errors:**

| Exception | Cause | What to correct |
|---|---|---|
| `InvalidInputError` (also a `ValueError`) | `pd` is not a valid PD code. For example, a label is outside 1 to 2n, or there are more than 64 crossings. | Check the labels of the PD code. |

**Example:**

```python
import pyrmathknots as k

trefoil = k.braid_closure(k.BraidWord(2, (1, 1, 1)))
print(k.writhe(trefoil))
```

The example prints this output:

```text
3
```

**Method:** It adds the sign of each crossing.

### `linking_number`

**In plain words:** Tells you how many times two loops of a link wind around each other. You need it when a link has two or more loops.

**Call:**

```python
linking_number(pd: PdCode | Sequence[Sequence[int]], i: int, j: int) -> int
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `pd` | `PdCode` or sequence of four-label sequences | none | The diagram. Each crossing has four edge labels. | 0 to 64 crossings |
| `i` | `int` | none | The number of the first loop, counted from 0. | below the loop count |
| `j` | `int` | none | The number of the second loop, counted from 0. | below the loop count, and not equal to `i` |

**Result:** `int`, no unit: half the sum of the signs of the crossings between loop `i` and loop `j`.

**Errors:**

| Exception | Cause | What to correct |
|---|---|---|
| `InvalidInputError` (also a `ValueError`) | `i` or `j` is not below the loop count, or `j` equals `i`, or `pd` is not valid. | Give two different loop numbers below `component_count`. |

**Example:**

```python
import pyrmathknots as k

hopf = k.braid_closure(k.BraidWord(2, (1, 1)))
print(k.linking_number(hopf, 0, 1))
```

The example prints this output:

```text
1
```

**Method:** It adds the signs of the crossings that join loop `i` and loop `j`, and halves the sum.

### `kauffman_bracket`

**In plain words:** Gives you the Kauffman bracket, a raw formula that you make from the diagram. You need it as the first step of the Jones polynomial.

**Call:**

```python
kauffman_bracket(pd: PdCode | Sequence[Sequence[int]]) -> LaurentPoly
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `pd` | `PdCode` or sequence of four-label sequences | none | The diagram. Each crossing has four edge labels. | 0 to 24 crossings; a link is allowed |

**Result:** `LaurentPoly`, no unit: the bracket in `A`. The unknot gives 1.

**Errors:**

| Exception | Cause | What to correct |
|---|---|---|
| `InvalidInputError` (also a `ValueError`) | `pd` has more than 24 crossings, or is not valid. | Give at most 24 crossings. |
| `NoValueError` (also an `ArithmeticError`) | A number is too large, or the result has too many terms. | Give a smaller diagram. |

**Example:**

```python
import pyrmathknots as k

trefoil = k.braid_closure(k.BraidWord(2, (1, 1, 1)))
print(k.kauffman_bracket(trefoil))
```

The example prints this output:

```text
LaurentPoly(low=-7, coeffs=(1, 0, 0, 0, -1, 0, 0, 0, 0, 0, 0, 0, -1))
```

**Method:** It sums over all smoothings of all crossings. That is 2 to the power of the crossing count states.

### `jones_polynomial`

**In plain words:** Gives you the Jones polynomial, a well known knot formula. You need it to tell a knot from its mirror image, and to tell many knots apart.

**Call:**

```python
jones_polynomial(pd: PdCode | Sequence[Sequence[int]]) -> LaurentPoly
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `pd` | `PdCode` or sequence of four-label sequences | none | The diagram. Each crossing has four edge labels. | 0 to 24 crossings; a link is allowed |

**Result:** `LaurentPoly`, no unit: the Jones polynomial in `s`, where `s` squared is `t`. Coefficient `i` multiplies `s^(low+i)`.

**Errors:**

| Exception | Cause | What to correct |
|---|---|---|
| `InvalidInputError` (also a `ValueError`) | `pd` has more than 24 crossings, or is not valid. | Give at most 24 crossings. |
| `NoValueError` (also an `ArithmeticError`) | A number is too large, or the result has too many terms. | Give a smaller diagram. |

**Example:**

```python
import pyrmathknots as k

figure8 = k.braid_closure(k.BraidWord(3, (1, -2, 1, -2)))
print(k.jones_polynomial(figure8))
```

The example prints this output:

```text
LaurentPoly(low=-4, coeffs=(1, 0, -1, 0, 1, 0, -1, 0, 1))
```

**Method:** It computes the bracket and multiplies it by a factor that uses the writhe.

### `all_a_state_circles`

**In plain words:** Tells you how many circles you get when you smooth every crossing the A way. You need it for the adequacy tests and for the width of the bracket.

**Call:**

```python
all_a_state_circles(pd: PdCode | Sequence[Sequence[int]]) -> int
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `pd` | `PdCode` or sequence of four-label sequences | none | The diagram. Each crossing has four edge labels. | 0 to 64 crossings |

**Result:** `int`, no unit: the number of circles. The empty diagram gives 1.

**Errors:**

| Exception | Cause | What to correct |
|---|---|---|
| `InvalidInputError` (also a `ValueError`) | `pd` is not a valid PD code. For example, a label is outside 1 to 2n, or there are more than 64 crossings. | Check the labels of the PD code. |

**Example:**

```python
import pyrmathknots as k

trefoil = k.braid_closure(k.BraidWord(2, (1, 1, 1)))
print(k.all_a_state_circles(trefoil))
```

The example prints this output:

```text
2
```

**Method:** It joins the edges of each smoothing and counts the groups.

### `all_b_state_circles`

**In plain words:** Tells you how many circles you get when you smooth every crossing the B way. You need it together with `all_a_state_circles`.

**Call:**

```python
all_b_state_circles(pd: PdCode | Sequence[Sequence[int]]) -> int
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `pd` | `PdCode` or sequence of four-label sequences | none | The diagram. Each crossing has four edge labels. | 0 to 64 crossings |

**Result:** `int`, no unit: the number of circles. The empty diagram gives 1.

**Errors:**

| Exception | Cause | What to correct |
|---|---|---|
| `InvalidInputError` (also a `ValueError`) | `pd` is not a valid PD code. For example, a label is outside 1 to 2n, or there are more than 64 crossings. | Check the labels of the PD code. |

**Example:**

```python
import pyrmathknots as k

trefoil = k.braid_closure(k.BraidWord(2, (1, 1, 1)))
print(k.all_b_state_circles(trefoil))
```

The example prints this output:

```text
3
```

**Method:** It joins the edges of each smoothing and counts the groups.

### `is_plus_adequate`

**In plain words:** Tells you if a diagram passes the plus adequacy test. A diagram that passes it shows its crossing count in the Jones polynomial. You need it to know how good a diagram is.

**Call:**

```python
is_plus_adequate(pd: PdCode | Sequence[Sequence[int]]) -> bool
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `pd` | `PdCode` or sequence of four-label sequences | none | The diagram. Each crossing has four edge labels. | 0 to 64 crossings |

**Result:** `bool`.

**Errors:**

| Exception | Cause | What to correct |
|---|---|---|
| `InvalidInputError` (also a `ValueError`) | `pd` is not a valid PD code. For example, a label is outside 1 to 2n, or there are more than 64 crossings. | Check the labels of the PD code. |

**Example:**

```python
import pyrmathknots as k

figure8 = k.braid_closure(k.BraidWord(3, (1, -2, 1, -2)))
print(k.is_plus_adequate(figure8))
```

The example prints this output:

```text
True
```

**Method:** It smooths each crossing the A way, and tests that the two arcs at each crossing lie on different circles.

### `is_minus_adequate`

**In plain words:** Tells you if a diagram passes the minus adequacy test. It is the same test with the other smoothing. You need it together with `is_plus_adequate`.

**Call:**

```python
is_minus_adequate(pd: PdCode | Sequence[Sequence[int]]) -> bool
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `pd` | `PdCode` or sequence of four-label sequences | none | The diagram. Each crossing has four edge labels. | 0 to 64 crossings |

**Result:** `bool`.

**Errors:**

| Exception | Cause | What to correct |
|---|---|---|
| `InvalidInputError` (also a `ValueError`) | `pd` is not a valid PD code. For example, a label is outside 1 to 2n, or there are more than 64 crossings. | Check the labels of the PD code. |

**Example:**

```python
import pyrmathknots as k

figure8 = k.braid_closure(k.BraidWord(3, (1, -2, 1, -2)))
print(k.is_minus_adequate(figure8))
```

The example prints this output:

```text
True
```

**Method:** It smooths each crossing the B way, and tests that the two arcs at each crossing lie on different circles.

### `homfly_polynomial`

**In plain words:** Gives you the HOMFLY-PT polynomial, a formula with two letters. It holds more than the Jones and Alexander formulas. You need it for a fine test of two knots.

**Call:**

```python
homfly_polynomial(pd: PdCode | Sequence[Sequence[int]]) -> Poly2
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `pd` | `PdCode` or sequence of four-label sequences | none | The diagram. Each crossing has four edge labels. | 0 to 20 crossings; a link is allowed |

**Result:** `Poly2`, no unit: the HOMFLY-PT polynomial in `v` and `z`. The powers of `v` run from -32 to 31, and the powers of `z` from -12 to 19.

**Class `Poly2`:** a polynomial in two variables. `coeffs` is a tuple of tuples of `int` values. The result of `homfly_polynomial` uses `v` for the first index and `z` for the second index.

**Errors:**

| Exception | Cause | What to correct |
|---|---|---|
| `InvalidInputError` (also a `ValueError`) | `pd` has more than 20 crossings, or is not valid. | Give at most 20 crossings. |
| `NoValueError` (also an `ArithmeticError`) | A coefficient is too large, or a power is outside the range. | Give a smaller diagram. |

**Example:**

```python
import pyrmathknots as k

trefoil = k.braid_closure(k.BraidWord(2, (1, 1, 1)))
print(k.homfly_polynomial(trefoil))
```

The example prints this output:

```text
Poly2(coeffs=((0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0), (0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0), (0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0), (0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0), (0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0), (0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0), (0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0), (0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0), (0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0), (0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0), (0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0), (0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0), (0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0), (0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0), (0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0), (0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0), (0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0), (0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0), (0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0), (0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0), (0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0), (0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0), (0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0), (0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0), (0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0), (0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0), (0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0), (0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0), (0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0), (0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0), (0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0), (0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0), (0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0), (0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0), (0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 2, 0, 1, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0), (0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0), (0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, -1, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0), (0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0), (0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0), (0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0), (0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0), (0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0), (0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0), (0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0), (0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0), (0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0), (0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0), (0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0), (0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0), (0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0), (0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0), (0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0), (0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0), (0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0), (0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0), (0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0), (0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0), (0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0), (0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0), (0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0), (0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0), (0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0), (0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0), (0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0)))
```

**Method:** It uses the skein rule: it changes a crossing and smooths it, step by step.

### `braid_index_lower_bound`

**In plain words:** Tells you the least number of strands that a braid needs to make this knot. The true number is this number or more. You need it to judge how complex a knot is.

**Call:**

```python
braid_index_lower_bound(pd: PdCode | Sequence[Sequence[int]]) -> int
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `pd` | `PdCode` or sequence of four-label sequences | none | The diagram. Each crossing has four edge labels. | 0 to 20 crossings |

**Result:** `int`, no unit: a lower bound of the braid index, at least 1. The unknot gives 1.

**Errors:**

| Exception | Cause | What to correct |
|---|---|---|
| `InvalidInputError` (also a `ValueError`) | `pd` has more than 20 crossings, or is not valid. | Give at most 20 crossings. |
| `NoValueError` (also an `ArithmeticError`) | The HOMFLY-PT polynomial does not fit its type. | Give a smaller diagram. |

**Example:**

```python
import pyrmathknots as k

trefoil = k.braid_closure(k.BraidWord(2, (1, 1, 1)))
print(k.braid_index_lower_bound(trefoil))
```

The example prints this output:

```text
2
```

**Method:** It takes the width of the `v` powers of the HOMFLY-PT polynomial, halves it and adds 1.

### `mirror`

**In plain words:** Gives you the mirror image of a diagram. You need it to test if a knot is the same as its mirror image.

**Call:**

```python
mirror(pd: PdCode | Sequence[Sequence[int]]) -> PdCode
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `pd` | `PdCode` or sequence of four-label sequences | none | The diagram. Each crossing has four edge labels. | 0 to 64 crossings |

**Result:** `PdCode`: a new diagram with each crossing changed from over to under. The labels stay.

**Errors:**

| Exception | Cause | What to correct |
|---|---|---|
| `InvalidInputError` (also a `ValueError`) | `pd` is not a valid PD code. For example, a label is outside 1 to 2n, or there are more than 64 crossings. | Check the labels of the PD code. |

**Example:**

```python
import pyrmathknots as k

trefoil = k.braid_closure(k.BraidWord(2, (1, 1, 1)))
print(k.mirror(trefoil).signs)
```

The example prints this output:

```text
(-1, -1, -1)
```

**Method:** It swaps the over and under strand at each crossing.

### `seifert_circle_count`

**In plain words:** Tells you how many circles you get when you smooth every crossing along the direction of the string. You need it for questions about the genus and the braid index.

**Call:**

```python
seifert_circle_count(pd: PdCode | Sequence[Sequence[int]]) -> int
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `pd` | `PdCode` or sequence of four-label sequences | none | The diagram. Each crossing has four edge labels. | 0 to 64 crossings |

**Result:** `int`, no unit: the number of circles. The empty diagram gives 1.

**Errors:**

| Exception | Cause | What to correct |
|---|---|---|
| `InvalidInputError` (also a `ValueError`) | `pd` is not a valid PD code. For example, a label is outside 1 to 2n, or there are more than 64 crossings. | Check the labels of the PD code. |

**Example:**

```python
import pyrmathknots as k

trefoil = k.braid_closure(k.BraidWord(2, (1, 1, 1)))
print(k.seifert_circle_count(trefoil))
```

The example prints this output:

```text
2
```

**Method:** It joins the edges that meet at each smoothed crossing and counts the groups.

### `is_alternating`

**In plain words:** Tells you if the string goes over, under, over, under all along each loop. You need it because alternating knots have simpler rules.

**Call:**

```python
is_alternating(pd: PdCode | Sequence[Sequence[int]]) -> bool
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `pd` | `PdCode` or sequence of four-label sequences | none | The diagram. Each crossing has four edge labels. | 0 to 64 crossings |

**Result:** `bool`: `True` or `False`. The empty diagram gives `True`.

**Errors:**

| Exception | Cause | What to correct |
|---|---|---|
| `InvalidInputError` (also a `ValueError`) | `pd` is not a valid PD code. For example, a label is outside 1 to 2n, or there are more than 64 crossings. | Check the labels of the PD code. |

**Example:**

```python
import pyrmathknots as k

figure8 = k.braid_closure(k.BraidWord(3, (1, -2, 1, -2)))
print(k.is_alternating(figure8))
```

The example prints this output:

```text
True
```

**Method:** It follows each loop and checks that each crossing swaps over and under.

### `kink_count`

**In plain words:** Tells you how many small twists a diagram has. You need it to see if you can make the diagram simpler.

**Call:**

```python
kink_count(pd: PdCode | Sequence[Sequence[int]]) -> int
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `pd` | `PdCode` or sequence of four-label sequences | none | The diagram. Each crossing has four edge labels. | 0 to 64 crossings |

**Result:** `int`, no unit: the number of kinks.

**Errors:**

| Exception | Cause | What to correct |
|---|---|---|
| `InvalidInputError` (also a `ValueError`) | `pd` is not a valid PD code. For example, a label is outside 1 to 2n, or there are more than 64 crossings. | Check the labels of the PD code. |

**Example:**

```python
import pyrmathknots as k

twisted = k.braid_closure(k.BraidWord(2, (1,)))
print(k.kink_count(twisted))
```

The example prints this output:

```text
1
```

**Method:** It looks for a crossing whose two edges join each other.

### `remove_kinks`

**In plain words:** Removes all small twists from a diagram. You need it as a first step, because a diagram with fewer crossings runs faster in the other functions.

**Call:**

```python
remove_kinks(pd: PdCode | Sequence[Sequence[int]]) -> tuple[PdCode, int]
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `pd` | `PdCode` or sequence of four-label sequences | none | The diagram. Each crossing has four edge labels. | 0 to 64 crossings |

**Result:** `tuple[PdCode, int]`: the new diagram and the count of kinks that the function removed.

**Errors:**

| Exception | Cause | What to correct |
|---|---|---|
| `InvalidInputError` (also a `ValueError`) | `pd` is not a valid PD code. For example, a label is outside 1 to 2n, or there are more than 64 crossings. | Check the labels of the PD code. |
| `InvalidInputError` (also a `ValueError`) | A smoothing in the work does not give a valid diagram. | Check the PD code. |

**Example:**

```python
import pyrmathknots as k

twisted = k.braid_closure(k.BraidWord(2, (1,)))
diagram, removed = k.remove_kinks(twisted)
print(removed)
print(diagram)
```

The example prints this output:

```text
0
PdCode(crossings=(), signs=())
```

**Method:** It smooths the crossing of each kink, one at a time, until none is left.

## Errors

Every error that the package raises is a subclass of `KnotsError`, except `LibraryNotFoundError`.

| Exception | Built-in base class | Meaning |
|---|---|---|
| `KnotsError` | `Exception` | Base class for errors from the calculation. |
| `InvalidInputError` | `ValueError` | The input is not valid. |
| `NoValueError` | `ArithmeticError` | The result or the work is too large. |
| `NullPointerError` | `Exception` | A required value is missing. |
| `PanicError` | `Exception` | The calculation stopped on an internal fault. |
| `UnknownError` | `Exception` | The error kind is unknown. |
| `LibraryNotFoundError` | `OSError` | The package could not load its calculation library. |

A `KnotsError` has these attributes:

- `kind_name`: the name of the error kind, for example `invalid_input`.
- `name`: the name of the input that caused the error, for example `p`.
- `reason`: a sentence that tells what is wrong.
- `position`: the zero-based number of the argument, or `None`.
- `status` and `kind`: the numeric codes of the error.

A conversion of an input can also raise `ValueError`, `TypeError` or `OverflowError`.

```python
import pyrmathknots as k

knot = k.braid_closure(k.BraidWord(2, (1, 1, 1)))
try:
    k.fox_coloring_count(knot, 4)
except k.InvalidInputError as error:
    print(isinstance(error, ValueError))
    print(error.kind_name, error.name, error.position)
    print(error.reason)
except k.KnotsError as error:
    print("other error:", error.kind_name)
```

The example prints this output:

```text
True
invalid_input p 1
must be a prime below 2^16
```

The [Python guide](https://github.com/ricemath/ricemath-knots/blob/main/docs/python.md) explains how the package loads its library and how it builds the errors.

## Number types

Give integers as Python `int` values. The functions have no floating-point forms.

- A PD code has at most 64 crossings, with four labels in each crossing.
- You can give a PD code as a `PdCode` or as a sequence of four-label sequences.
- You can also give a flat, one-dimensional buffer of bytes (format `B`), for example `bytes`.
- A `BraidWord` has 2 to 16 strands and at most 64 letters.
- A letter is `+i` or `-i`, with `1 <= i < strands`.
- `fox_coloring_count` needs a prime `p` below 65536.
- `fox_coloring_count_mod` and `is_fox_colorable` need a modulus `n` with `2 <= n < 65536`.
- Polynomial coefficients are signed 64-bit integers. An overflow raises `NoValueError`.
- Fox colouring counts are exact integers of at most 128 bits.

The time of the bracket and of HOMFLY-PT can grow very fast with the crossing count.
The crossing limits are limits on the input, not limits on the time.

## Accuracy

Every result is an exact integer, so the tests compare results for equality. They use no tolerance.
The largest error is zero in every case that was compared.
The [validation report](https://github.com/ricemath/ricemath-knots/blob/main/docs/validation-report.json) has an entry for each documented function that has reference rows.
For each function it counts the cases where the result equals an independent calculation with Python integers, and the cases where the function must give an error.
These counts are the cases that were checked. They do not prove that every input is correct.

## Release notes

Newest first. The [full change log](https://github.com/ricemath/ricemath-knots/blob/main/CHANGELOG.md) has the rest.

- **0.1.2 (2026-12-14):** new pages. Each function has a section in plain words with its inputs, its result, its errors and an example. No change to the functions or their results.
- **0.1.1 (2026-12-11):** the first release of `pyrmathknots` on PyPI. It has all 31 functions of this page, the classes `PdCode`, `BraidWord`, `LaurentPoly`, `Poly2` and `Ordering`, the exception classes, and type hints (`py.typed`).
- **0.1.0 (2026-12-08, Rust crate only):** the first release of the Rust library that the package uses. It has no Python package.

## Help

If something is wrong or unclear, open an issue on the [issues page](https://github.com/ricemath/ricemath-knots/issues).

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-knots/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-knots/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
