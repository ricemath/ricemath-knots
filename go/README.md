# knots, for Go

**Languages:** [Rust](https://github.com/ricemath/ricemath-knots/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-knots/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-knots/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-knots/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-knots/blob/main/docs/c-api.md) | [R (under construction)](https://github.com/ricemath/ricemath-knots/blob/main/docs/pages/under-construction.md#r) | [Perl](https://github.com/ricemath/ricemath-knots/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-knots/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-knots/blob/main/docs/ada.md) | [Kotlin (under construction)](https://github.com/ricemath/ricemath-knots/blob/main/docs/pages/under-construction.md#kotlin) | [Fortran](https://github.com/ricemath/ricemath-knots/blob/main/fortran/README.md) | [COBOL](https://github.com/ricemath/ricemath-knots/blob/main/cobol/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-knots/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-knots/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-knots/blob/main/docs/excel.md) | [PHP (under construction)](https://github.com/ricemath/ricemath-knots/blob/main/docs/pages/under-construction.md#php) | [Swift (under construction)](https://github.com/ricemath/ricemath-knots/blob/main/docs/pages/under-construction.md#swift) | [Visual Basic (under construction)](https://github.com/ricemath/ricemath-knots/blob/main/docs/pages/under-construction.md#vb)

## In plain words
This library tells you facts about [knots](https://en.wikipedia.org/wiki/Knot_theory) and [braids](https://en.wikipedia.org/wiki/Braid_group). You give it a flat drawing of a knot as a list of crossings, and it gives back exact whole numbers and [polynomials](https://en.wikipedia.org/wiki/Polynomial) that tell one knot from another.

**What you can do with it:**

- Count the separate loops of a drawing and its twist: [ComponentCount](#componentcount), [Writhe](#writhe) and [LinkingNumber](#linkingnumber).
- Turn a braid into the drawing of its closed loop with [BraidClosure](#braidclosure), then ask the questions below about it.
- Tell two knots apart with a knot [invariant](https://en.wikipedia.org/wiki/Knot_invariant): [AlexanderPolynomial](#alexanderpolynomial), [JonesPolynomial](#jonespolynomial), [HomflyPolynomial](#homflypolynomial) or [KnotDeterminant](#knotdeterminant).
- Prove that a loop is really knotted, with the colouring tests [IsTricolorable](#istricolorable) and [FoxColoringCount](#foxcoloringcount).
- Check if two <abbr title="A list of numbers. Each number says which two neighbouring strands cross, and in which way.">braid words</abbr> give the same braid, and sort braids: [BraidsEqual](#braidsequal), [HandleReduce](#handlereduce) and [SigmaCompare](#sigmacompare).
- Make a drawing simpler or flip it: [RemoveKinks](#removekinks) and [Mirror](#mirror).
- Find the least number of strands that a braid for the knot needs: [BraidIndexLowerBound](#braidindexlowerbound).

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

- `Writhe`: 3.
- `KnotDeterminant`: 3.
- `AlexanderPolynomial`: `t^-1 - 1 + t`, stored as the coefficients 1, -1, 1.

The plain loop (the unknot) has Alexander polynomial 1. So this loop is knotted.

## Install

Install version 0.1.2 with `go get ricemath.com/knots@v0.1.2`. To build it from a checkout of the repository instead:

```sh
git clone https://github.com/ricemath/ricemath-knots
cd ricemath-knots/go
go build ./...
go test ./...
```

To use the package in your own module, point your `go.mod` at the checkout. Use the path of your own checkout:

```sh
go mod edit -require=ricemath.com/knots@v0.0.0 -replace=ricemath.com/knots=/path/to/ricemath-knots/go
```

- **Go version:** 1.24 or later.
- **Platforms:** the package is pure Go. It needs no cgo and no other module. The repository builds it for linux/amd64, linux/arm64, darwin/arm64, windows/amd64, js/wasm and linux/s390x.
- **Import line:** `import knots "ricemath.com/knots"`

## Quick start

This program gets a result. It computes the Alexander polynomial (a formula that is the same for the same knot) of the unknot (the plain loop):

```go
package main

import (
	"fmt"

	knots "ricemath.com/knots"
)

func main() {
	// First successful alexander_polynomial row in exact.tsv: unknot.
	pd := knots.PdCodeUnknot()
	poly, err := knots.AlexanderPolynomial(&pd)
	if err != nil {
		panic(err)
	}
	low, _ := poly.LowExponent()
	fmt.Printf("Alexander (t): low=%d coeffs=%v\n", low, poly.Coefficients())
	// Output:
	// Alexander (t): low=0 coeffs=[1]
}
```

```text
Alexander (t): low=0 coeffs=[1]
```

This program shows an error. It asks for the linking number of loop 0 and loop 0. A loop cannot link with itself, so the call fails:

```go
package main

import (
	"errors"
	"fmt"

	knots "ricemath.com/knots"
)

func main() {
	pd, err := knots.NewPdCode([][4]uint8{{3, 2, 4, 1}, {2, 3, 1, 4}})
	if err != nil {
		panic(err)
	}
	_, err = knots.LinkingNumber(&pd, 0, 0)
	fmt.Printf("invalid input: %t\n", errors.Is(err, knots.ErrInvalidInput))
	var detail *knots.InvalidInputError
	if errors.As(err, &detail) {
		fmt.Printf("argument: %s\nreason: %s\nerror: %s\n", detail.Name, detail.Reason, detail)
	}
}
```

```text
invalid input: true
argument: j
reason: must be below the component count and differ from i
error: invalid input j: must be below the component count and differ from i
```

## Functions

Each function has a section below. The index lists them all.

| Function | Use |
|---|---|
| [`ComponentCount`](#componentcount) | Tells you how many separate loops the diagram has. |
| [`Writhe`](#writhe) | Tells you the sum of the signs of all crossings. |
| [`LinkingNumber`](#linkingnumber) | Tells you how many times two loops of a link wind around each other. |
| [`SeifertCircleCount`](#seifertcirclecount) | Tells you how many circles you get when you smooth every crossing along the direction of the string. |
| [`BraidClosure`](#braidclosure) | Turns a braid into the diagram of its closed loop. |
| [`ExponentSum`](#exponentsum) | Tells you the number of positive letters minus the number of negative letters of a braid word. |
| [`HandleReduce`](#handlereduce) | Makes a braid word shorter without a change of the braid. |
| [`IsTrivialBraid`](#istrivialbraid) | Tells you if a braid does nothing, so that it is the same as no crossings at all. |
| [`BraidsEqual`](#braidsequal) | Tells you if two braid words give the same braid, even when they look different. |
| [`SigmaCompare`](#sigmacompare) | Tells you which of two braids is smaller in the Dehornoy order. |
| [`BurauMatrix`](#buraumatrix) | Gives you the Burau matrix of a braid: a table of polynomials that describes the braid. |
| [`AlexanderPolynomial`](#alexanderpolynomial) | Gives you the Alexander polynomial, a formula that is the same for the same knot. |
| [`ConwayPolynomial`](#conwaypolynomial) | Gives you the Conway polynomial, the same knot formula in another letter. |
| [`KnotDeterminant`](#knotdeterminant) | Gives you one whole number of a knot. |
| [`ArfInvariant`](#arfinvariant) | Tells you the Arf invariant of a knot: 0 or 1. |
| [`KauffmanBracket`](#kauffmanbracket) | Gives you the Kauffman bracket, a raw formula that you make from the diagram. |
| [`JonesPolynomial`](#jonespolynomial) | Gives you the Jones polynomial, a well known knot formula. |
| [`HomflyPolynomial`](#homflypolynomial) | Gives you the HOMFLY-PT polynomial, a formula with two letters. |
| [`BraidIndexLowerBound`](#braidindexlowerbound) | Tells you the least number of strands that a braid needs to make this knot. |
| [`IsAlternating`](#isalternating) | Tells you if the string goes over, under, over, under all along each loop. |
| [`KinkCount`](#kinkcount) | Tells you how many small twists a diagram has. |
| [`RemoveKinks`](#removekinks) | Removes all small twists from a diagram. |
| [`Mirror`](#mirror) | Gives you the mirror image of a diagram. |
| [`IsPlusAdequate`](#isplusadequate) | Tells you if a diagram passes the plus adequacy test. |
| [`IsMinusAdequate`](#isminusadequate) | Tells you if a diagram passes the minus adequacy test. |
| [`AllAStateCircles`](#allastatecircles) | Tells you how many circles you get when you smooth every crossing the A way. |
| [`AllBStateCircles`](#allbstatecircles) | Tells you how many circles you get when you smooth every crossing the B way. |
| [`FoxColoringCount`](#foxcoloringcount) | Tells you how many ways you can colour the edges with numbers modulo a prime so that the colour rule holds at each crossing. |
| [`FoxColoringCountMod`](#foxcoloringcountmod) | Tells you the same count for any modulus, not only a prime. |
| [`IsFoxColorable`](#isfoxcolorable) | Tells you if a diagram has a colouring with at least two different colours modulo `n`. |
| [`IsTricolorable`](#istricolorable) | Tells you if a diagram can be coloured with three colours and at least two different colours. |
| [`NewPdCode`](#newpdcode) | Builds a PD code from a list of crossings. |
| [`PdCodeFromOriented`](#pdcodefromoriented) | Builds a PD code when you already know the direction of each strand. |
| [`Switched`](#switched) | Changes one crossing from over to under. |
| [`Smoothed`](#smoothed) | Removes one crossing by a cut and a reconnect along the direction of the string. |
| [`NewBraidWord`](#newbraidword) | Builds a braid word. |

Rules for all functions:

- Component numbers and crossing numbers count from 0. Edge labels count from 1.
- The short examples use `fmt`, `errors`, `math/big` and the package as `knots`. They leave out the error check on the set-up lines. Your code must check each `err`.
- The set-up of most examples is the trefoil (the simplest knot, three crossings). It is the closure of the braid word `1 1 1` on two strands.
- Each function takes a pointer to its input, for example `&pd`. The function does not change the input.
- All values are plain numbers with no unit.
- For the cost of the bracket and HOMFLY-PT functions, see [Accuracy](#accuracy).

### `ComponentCount`

**In plain words:** Tells you how many separate loops the diagram has. You need it to know if you have a knot (one loop) or a link (more loops).

**Call:** `knots.ComponentCount(pd *PdCode) int`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `pd` | `*knots.PdCode` | none (a diagram) | The diagram. | 0 to 64 crossings |

**Result:** `int`. Count of loops. No unit. The empty diagram gives 1.

**Errors:** None. The function returns no error value.

**Example:**

```go
w, _ := knots.NewBraidWord(2, []int8{1, 1})
pd, _ := knots.BraidClosure(&w)
fmt.Println(knots.ComponentCount(&pd))
```

```text
2
```

**Method:** It follows each loop from edge to edge and counts the loops.

### `Writhe`

**In plain words:** Tells you the sum of the signs of all crossings. It shows how much the diagram twists. You need it to turn a bracket into a Jones polynomial.

**Call:** `knots.Writhe(pd *PdCode) int32`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `pd` | `*knots.PdCode` | none (a diagram) | The diagram. | 0 to 64 crossings |

**Result:** `int32`. Sum of the crossing signs. No unit. It can be negative.

**Errors:** None. The function returns no error value.

**Example:**

```go
w, _ := knots.NewBraidWord(2, []int8{1, 1, 1})
pd, _ := knots.BraidClosure(&w)
fmt.Println(knots.Writhe(&pd))
```

```text
3
```

**Method:** It adds the sign of each crossing.

### `LinkingNumber`

**In plain words:** Tells you how many times two loops of a link wind around each other. You need it when a link has two or more loops.

**Call:** `knots.LinkingNumber(pd *PdCode, i, j int) (int32, error)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `pd` | `*knots.PdCode` | none (a diagram) | The diagram. | 0 to 64 crossings |
| `i` | `int` | none (index from 0) | The number of the first loop. | below the loop count |
| `j` | `int` | none (index from 0) | The number of the second loop. | below the loop count; not equal to `i` |

**Result:** `int32`. Half the sum of the signs of the crossings between loop `i` and loop `j`. No unit.

**Errors:**

- `errors.Is(err, knots.ErrInvalidInput)`. Cause: `i` is not below the loop count (error name `i`), or `j` is not below the loop count or equals `i` (error name `j`). To correct: Give two different loop numbers, each below the loop count.

**Example:**

```go
w, _ := knots.NewBraidWord(2, []int8{1, 1})
pd, _ := knots.BraidClosure(&w)
n, _ := knots.LinkingNumber(&pd, 0, 1)
fmt.Println(n)
```

```text
1
```

**Method:** It adds the signs of the crossings that join loop `i` and loop `j`, and halves the sum.

### `SeifertCircleCount`

**In plain words:** Tells you how many circles you get when you smooth every crossing along the direction of the string. You need it for questions about the genus and the braid index.

**Call:** `knots.SeifertCircleCount(pd *PdCode) int`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `pd` | `*knots.PdCode` | none (a diagram) | The diagram. | 0 to 64 crossings |

**Result:** `int`. Count of circles. No unit. The empty diagram gives 1.

**Errors:** None. The function returns no error value.

**Example:**

```go
w, _ := knots.NewBraidWord(2, []int8{1, 1, 1})
pd, _ := knots.BraidClosure(&w)
fmt.Println(knots.SeifertCircleCount(&pd))
```

```text
2
```

**Method:** It joins the edges that meet at each smoothed crossing and counts the groups.

### `BraidClosure`

**In plain words:** Turns a braid into the diagram of its closed loop. You need it when you have a braid and want a knot invariant.

**Call:** `knots.BraidClosure(b *BraidWord) (PdCode, error)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `b` | `*knots.BraidWord` | none (a braid) | The braid word. | 2 to 16 strands, 0 to 64 letters |

**Result:** `PdCode`. The checked diagram of the closure.

**Errors:**

- `errors.Is(err, knots.ErrInvalidInput)`. Cause: A strand takes part in no letter (error name `b`). An empty word has this fault. To correct: Use every strand in at least one letter, or build the word with fewer strands.

**Example:**

```go
w, _ := knots.NewBraidWord(2, []int8{1, 1, 1})
pd, _ := knots.BraidClosure(&w)
fmt.Println(pd.CrossingCount(), pd.ComponentCount())
```

```text
3 1
```

**Method:** It joins the top of each strand to its bottom and numbers the edges.

### `ExponentSum`

**In plain words:** Tells you the number of positive letters minus the number of negative letters of a braid word. You need it as a quick check of a braid.

**Call:** `knots.ExponentSum(b *BraidWord) int32`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `b` | `*knots.BraidWord` | none (a braid) | The braid word. | 2 to 16 strands, 0 to 64 letters |

**Result:** `int32`. Positive letters minus negative letters. No unit. From -64 to 64.

**Errors:** None. The function returns no error value.

**Example:**

```go
w, _ := knots.NewBraidWord(3, []int8{1, -1, 2})
fmt.Println(knots.ExponentSum(&w))
```

```text
1
```

**Method:** It counts the letters by sign.

### `HandleReduce`

**In plain words:** Makes a braid word shorter without a change of the braid. You need it when you want a simpler word.

**Call:** `knots.HandleReduce(b *BraidWord) (BraidWord, error)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `b` | `*knots.BraidWord` | none (a braid) | The braid word. | 2 to 16 strands, 0 to 64 letters |

**Result:** `BraidWord`. A new word for the same braid, with the same strand count. It has at most 64 letters.

**Errors:**

- `errors.Is(err, knots.ErrNoValue)`. Cause: The work needs more than 4096 letters, or the result has more than 64 letters. To correct: Start with a shorter word.

**Example:**

```go
w, _ := knots.NewBraidWord(3, []int8{1, -1, 2})
r, _ := knots.HandleReduce(&w)
fmt.Println(r.Letters())
```

```text
[2]
```

**Method:** It uses Dehornoy handle reduction: it removes handles one at a time.

### `IsTrivialBraid`

**In plain words:** Tells you if a braid does nothing, so that it is the same as no crossings at all. You need it to test a long word.

**Call:** `knots.IsTrivialBraid(b *BraidWord) (bool, error)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `b` | `*knots.BraidWord` | none (a braid) | The braid word. | 2 to 16 strands, 0 to 64 letters |

**Result:** `bool`. `true` when the braid is the identity.

**Errors:**

- `errors.Is(err, knots.ErrNoValue)`. Cause: The work needs more than 4096 letters. To correct: Start with a shorter word.

**Example:**

```go
w, _ := knots.NewBraidWord(2, []int8{1, -1})
ok, _ := knots.IsTrivialBraid(&w)
fmt.Println(ok)
```

```text
true
```

**Method:** It reduces the word by handle reduction and tests whether no letters stay.

### `BraidsEqual`

**In plain words:** Tells you if two braid words give the same braid, even when they look different. You need it to compare two words.

**Call:** `knots.BraidsEqual(a, b *BraidWord) (bool, error)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `a` | `*knots.BraidWord` | none (a braid) | The first braid word. | 2 to 16 strands, 0 to 64 letters |
| `b` | `*knots.BraidWord` | none (a braid) | The braid word. | same strand count as `a` |

**Result:** `bool`. `true` when both words give the same braid.

**Errors:**

- `errors.Is(err, knots.ErrInvalidInput)`. Cause: The words have different strand counts (error name `b`). To correct: Give two words with the same strand count.
- `errors.Is(err, knots.ErrNoValue)`. Cause: The work needs more than 4096 letters. To correct: Start with shorter words.

**Example:**

```go
a, _ := knots.NewBraidWord(3, []int8{1, 2, 1})
b, _ := knots.NewBraidWord(3, []int8{2, 1, 2})
ok, _ := knots.BraidsEqual(&a, &b)
fmt.Println(ok)
```

```text
true
```

**Method:** It reduces the word of `a` inverse followed by `b`, and tests whether the result is the identity.

### `SigmaCompare`

**In plain words:** Tells you which of two braids is smaller in the Dehornoy order. You need it to sort braids.

**Call:** `knots.SigmaCompare(a, b *BraidWord) (int, error)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `a` | `*knots.BraidWord` | none (a braid) | The first braid word. | 2 to 16 strands, 0 to 64 letters |
| `b` | `*knots.BraidWord` | none (a braid) | The braid word. | same strand count as `a` |

**Result:** `int`. -1 when `a` is smaller, 0 when equal, 1 when `a` is greater. No unit.

**Errors:**

- `errors.Is(err, knots.ErrInvalidInput)`. Cause: The words have different strand counts (error name `b`). To correct: Give two words with the same strand count.
- `errors.Is(err, knots.ErrNoValue)`. Cause: The work needs more than 4096 letters. To correct: Start with shorter words.

**Example:**

```go
a, _ := knots.NewBraidWord(3, []int8{1})
b, _ := knots.NewBraidWord(3, []int8{2})
order, _ := knots.SigmaCompare(&a, &b)
fmt.Println(order)
```

```text
1
```

**Method:** It reduces `a` inverse followed by `b` and reads the sign of the first letter of the result.

### `BurauMatrix`

**In plain words:** Gives you the Burau matrix of a braid: a table of polynomials that describes the braid. You need it for algebra work on braids.

**Call:** `knots.BurauMatrix(b *BraidWord, out []LaurentPoly) (int, error)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `b` | `*knots.BraidWord` | none (a braid) | The braid word. | 2 to 16 strands, 0 to 64 letters |
| `out` | `[]knots.LaurentPoly` | none (a buffer) | The buffer for the table. | at least strands times strands entries |

**Result:** `int`. The count of entries written (strands times strands). The table goes in `out`, row by row. `out` can be partly written when an error occurs.

**Errors:**

- `errors.Is(err, knots.ErrInvalidInput)`. Cause: `out` is too short (error name `out`). To correct: Give a buffer of at least strands times strands entries.
- `errors.Is(err, knots.ErrNoValue)`. Cause: A coefficient or a polynomial is too large for its type. To correct: Use a shorter word.

**Example:**

```go
w, _ := knots.NewBraidWord(2, []int8{1})
out := make([]knots.LaurentPoly, 4)
n, _ := knots.BurauMatrix(&w, out)
low, _ := out[0].LowExponent()
fmt.Println(n, low, out[0].Coefficients())
```

```text
4 0 [1 -1]
```

**Method:** It multiplies one small matrix for each letter.

### `AlexanderPolynomial`

**In plain words:** Gives you the Alexander polynomial, a formula that is the same for the same knot. You need it to tell two knots apart.

**Call:** `knots.AlexanderPolynomial(pd *PdCode) (LaurentPoly, error)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `pd` | `*knots.PdCode` | none (a diagram) | The diagram. | a knot (one loop), 0 to 20 crossings |

**Result:** `LaurentPoly` in `t`. Symmetric. The value at `t = 1` is 1. The unknot gives 1.

**Errors:**

- `errors.Is(err, knots.ErrInvalidInput)`. Cause: The diagram is a link, or it has more than 20 crossings (error name `pd`). To correct: Give a knot with at most 20 crossings.
- `errors.Is(err, knots.ErrNoValue)`. Cause: A number is too large for its type, or the result cannot be put in normal form. To correct: Use a diagram with fewer crossings.

**Example:**

```go
w, _ := knots.NewBraidWord(2, []int8{1, 1, 1})
pd, _ := knots.BraidClosure(&w)
p, _ := knots.AlexanderPolynomial(&pd)
low, _ := p.LowExponent()
fmt.Println(low, p.Coefficients())
```

```text
-1 [1 -1 1]
```

**Method:** It builds the Alexander matrix, removes one row and one column, and takes the determinant exactly.

### `ConwayPolynomial`

**In plain words:** Gives you the Conway polynomial, the same knot formula in another letter. You need it when you want small whole numbers in front of the powers of `z`.

**Call:** `knots.ConwayPolynomial(pd *PdCode) (LaurentPoly, error)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `pd` | `*knots.PdCode` | none (a diagram) | The diagram. | a knot (one loop), 0 to 20 crossings |

**Result:** `LaurentPoly` in `z`. The unknot gives 1.

**Errors:**

- `errors.Is(err, knots.ErrInvalidInput)`. Cause: The diagram is a link, or it has more than 20 crossings (error name `pd`). To correct: Give a knot with at most 20 crossings.
- `errors.Is(err, knots.ErrNoValue)`. Cause: A number is too large for its type, or the result has too many terms. To correct: Use a diagram with fewer crossings.

**Example:**

```go
w, _ := knots.NewBraidWord(2, []int8{1, 1, 1})
pd, _ := knots.BraidClosure(&w)
p, _ := knots.ConwayPolynomial(&pd)
low, _ := p.LowExponent()
fmt.Println(low, p.Coefficients())
```

```text
0 [1 0 1]
```

**Method:** It computes the Alexander polynomial and writes it in `z`.

### `KnotDeterminant`

**In plain words:** Gives you one whole number of a knot. You need it as a quick test: different numbers mean different knots.

**Call:** `knots.KnotDeterminant(pd *PdCode) (uint64, error)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `pd` | `*knots.PdCode` | none (a diagram) | The diagram. | a knot (one loop), 0 to 20 crossings |

**Result:** `uint64`. A whole number, at least 1. The unknot gives 1.

**Errors:**

- `errors.Is(err, knots.ErrInvalidInput)`. Cause: The diagram is a link, or it has more than 20 crossings (error name `pd`). To correct: Give a knot with at most 20 crossings.
- `errors.Is(err, knots.ErrNoValue)`. Cause: The number is too large for its type. To correct: Use a diagram with fewer crossings.

**Example:**

```go
w, _ := knots.NewBraidWord(2, []int8{1, 1, 1})
pd, _ := knots.BraidClosure(&w)
d, _ := knots.KnotDeterminant(&pd)
fmt.Println(d)
```

```text
3
```

**Method:** It takes the absolute value of the Alexander polynomial at -1.

### `ArfInvariant`

**In plain words:** Tells you the Arf invariant of a knot: 0 or 1. You need it to tell apart some knots that other numbers do not separate.

**Call:** `knots.ArfInvariant(pd *PdCode) (uint8, error)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `pd` | `*knots.PdCode` | none (a diagram) | The diagram. | a knot (one loop), 0 to 20 crossings |

**Result:** `uint8`. 0 or 1.

**Errors:**

- `errors.Is(err, knots.ErrInvalidInput)`. Cause: The diagram is a link, or it has more than 20 crossings (error name `pd`). To correct: Give a knot with at most 20 crossings.
- `errors.Is(err, knots.ErrNoValue)`. Cause: A number is too large for its type. To correct: Use a diagram with fewer crossings.

**Example:**

```go
w, _ := knots.NewBraidWord(2, []int8{1, 1, 1})
pd, _ := knots.BraidClosure(&w)
a, _ := knots.ArfInvariant(&pd)
fmt.Println(a)
```

```text
1
```

**Method:** It reads the coefficient of `z` squared in the Conway polynomial, modulo 2.

### `KauffmanBracket`

**In plain words:** Gives you the Kauffman bracket, a raw formula that you make from the diagram. You need it as the first step of the Jones polynomial.

**Call:** `knots.KauffmanBracket(pd *PdCode) (LaurentPoly, error)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `pd` | `*knots.PdCode` | none (a diagram) | The diagram. | 0 to 24 crossings; a link is allowed |

**Result:** `LaurentPoly` in `A`. The unknot gives 1.

**Errors:**

- `errors.Is(err, knots.ErrInvalidInput)`. Cause: The diagram has more than 24 crossings (error name `pd`). To correct: Give a diagram with at most 24 crossings.
- `errors.Is(err, knots.ErrNoValue)`. Cause: A number is too large, or the result has too many terms. To correct: Use a diagram with fewer crossings.

**Example:**

```go
w, _ := knots.NewBraidWord(2, []int8{1, 1, 1})
pd, _ := knots.BraidClosure(&w)
p, _ := knots.KauffmanBracket(&pd)
low, _ := p.LowExponent()
fmt.Println(low, p.Coefficients())
```

```text
-7 [1 0 0 0 -1 0 0 0 0 0 0 0 -1]
```

**Method:** It sums over all smoothings of all crossings. That is 2 to the power of the crossing count states.

### `JonesPolynomial`

**In plain words:** Gives you the Jones polynomial, a well known knot formula. You need it to tell a knot from its mirror image, and to tell many knots apart.

**Call:** `knots.JonesPolynomial(pd *PdCode) (LaurentPoly, error)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `pd` | `*knots.PdCode` | none (a diagram) | The diagram. | 0 to 24 crossings; a link is allowed |

**Result:** `LaurentPoly` in `s`, where `s` squared is `t`. For a knot all powers are even.

**Errors:**

- `errors.Is(err, knots.ErrInvalidInput)`. Cause: The diagram has more than 24 crossings (error name `pd`). To correct: Give a diagram with at most 24 crossings.
- `errors.Is(err, knots.ErrNoValue)`. Cause: A number is too large, or the result has too many terms. To correct: Use a diagram with fewer crossings.

**Example:**

```go
w, _ := knots.NewBraidWord(2, []int8{1, 1, 1})
pd, _ := knots.BraidClosure(&w)
p, _ := knots.JonesPolynomial(&pd)
low, _ := p.LowExponent()
fmt.Println(low, p.Coefficients())
```

```text
2 [1 0 0 0 1 0 -1]
```

**Method:** It computes the bracket and multiplies it by a factor that uses the writhe.

### `HomflyPolynomial`

**In plain words:** Gives you the HOMFLY-PT polynomial, a formula with two letters. It holds more than the Jones and Alexander formulas. You need it for a fine test of two knots.

**Call:** `knots.HomflyPolynomial(pd *PdCode) (Poly2, error)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `pd` | `*knots.PdCode` | none (a diagram) | The diagram. | 0 to 20 crossings; a link is allowed |

**Result:** `Poly2` in `v` and `z`. The powers of `v` run from -32 to 31, and the powers of `z` from -12 to 19.

**Errors:**

- `errors.Is(err, knots.ErrInvalidInput)`. Cause: The diagram has more than 20 crossings (error name `pd`). To correct: Give a diagram with at most 20 crossings.
- `errors.Is(err, knots.ErrNoValue)`. Cause: A coefficient is too large, or a power is outside the range. To correct: Use a diagram with fewer crossings.

**Example:**

```go
w, _ := knots.NewBraidWord(2, []int8{1, 1, 1})
pd, _ := knots.BraidClosure(&w)
p, _ := knots.HomflyPolynomial(&pd)
fmt.Println(p.Coefficient(-2, 0), p.Coefficient(-4, 0), p.Coefficient(-2, 2))
```

```text
0 0 0
```

**Method:** It uses the skein rule: it changes a crossing and smooths it, step by step.

### `BraidIndexLowerBound`

**In plain words:** Tells you the least number of strands that a braid needs to make this knot. The true number is this number or more. You need it to judge how complex a knot is.

**Call:** `knots.BraidIndexLowerBound(pd *PdCode) (int, error)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `pd` | `*knots.PdCode` | none (a diagram) | The diagram. | 0 to 20 crossings; a link is allowed |

**Result:** `int`. A whole number, at least 1. The unknot gives 1. No unit (a count of strands).

**Errors:**

- `errors.Is(err, knots.ErrInvalidInput)`. Cause: The diagram has more than 20 crossings (error name `pd`). To correct: Give a diagram with at most 20 crossings.
- `errors.Is(err, knots.ErrNoValue)`. Cause: The HOMFLY-PT polynomial does not fit its type, or it has no `v` range. To correct: Use a diagram with fewer crossings.

**Example:**

```go
w, _ := knots.NewBraidWord(2, []int8{1, 1, 1})
pd, _ := knots.BraidClosure(&w)
n, _ := knots.BraidIndexLowerBound(&pd)
fmt.Println(n)
```

```text
2
```

**Method:** It takes the width of the `v` powers of the HOMFLY-PT polynomial, halves it and adds 1.

### `IsAlternating`

**In plain words:** Tells you if the string goes over, under, over, under all along each loop. You need it because alternating knots have simpler rules.

**Call:** `knots.IsAlternating(pd *PdCode) bool`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `pd` | `*knots.PdCode` | none (a diagram) | The diagram. | 0 to 64 crossings |

**Result:** `bool`. The empty diagram gives `true`.

**Errors:** None. The function returns no error value.

**Example:**

```go
w, _ := knots.NewBraidWord(2, []int8{1, 1, 1})
pd, _ := knots.BraidClosure(&w)
fmt.Println(knots.IsAlternating(&pd))
```

```text
true
```

**Method:** It follows each loop and checks that each crossing swaps over and under.

### `KinkCount`

**In plain words:** Tells you how many small twists a diagram has. You need it to see if you can make the diagram simpler.

**Call:** `knots.KinkCount(pd *PdCode) int`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `pd` | `*knots.PdCode` | none (a diagram) | The diagram. | 0 to 64 crossings |

**Result:** `int`. Count of kinks. No unit.

**Errors:** None. The function returns no error value.

**Example:**

```go
pd, _ := knots.NewPdCode([][4]uint8{{1, 1, 2, 2}})
fmt.Println(knots.KinkCount(&pd))
```

```text
1
```

**Method:** It looks for a crossing whose two edges join each other.

### `RemoveKinks`

**In plain words:** Removes all small twists from a diagram. You need it as a first step, because a diagram with fewer crossings runs faster in the other functions.

**Call:** `knots.RemoveKinks(pd *PdCode) (PdCode, int, error)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `pd` | `*knots.PdCode` | none (a diagram) | The diagram. | 0 to 64 crossings |

**Result:** `PdCode` (the diagram without kinks) and `int` (the count of extra crossing-free circles that the removal leaves out of the diagram). No unit.

**Errors:**

- `errors.Is(err, knots.ErrInvalidInput)`. Cause: A smoothing in the work does not give a valid diagram. To correct: Build the diagram with its constructor first. A diagram that the constructor accepts does not give this error.

**Example:**

```go
pd, _ := knots.NewPdCode([][4]uint8{{1, 1, 2, 2}})
out, extra, _ := knots.RemoveKinks(&pd)
fmt.Println(out.CrossingCount(), extra)
```

```text
0 0
```

**Method:** It smooths the crossing of each kink, one at a time, until none is left.

### `Mirror`

**In plain words:** Gives you the mirror image of a diagram. You need it to test if a knot is the same as its mirror image.

**Call:** `knots.Mirror(pd *PdCode) PdCode`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `pd` | `*knots.PdCode` | none (a diagram) | The diagram. | 0 to 64 crossings |

**Result:** `PdCode`. A new diagram with each crossing changed. The labels stay.

**Errors:** None. The function returns no error value.

**Example:**

```go
w, _ := knots.NewBraidWord(2, []int8{1, 1, 1})
pd, _ := knots.BraidClosure(&w)
m := knots.Mirror(&pd)
fmt.Println(pd.Crossings())
fmt.Println(m.Crossings())
```

```text
[[4 2 5 1] [2 6 3 5] [6 4 1 3]]
[[1 4 2 5] [5 2 6 3] [3 6 4 1]]
```

**Method:** It swaps the over and under strand at each crossing.

### `IsPlusAdequate`

**In plain words:** Tells you if a diagram passes the plus adequacy test. A diagram that passes it shows its crossing count in the Jones polynomial. You need it to know how good a diagram is.

**Call:** `knots.IsPlusAdequate(pd *PdCode) bool`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `pd` | `*knots.PdCode` | none (a diagram) | The diagram. | 0 to 64 crossings |

**Result:** `bool`.

**Errors:** None. The function returns no error value.

**Example:**

```go
w, _ := knots.NewBraidWord(2, []int8{1, 1, 1})
pd, _ := knots.BraidClosure(&w)
fmt.Println(knots.IsPlusAdequate(&pd))
```

```text
true
```

**Method:** It smooths each crossing the A way, and tests that the two arcs at each crossing lie on different circles.

### `IsMinusAdequate`

**In plain words:** Tells you if a diagram passes the minus adequacy test. It is the same test with the other smoothing. You need it together with `is_plus_adequate`.

**Call:** `knots.IsMinusAdequate(pd *PdCode) bool`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `pd` | `*knots.PdCode` | none (a diagram) | The diagram. | 0 to 64 crossings |

**Result:** `bool`.

**Errors:** None. The function returns no error value.

**Example:**

```go
w, _ := knots.NewBraidWord(2, []int8{1, 1, 1})
pd, _ := knots.BraidClosure(&w)
fmt.Println(knots.IsMinusAdequate(&pd))
```

```text
true
```

**Method:** It smooths each crossing the B way, and tests that the two arcs at each crossing lie on different circles.

### `AllAStateCircles`

**In plain words:** Tells you how many circles you get when you smooth every crossing the A way. You need it for the adequacy tests and for the width of the bracket.

**Call:** `knots.AllAStateCircles(pd *PdCode) int`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `pd` | `*knots.PdCode` | none (a diagram) | The diagram. | 0 to 64 crossings |

**Result:** `int`. Count of circles. No unit. The empty diagram gives 1.

**Errors:** None. The function returns no error value.

**Example:**

```go
w, _ := knots.NewBraidWord(2, []int8{1, 1, 1})
pd, _ := knots.BraidClosure(&w)
fmt.Println(knots.AllAStateCircles(&pd))
```

```text
2
```

**Method:** It joins the edges of each smoothing and counts the groups.

### `AllBStateCircles`

**In plain words:** Tells you how many circles you get when you smooth every crossing the B way. You need it together with `all_a_state_circles`.

**Call:** `knots.AllBStateCircles(pd *PdCode) int`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `pd` | `*knots.PdCode` | none (a diagram) | The diagram. | 0 to 64 crossings |

**Result:** `int`. Count of circles. No unit. The empty diagram gives 1.

**Errors:** None. The function returns no error value.

**Example:**

```go
w, _ := knots.NewBraidWord(2, []int8{1, 1, 1})
pd, _ := knots.BraidClosure(&w)
fmt.Println(knots.AllBStateCircles(&pd))
```

```text
3
```

**Method:** It joins the edges of each smoothing and counts the groups.

### `FoxColoringCount`

**In plain words:** Tells you how many ways you can colour the edges with numbers modulo a prime so that the colour rule holds at each crossing. You need it to tell knots apart.

**Call:** `knots.FoxColoringCount(pd *PdCode, p uint32) (*big.Int, error)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `pd` | `*knots.PdCode` | none (a diagram) | The diagram. | 0 to 64 crossings |
| `p` | `uint32` | none (a whole number) | The prime modulus. | a prime from 2 to 65535 |

**Result:** `*big.Int`. The count of colourings, with the one-colour ones. The unknot gives `p`.

**Errors:**

- `errors.Is(err, knots.ErrInvalidInput)`. Cause: `p` is not a prime below 65536 (error name `p`). To correct: Give a prime from 2 to 65535.
- `errors.Is(err, knots.ErrNoValue)`. Cause: The count does not fit 128 bits. To correct: Use a diagram with fewer crossings.

**Example:**

```go
w, _ := knots.NewBraidWord(2, []int8{1, 1, 1})
pd, _ := knots.BraidClosure(&w)
n, _ := knots.FoxColoringCount(&pd, 3)
fmt.Println(n)
```

```text
9
```

**Method:** It solves the colour rule as a set of linear equations modulo `p`.

### `FoxColoringCountMod`

**In plain words:** Tells you the same count for any modulus, not only a prime. You need it when you work modulo 4, 6 or 9.

**Call:** `knots.FoxColoringCountMod(pd *PdCode, n uint32) (*big.Int, error)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `pd` | `*knots.PdCode` | none (a diagram) | The diagram. | 0 to 64 crossings |
| `n` | `uint32` | none (a whole number) | The modulus. | 2 to 65535; not only a prime |

**Result:** `*big.Int`. The count of colourings, with the one-colour ones. The unknot gives `n`.

**Errors:**

- `errors.Is(err, knots.ErrInvalidInput)`. Cause: `n` is outside 2 to 65535 (error name `n`). To correct: Give `n` from 2 to 65535.
- `errors.Is(err, knots.ErrNoValue)`. Cause: The count does not fit 128 bits. To correct: Use a diagram with fewer crossings.

**Example:**

```go
w, _ := knots.NewBraidWord(2, []int8{1, 1, 1})
pd, _ := knots.BraidClosure(&w)
n, _ := knots.FoxColoringCountMod(&pd, 4)
fmt.Println(n)
```

```text
4
```

**Method:** It reduces the equations for each prime power of `n` and combines the results.

### `IsFoxColorable`

**In plain words:** Tells you if a diagram has a colouring with at least two different colours modulo `n`. You need it for a quick yes or no.

**Call:** `knots.IsFoxColorable(pd *PdCode, n uint32) (bool, error)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `pd` | `*knots.PdCode` | none (a diagram) | The diagram. | 0 to 64 crossings |
| `n` | `uint32` | none (a whole number) | The modulus. | 2 to 65535 |

**Result:** `bool`. `true` when a colouring with two or more colours exists.

**Errors:**

- `errors.Is(err, knots.ErrInvalidInput)`. Cause: `n` is outside 2 to 65535 (error name `n`). To correct: Give `n` from 2 to 65535.

**Example:**

```go
w, _ := knots.NewBraidWord(2, []int8{1, 1, 1})
pd, _ := knots.BraidClosure(&w)
ok, _ := knots.IsFoxColorable(&pd, 5)
fmt.Println(ok)
```

```text
false
```

**Method:** It compares the number of colourings with the number of one-colour ones.

### `IsTricolorable`

**In plain words:** Tells you if a diagram can be coloured with three colours and at least two different colours. You need it to prove that a knot is not the unknot.

**Call:** `knots.IsTricolorable(pd *PdCode) bool`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `pd` | `*knots.PdCode` | none (a diagram) | The diagram. | 0 to 64 crossings |

**Result:** `bool`.

**Errors:** None. The function returns no error value.

**Example:**

```go
w, _ := knots.NewBraidWord(2, []int8{1, 1, 1})
pd, _ := knots.BraidClosure(&w)
fmt.Println(knots.IsTricolorable(&pd))
```

```text
true
```

**Method:** It checks for a colouring modulo 3 that is not constant.

### `NewPdCode`

**In plain words:** Builds a PD code from a list of crossings. You need it as the first step for most functions above.

**Call:** `knots.NewPdCode(crossings [][4]uint8) (PdCode, error)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `crossings` | `[][4]uint8` | none (edge labels) | The crossings. Each has four edge labels. | 0 to 64 crossings; each label from 1 to 2n appears twice |

**Result:** `PdCode`. The checked diagram.

**Errors:**

- `errors.Is(err, knots.ErrInvalidInput)`. Cause: More than 64 crossings, a label that is not used twice, a diagram that is not flat, or labels that give no direction for a loop (error name `crossings`). To correct: Correct the labels.

**Example:**

```go
pd, err := knots.NewPdCode([][4]uint8{{3, 2, 4, 1}, {2, 3, 1, 4}})
fmt.Println(pd.CrossingCount(), err)
```

```text
2 <nil>
```

**Method:** It checks the rules and finds the direction and sign of each crossing from the labels.

### `PdCodeFromOriented`

**In plain words:** Builds a PD code when you already know the direction of each strand. You need it when your data has the role of each strand.

**Call:** `knots.PdCodeFromOriented(roles []Roles) (PdCode, error)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `roles` | `[]knots.Roles` | none | One `Roles` value for each crossing: `UnderIn`, `UnderOut`, `OverIn`, `OverOut` (labels, `uint8`) and `Positive` (`bool`). | 0 to 64 crossings; each label not 0 |

**Result:** `PdCode`. The checked diagram, with new labels.

**Errors:**

- `errors.Is(err, knots.ErrInvalidInput)`. Cause: The roles break a rule of the PD code, or they do not agree with each other (error name `roles`). To correct: Correct the roles.

**Example:**

```go
w, _ := knots.NewBraidWord(2, []int8{1, 1})
pd, _ := knots.BraidClosure(&w)
r0, _ := pd.Roles(0)
r1, _ := pd.Roles(1)
new, err := knots.PdCodeFromOriented([]knots.Roles{r0, r1})
fmt.Println(new.CrossingCount(), err)
```

```text
2 <nil>
```

**Method:** It checks the roles and renumbers the edges.

### `Switched`

**In plain words:** Changes one crossing from over to under. You need it to see what happens when one crossing changes.

**Call:** `(pd *PdCode) Switched(crossing int) (PdCode, error)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `crossing` | `int` | none (index from 0) | The crossing to change. | below the crossing count |

**Result:** `PdCode`. A new diagram.

**Errors:**

- `errors.Is(err, knots.ErrInvalidInput)`. Cause: `crossing` is not below the crossing count (error name `crossing`). To correct: Give an index below `CrossingCount()`.

**Example:**

```go
w, _ := knots.NewBraidWord(2, []int8{1, 1, 1})
pd, _ := knots.BraidClosure(&w)
s, _ := pd.Switched(0)
fmt.Println(knots.Writhe(&pd), knots.Writhe(&s))
```

```text
3 1
```

**Method:** It swaps the over and under strand at that crossing.

### `Smoothed`

**In plain words:** Removes one crossing by a cut and a reconnect along the direction of the string. You need it to simplify a diagram step by step.

**Call:** `(pd *PdCode) Smoothed(crossing int) (PdCode, int, error)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `crossing` | `int` | none (index from 0) | The crossing to remove. | below the crossing count |

**Result:** `PdCode` (the new diagram) and `int` (the count of extra crossing-free circles). No unit.

**Errors:**

- `errors.Is(err, knots.ErrInvalidInput)`. Cause: `crossing` is not below the crossing count, or the result is not a valid diagram (error name `crossing` or `roles`). To correct: Give an index below `CrossingCount()`.

**Example:**

```go
w, _ := knots.NewBraidWord(2, []int8{1, 1, 1})
pd, _ := knots.BraidClosure(&w)
s, extra, _ := pd.Smoothed(0)
fmt.Println(s.CrossingCount(), extra)
```

```text
2 0
```

**Method:** It joins the strands at the crossing so that they do not cross.

### `NewBraidWord`

**In plain words:** Builds a braid word. You need it as the first step for the functions on braids.

**Call:** `knots.NewBraidWord(strands int, letters []int8) (BraidWord, error)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `strands` | `int` | none (a count) | The number of strands. | 2 to 16 |
| `letters` | `[]int8` | none | The letters. Letter `k` makes strand `k` and strand `k+1` cross. The sign gives the way. | 0 to 64 letters; size from 1 to `strands` minus 1 |

**Result:** `BraidWord`. The checked word.

**Errors:**

- `errors.Is(err, knots.ErrInvalidInput)`. Cause: `strands` is outside 2 to 16 (name `strands`), there are more than 64 letters (name `letters`), or a letter is 0 or too large (name `letters`). To correct: Correct the strands or the letters.

**Example:**

```go
w, err := knots.NewBraidWord(3, []int8{1, -2, 1})
fmt.Println(w.Strands(), w.Letters(), err)
```

```text
3 [1 -2 1] <nil>
```

**Method:** It checks each rule and stores the word.

### Types of the package

- `PdCode`: a checked diagram. Methods: `Crossings() [][4]uint8`, `CrossingCount() int`, `EdgeCount() int`, `ComponentCount() int`, `ComponentOf(edge uint8) (int, bool)`, `NextEdge(edge uint8) (uint8, bool)`, `Roles(crossing int) (Roles, bool)`, `Sign(crossing int) (int, bool)`, `Switched` and `Smoothed`. `PdCodeUnknot()` gives the diagram with no crossing.
- `Roles`: fields `UnderIn`, `UnderOut`, `OverIn`, `OverOut` (`uint8`) and `Positive` (`bool`). Methods `Tuple() [4]uint8` and `Switched() Roles`.
- `BraidWord`: a checked braid word. Methods `Strands() int`, `Letters() []int8`, `Len() int`, `IsEmpty() bool` and `Inverse() BraidWord`.
- `LaurentPoly`: a polynomial with whole coefficients and possibly negative powers. Constructors `LaurentPolyZero()`, `LaurentPolyOne()`, `LaurentPolyMonomial(coefficient int64, exponent int32)` and `LaurentPolyFromCoefficients(low int32, coefficients []int64) (LaurentPoly, error)`. Methods `IsZero()`, `LowExponent()` and `HighExponent()` (each gives `(int32, bool)`; the bool is `false` for zero), `Coefficients() []int64`, `Coefficient(exponent int32) int64`, `CheckedAdd`, `CheckedSub`, `CheckedMul`, `CheckedScale(c int64)`, `Shifted(k int32)` and `Evaluate(t int64) (*big.Int, error)`. A negative power needs `t` equal to 1 or -1.
- `Poly2`: a polynomial in `v` and `z`. Constructors `Poly2Zero()` and `Poly2One()`. Methods `AddTerm(coefficient int64, vExp, zExp int32) error`, `CheckedAdd`, `Coefficient(vExp, zExp int32) int64`, `IsZero()`, `VRange()` and `ZRange()` (each gives `(low, high int32, ok bool)`).

## Errors

A function that can fail gives an `error` as its last result. The value is `nil` when the call works. The error has one of two types:

- `*knots.InvalidInputError` has the fields `Name` (the argument) and `Reason`. It means that an argument breaks a rule. Correct the argument.
- `*knots.NoValueError` has the field `Reason`. It means that the result, or a number on the way to it, does not fit its type, or that the work is too large. Use a smaller input.

Test an error by class with `errors.Is`, and read its fields with `errors.As`. Both work on wrapped errors:

```go
if errors.Is(err, knots.ErrInvalidInput) { /* an argument is wrong */ }
if errors.Is(err, knots.ErrNoValue) { /* the result does not fit */ }
var detail *knots.InvalidInputError
if errors.As(err, &detail) { fmt.Println(detail.Name, detail.Reason) }
```

The text of an error is `invalid input {name}: {reason}` or `no value: {reason}`.

## Number types

- Counts are `int`. Writhe, linking number and exponent sum are `int32`.
- A knot determinant is `uint64`. An Arf invariant is `uint8`.
- Fox colouring counts are `*big.Int`. The value is checked to fit 128 bits.
- PD labels are `uint8`. Braid letters are `int8`.
- A `LaurentPoly` holds at most 128 coefficients of type `int64`, with `int32` powers.
- A `Poly2` holds `int64` coefficients. The powers of `v` run from -32 to 31, and the powers of `z` from -12 to 19. A zero polynomial has no range.
- The package uses no floating-point number. A result that does not fit gives `ErrNoValue`.

## Accuracy

Every result is exact. The package uses whole numbers only, so the largest error is 0.

The tests compare each result of each function with reference values for many diagrams. Separate programs made the reference values. They share no code with this package. The values are the same in every case. The tests also compare the errors.

The Kauffman bracket and HOMFLY-PT calculations have a cost that grows very fast with the crossing count. The crossing limits do not bound the run time.

## Release notes

Newest first. This list holds what a Go user can see. The full list is in [CHANGELOG.md](https://github.com/ricemath/ricemath-knots/blob/main/CHANGELOG.md).

- **Unreleased:** no change in the Go package.
- **0.1.2:** the first version of the Go package, with all 31 functions and the types `PdCode`, `Roles`, `BraidWord`, `LaurentPoly` and `Poly2`. Version 0.1.2 is on the Go module proxy: `go get ricemath.com/knots@v0.1.2` installs it.
- **0.1.0:** the first set of functions, in the Rust crate (crates.io, 2026-12-08): diagram functions, braid functions, bracket and Jones, Alexander, Conway and HOMFLY-PT, Fox colourings, handle reduction and diagram moves.

## Help

Ask a question or report a fault on the [issues page](https://github.com/ricemath/ricemath-knots/issues).

## Technical notes

This part is for maintainers.

- The package is a port of the Rust crate. It follows the same steps with the same integer widths and checked arithmetic. Rust `usize` is Go `int`. Rust `i128` (evaluation) and `u128` (colouring counts) are `*big.Int`. Rust `Option<T>` is `(T, bool)`. Rust `Ordering` is `int`.
- A Go release is the git tag `go/vX.Y.Z`. The version is the version of the Rust crate. Version 0 makes no stability promise. Module changes are in [go/CHANGELOG.md](https://github.com/ricemath/ricemath-knots/blob/main/go/CHANGELOG.md).
- Further notes for maintainers are in [docs/go.md](https://github.com/ricemath/ricemath-knots/blob/main/docs/go.md).
- The package `ricemath.com/knots/cgo` (imported as `knotscgo`) calls the Rust results through the C library. First run `cargo build --release -p ricemath-knots-capi`. It needs a C compiler. It links `target/release/libricemath_knots_capi.a` with `dl`, `pthread` and `m`.
- Replay tests read `tests/fixtures/exact.tsv` and the files `tests/data/adequacy.tsv`, `burau.tsv`, `coloring_mod.tsv`, `braid_index.tsv` and `kinks.tsv`. Generators in `tools/oracle` make them.
- `go/docs_test.go` checks the structure of this page. `go/pages_test.go` runs each example of this page and compares its output with the text block after it.
- Go checks use `GOTOOLCHAIN=local GOPROXY=off GOWORK=off`: `go build ./...`, `go vet ./...`, `gofumpt -l .`, `goimports -l .`, `staticcheck ./...`, `golangci-lint run --config .golangci.yml ./...`, `go test -race -count=1 ./...` and cross builds with `CGO_ENABLED=0`. Run the whole gate from the repository root with `nice -n 10 tools/gate.sh`.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-knots/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-knots/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
