# knots (ricemath-knots), for Go

**Languages:** [Rust](https://github.com/ricemath/ricemath-knots/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-knots/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-knots/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-knots/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-knots/blob/main/docs/c-api.md) | [R (under construction)](https://github.com/ricemath/ricemath-knots/blob/main/docs/pages/under-construction.md#r) | [Perl](https://github.com/ricemath/ricemath-knots/blob/main/docs/perl.md) | [Java (under construction)](https://github.com/ricemath/ricemath-knots/blob/main/docs/pages/under-construction.md#java) | [Ada (under construction)](https://github.com/ricemath/ricemath-knots/blob/main/docs/pages/under-construction.md#ada) | [Kotlin (under construction)](https://github.com/ricemath/ricemath-knots/blob/main/docs/pages/under-construction.md#kotlin) | [Fortran (under construction)](https://github.com/ricemath/ricemath-knots/blob/main/docs/pages/under-construction.md#fortran) | [MATLAB and Octave](https://github.com/ricemath/ricemath-knots/blob/main/docs/matlab.md) | [C# and .NET (under construction)](https://github.com/ricemath/ricemath-knots/blob/main/docs/pages/under-construction.md#csharp) | [Excel](https://github.com/ricemath/ricemath-knots/blob/main/docs/excel.md) | [PHP (under construction)](https://github.com/ricemath/ricemath-knots/blob/main/docs/pages/under-construction.md#php) | [Swift (under construction)](https://github.com/ricemath/ricemath-knots/blob/main/docs/pages/under-construction.md#swift) | [Visual Basic (under construction)](https://github.com/ricemath/ricemath-knots/blob/main/docs/pages/under-construction.md#vb)

Take a piece of string. Tie a knot in it. Join the two ends. You now have a closed loop with a knot in it.

You often need to answer a question about such a loop. Is it really knotted, or can you untie it without a cut? Are two loops the same knot?

This library answers such questions with exact whole numbers. You describe the loop as a list of crossings. The library returns numbers and formulas (called invariants) that stay the same for the same knot.

Mathematicians, students and software authors use it. A person who studies DNA loops or tangled ropes can use it too. For example: you give the list of crossings of a loop that looks like a trefoil (the simplest knot, with three crossings). The Jones polynomial tells you that the loop is not the plain loop.

This page is for the Go package `ricemath.com/knots` (package name `knots`). It uses only the Go standard library. Each result is exact. No result is a floating-point number.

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

## Install

The Go package is not released yet, so `go get` does not work yet. Build it from a checkout of the repository:

```sh
git clone https://github.com/ricemath/ricemath-knots
cd ricemath-knots/go
go build ./...
```

To use the package in your own module, make a Go workspace that holds your module and the checkout. Replace the path with the path of your checkout:

```sh
go work init .
go work use /path/to/ricemath-knots/go
```

Then `import knots "ricemath.com/knots"` works in your module.

- **Go version:** Go 1.24 or later.
- **Dependencies:** none. The package needs no cgo and no other module.
- **Platforms:** The tests run on Linux (amd64). The package also builds for linux/arm64, darwin/arm64, windows/amd64, js/wasm and linux/s390x.
- **Import line:** `import knots "ricemath.com/knots"`

## Quick start

This program gets a result. It builds the closure of a braid with three crossings (a trefoil knot) and prints its Alexander polynomial. Run it from your module with `go run .`.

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

This program shows an error. It asks for the linking number of loop 0 and loop 1, but the diagram has only one loop.

```go
package main

import (
	"errors"
	"fmt"

	knots "ricemath.com/knots"
)

func main() {
	// A braid with one crossing has one loop, so loop number 1 does not exist.
	w, err := knots.NewBraidWord(2, []int8{1, 1, 1})
	if err != nil {
		panic(err)
	}
	pd, err := knots.BraidClosure(&w)
	if err != nil {
		panic(err)
	}
	_, err = knots.LinkingNumber(&pd, 0, 1)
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

Each function has its own section. The table is the index.

| Function | Details | Use |
|---|---|---|
| `ComponentCount` | [Details](#componentcount) | Tells you how many separate loops the diagram has. |
| `Writhe` | [Details](#writhe) | Tells you the sum of the signs of all crossings. |
| `LinkingNumber` | [Details](#linkingnumber) | Tells you how many times two loops of a link wind around each other. |
| `SeifertCircleCount` | [Details](#seifertcirclecount) | Tells you how many circles you get when you smooth every crossing along the direction of the string. |
| `BraidClosure` | [Details](#braidclosure) | Turns a braid into the diagram of its closed loop. |
| `ExponentSum` | [Details](#exponentsum) | Tells you the number of positive letters minus the number of negative letters of a braid word. |
| `HandleReduce` | [Details](#handlereduce) | Makes a braid word shorter without a change of the braid. |
| `IsTrivialBraid` | [Details](#istrivialbraid) | Tells you if a braid does nothing, so that it is the same as no crossings at all. |
| `BraidsEqual` | [Details](#braidsequal) | Tells you if two braid words give the same braid, even when they look different. |
| `SigmaCompare` | [Details](#sigmacompare) | Tells you which of two braids is smaller in the Dehornoy order. |
| `BurauMatrix` | [Details](#buraumatrix) | Gives you the Burau matrix of a braid: a table of polynomials that describes the braid. |
| `AlexanderPolynomial` | [Details](#alexanderpolynomial) | Gives you the Alexander polynomial, a formula that is the same for the same knot. |
| `ConwayPolynomial` | [Details](#conwaypolynomial) | Gives you the Conway polynomial, the same knot formula in another letter. |
| `KnotDeterminant` | [Details](#knotdeterminant) | Gives you one whole number of a knot. |
| `ArfInvariant` | [Details](#arfinvariant) | Tells you the Arf invariant of a knot: 0 or 1. |
| `KauffmanBracket` | [Details](#kauffmanbracket) | Gives you the Kauffman bracket, a raw formula that you make from the diagram. |
| `JonesPolynomial` | [Details](#jonespolynomial) | Gives you the Jones polynomial, a well known knot formula. |
| `HomflyPolynomial` | [Details](#homflypolynomial) | Gives you the HOMFLY-PT polynomial, a formula with two letters. |
| `BraidIndexLowerBound` | [Details](#braidindexlowerbound) | Tells you the least number of strands that a braid needs to make this knot. |
| `IsAlternating` | [Details](#isalternating) | Tells you if the string goes over, under, over, under all along each loop. |
| `KinkCount` | [Details](#kinkcount) | Tells you how many small twists a diagram has. |
| `RemoveKinks` | [Details](#removekinks) | Removes all small twists from a diagram. |
| `Mirror` | [Details](#mirror) | Gives you the mirror image of a diagram. |
| `IsPlusAdequate` | [Details](#isplusadequate) | Tells you if a diagram passes the plus adequacy test. |
| `IsMinusAdequate` | [Details](#isminusadequate) | Tells you if a diagram passes the minus adequacy test. |
| `AllAStateCircles` | [Details](#allastatecircles) | Tells you how many circles you get when you smooth every crossing the A way. |
| `AllBStateCircles` | [Details](#allbstatecircles) | Tells you how many circles you get when you smooth every crossing the B way. |
| `FoxColoringCount` | [Details](#foxcoloringcount) | Tells you how many ways you can colour the edges with numbers modulo a prime so that the colour rule holds at each crossing. |
| `FoxColoringCountMod` | [Details](#foxcoloringcountmod) | Tells you the same count for any modulus, not only a prime. |
| `IsFoxColorable` | [Details](#isfoxcolorable) | Tells you if a diagram has a colouring with at least two different colours modulo `n`. |
| `IsTricolorable` | [Details](#istricolorable) | Tells you if a diagram can be coloured with three colours and at least two different colours. |

Build the inputs with these functions. A `PdCode` is a checked list of crossings. A `BraidWord` is a checked list of signed letters.

- `NewPdCode(crossings [][4]uint8) (PdCode, error)`: build a `PdCode` from a list of crossings. Each crossing has four edge labels.
- `PdCodeFromOriented(roles []Roles) (PdCode, error)`: build a `PdCode` from the roles of each crossing.
- `PdCodeUnknot() PdCode`: the diagram of one circle with no crossing.
- `NewBraidWord(strands int, letters []int8) (BraidWord, error)`: build a `BraidWord` from 2 to 16 strands and 0 to 64 signed letters.

### `ComponentCount`

**In plain words:** Tells you how many separate loops the diagram has. You need it to know if you have a knot (one loop) or a link (more loops).

- **Call:**

```go
func ComponentCount(pd *PdCode) int
```

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `pd` | `*PdCode` | none (dimensionless) | The diagram, as a PD code (a checked list of crossings). | 0 to 64 crossings |

- **Result:** `int`. A whole number: the count of loops. The empty diagram gives 1 (the unknot).
- **Errors:** None. The function returns no `error`.

- **Example:**

```go
w, err := knots.NewBraidWord(2, []int8{1, 1, 1})
if err != nil {
	panic(err)
}
pd, err := knots.BraidClosure(&w)
if err != nil {
	panic(err)
}
fmt.Println(knots.ComponentCount(&pd))
```

```text
1
```

- **Method:** It follows each loop from edge to edge and counts the loops.

### `Writhe`

**In plain words:** Tells you the sum of the signs of all crossings. It shows how much the diagram twists. You need it to turn a bracket into a Jones polynomial.

- **Call:**

```go
func Writhe(pd *PdCode) int32
```

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `pd` | `*PdCode` | none (dimensionless) | The diagram, as a PD code (a checked list of crossings). | 0 to 64 crossings |

- **Result:** `int32`. A whole number (positive, zero or negative).
- **Errors:** None. The function returns no `error`.

- **Example:**

```go
w, err := knots.NewBraidWord(2, []int8{1, 1, 1})
if err != nil {
	panic(err)
}
pd, err := knots.BraidClosure(&w)
if err != nil {
	panic(err)
}
fmt.Println(knots.Writhe(&pd))
```

```text
3
```

- **Method:** It adds the sign of each crossing.

### `LinkingNumber`

**In plain words:** Tells you how many times two loops of a link wind around each other. You need it when a link has two or more loops.

- **Call:**

```go
func LinkingNumber(pd *PdCode, i, j int) (int32, error)
```

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `pd` | `*PdCode` | none (dimensionless) | The diagram, as a PD code (a checked list of crossings). | 0 to 64 crossings |
| `i` | `int` | none (dimensionless) | Number of the first loop. | 0 up to the loop count minus 1; not equal to `j` |
| `j` | `int` | none (dimensionless) | Number of the second loop. | 0 up to the loop count minus 1; not equal to `i` |

- **Result:** `int32`. A whole number: half the sum of the signs of the crossings between the two loops.
- **Errors:** The function returns an `error`. Test it with `errors.Is`, as the Errors section shows.
  - `knots.ErrInvalidInput`. Cause: `i` or `j` is not below the loop count, or `j` equals `i`. Correct: Give two different loop numbers, counted from 0, below the loop count.

- **Example:**

```go
w, err := knots.NewBraidWord(2, []int8{1, 1})
if err != nil {
	panic(err)
}
pd, err := knots.BraidClosure(&w)
if err != nil {
	panic(err)
}
n, err := knots.LinkingNumber(&pd, 0, 1)
if err != nil {
	panic(err)
}
fmt.Println(n)
```

```text
1
```

- **Method:** It adds the signs of the crossings that join loop `i` and loop `j`, and halves the sum.

### `SeifertCircleCount`

**In plain words:** Tells you how many circles you get when you smooth every crossing along the direction of the string. You need it for questions about the genus and the braid index.

- **Call:**

```go
func SeifertCircleCount(pd *PdCode) int
```

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `pd` | `*PdCode` | none (dimensionless) | The diagram, as a PD code (a checked list of crossings). | 0 to 64 crossings |

- **Result:** `int`. A whole number: the count of circles. The empty diagram gives 1.
- **Errors:** None. The function returns no `error`.

- **Example:**

```go
w, err := knots.NewBraidWord(2, []int8{1, 1, 1})
if err != nil {
	panic(err)
}
pd, err := knots.BraidClosure(&w)
if err != nil {
	panic(err)
}
fmt.Println(knots.SeifertCircleCount(&pd))
```

```text
2
```

- **Method:** It joins the edges that meet at each smoothed crossing and counts the groups.

### `BraidClosure`

**In plain words:** Turns a braid into the diagram of its closed loop. You need it when you have a braid and want a knot invariant.

- **Call:**

```go
func BraidClosure(b *BraidWord) (PdCode, error)
```

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `b` | `*BraidWord` | none (dimensionless) | The braid word. | 2 to 16 strands, 0 to 64 letters; each strand must take part in a letter |

- **Result:** `PdCode`. A PD code of the closure.
- **Errors:** The function returns an `error`. Test it with `errors.Is`, as the Errors section shows.
  - `knots.ErrInvalidInput`. Cause: A strand takes part in no letter. Correct: Use a braid word in which each strand has a letter next to it.

- **Example:**

```go
w, err := knots.NewBraidWord(2, []int8{1, 1, 1})
if err != nil {
	panic(err)
}
pd, err := knots.BraidClosure(&w)
if err != nil {
	panic(err)
}
fmt.Println(pd.CrossingCount(), pd.ComponentCount())
```

```text
3 1
```

- **Method:** It joins the top of each strand to its bottom and numbers the edges.

### `ExponentSum`

**In plain words:** Tells you the number of positive letters minus the number of negative letters of a braid word. You need it as a quick check of a braid.

- **Call:**

```go
func ExponentSum(b *BraidWord) int32
```

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `b` | `*BraidWord` | none (dimensionless) | The braid word. | 2 to 16 strands, 0 to 64 letters |

- **Result:** `int32`. A whole number from -64 to 64.
- **Errors:** None. The function returns no `error`.

- **Example:**

```go
w, err := knots.NewBraidWord(3, []int8{1, -2, 1})
if err != nil {
	panic(err)
}
fmt.Println(knots.ExponentSum(&w))
```

```text
1
```

- **Method:** It counts the letters by sign.

### `HandleReduce`

**In plain words:** Makes a braid word shorter without a change of the braid. You need it when you want a simpler word.

- **Call:**

```go
func HandleReduce(b *BraidWord) (result BraidWord, err error)
```

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `b` | `*BraidWord` | none (dimensionless) | The braid word. | 2 to 16 strands, 0 to 64 letters |

- **Result:** `BraidWord`. A new braid word with the same number of strands.
- **Errors:** The function returns an `error`. Test it with `errors.Is`, as the Errors section shows.
  - `knots.ErrNoValue`. Cause: The work needs more than 4096 letters, or the result has more than 64 letters. Correct: Use a shorter braid word.

- **Example:**

```go
w, err := knots.NewBraidWord(2, []int8{1, -1, 1})
if err != nil {
	panic(err)
}
r, err := knots.HandleReduce(&w)
if err != nil {
	panic(err)
}
fmt.Println(r.Letters())
```

```text
[1]
```

- **Method:** It uses Dehornoy handle reduction: it removes handles one at a time.

### `IsTrivialBraid`

**In plain words:** Tells you if a braid does nothing, so that it is the same as no crossings at all. You need it to test a long word.

- **Call:**

```go
func IsTrivialBraid(b *BraidWord) (bool, error)
```

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `b` | `*BraidWord` | none (dimensionless) | The braid word. | 2 to 16 strands, 0 to 64 letters |

- **Result:** `bool`. `true` when the braid is the identity, `false` when it is not.
- **Errors:** The function returns an `error`. Test it with `errors.Is`, as the Errors section shows.
  - `knots.ErrNoValue`. Cause: The work needs more than 4096 letters. Correct: Use a shorter braid word.

- **Example:**

```go
w, err := knots.NewBraidWord(2, []int8{1, -1})
if err != nil {
	panic(err)
}
ok, err := knots.IsTrivialBraid(&w)
if err != nil {
	panic(err)
}
fmt.Println(ok)
```

```text
true
```

- **Method:** It reduces the word by handle reduction and tests whether no letters stay.

### `BraidsEqual`

**In plain words:** Tells you if two braid words give the same braid, even when they look different. You need it to compare two words.

- **Call:**

```go
func BraidsEqual(a, b *BraidWord) (bool, error)
```

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `a` | `*BraidWord` | none (dimensionless) | The first braid word. | 2 to 16 strands, 0 to 64 letters |
| `b` | `*BraidWord` | none (dimensionless) | The second braid word. | same strand count as `a` |

- **Result:** `bool`. `true` when both words give the same braid.
- **Errors:** The function returns an `error`. Test it with `errors.Is`, as the Errors section shows.
  - `knots.ErrInvalidInput`. Cause: The two words have different strand counts. Correct: Give two words with the same strand count.
  - `knots.ErrNoValue`. Cause: The work needs more than 4096 letters. Correct: Use a shorter braid word.

- **Example:**

```go
w, err := knots.NewBraidWord(2, []int8{1, 1, -1})
if err != nil {
	panic(err)
}
v, err := knots.NewBraidWord(2, []int8{1})
if err != nil {
	panic(err)
}
ok, err := knots.BraidsEqual(&w, &v)
if err != nil {
	panic(err)
}
fmt.Println(ok)
```

```text
true
```

- **Method:** It reduces the word of `a` inverse followed by `b`, and tests whether the result is the identity.

### `SigmaCompare`

**In plain words:** Tells you which of two braids is smaller in the Dehornoy order. You need it to sort braids.

- **Call:**

```go
func SigmaCompare(a, b *BraidWord) (order int, err error)
```

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `a` | `*BraidWord` | none (dimensionless) | The first braid word. | 2 to 16 strands, 0 to 64 letters |
| `b` | `*BraidWord` | none (dimensionless) | The second braid word. | same strand count as `a` |

- **Result:** `int`: -1, 0 or 1. `Less`, `Equal` or `Greater`.
- **Errors:** The function returns an `error`. Test it with `errors.Is`, as the Errors section shows.
  - `knots.ErrInvalidInput`. Cause: The two words have different strand counts. Correct: Give two words with the same strand count.
  - `knots.ErrNoValue`. Cause: The work needs more than 4096 letters. Correct: Use a shorter braid word.

- **Example:**

```go
w, err := knots.NewBraidWord(2, []int8{1})
if err != nil {
	panic(err)
}
v, err := knots.NewBraidWord(2, []int8{1, 1})
if err != nil {
	panic(err)
}
order, err := knots.SigmaCompare(&w, &v)
if err != nil {
	panic(err)
}
fmt.Println(order)
```

```text
-1
```

- **Method:** It reduces `a` inverse followed by `b` and reads the sign of the first letter of the result.

### `BurauMatrix`

**In plain words:** Gives you the Burau matrix of a braid: a table of polynomials that describes the braid. You need it for algebra work on braids.

- **Call:**

```go
func BurauMatrix(b *BraidWord, out []LaurentPoly) (result int, err error)
```

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `b` | `*BraidWord` | none (dimensionless) | The braid word. | 2 to 16 strands, 0 to 64 letters |
| `out` | `[]LaurentPoly` | none (dimensionless) | The table that the function fills, row by row. | at least strands times strands entries |

- **Result:** `int`. The count of entries written. The table goes in `out`, row by row.
- **Errors:** The function returns an `error`. Test it with `errors.Is`, as the Errors section shows.
  - `knots.ErrInvalidInput`. Cause: `out` has fewer than strands times strands entries. Correct: Give a longer `out`.
  - `knots.ErrNoValue`. Cause: A coefficient or a polynomial is too large for its type. Correct: Use a shorter braid word. `out` can be partly written.

- **Example:**

```go
w, err := knots.NewBraidWord(2, []int8{1})
if err != nil {
	panic(err)
}
out := make([]knots.LaurentPoly, 4)
n, err := knots.BurauMatrix(&w, out)
if err != nil {
	panic(err)
}
fmt.Println(n)
for _, p := range out {
	low, _ := p.LowExponent()
	fmt.Println(low, p.Coefficients())
}
```

```text
4
0 [1 -1]
1 [1]
0 [1]
0 []
```

- **Method:** It multiplies one small matrix for each letter.

### `AlexanderPolynomial`

**In plain words:** Gives you the Alexander polynomial, a formula that is the same for the same knot. You need it to tell two knots apart.

- **Call:**

```go
func AlexanderPolynomial(pd *PdCode) (p LaurentPoly, err error)
```

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `pd` | `*PdCode` | none (dimensionless) | The diagram, as a PD code (a checked list of crossings). | 0 to 20 crossings; one loop only |

- **Result:** `LaurentPoly`. A Laurent polynomial in `t`. The unknot gives 1.
- **Errors:** The function returns an `error`. Test it with `errors.Is`, as the Errors section shows.
  - `knots.ErrInvalidInput`. Cause: The diagram is a link (more than one loop). Correct: Give a diagram of a knot, with one loop.
  - `knots.ErrInvalidInput`. Cause: The diagram has more than 20 crossings. Correct: Give a diagram with at most 20 crossings.
  - `knots.ErrNoValue`. Cause: A number is too large for its type. Correct: Use a smaller diagram.

- **Example:**

```go
w, err := knots.NewBraidWord(2, []int8{1, 1, 1})
if err != nil {
	panic(err)
}
pd, err := knots.BraidClosure(&w)
if err != nil {
	panic(err)
}
p, err := knots.AlexanderPolynomial(&pd)
if err != nil {
	panic(err)
}
low, _ := p.LowExponent()
fmt.Println(low, p.Coefficients())
```

```text
-1 [1 -1 1]
```

- **Method:** It builds the Alexander matrix, removes one row and one column, and takes the determinant exactly.

### `ConwayPolynomial`

**In plain words:** Gives you the Conway polynomial, the same knot formula in another letter. You need it when you want small whole numbers in front of the powers of `z`.

- **Call:**

```go
func ConwayPolynomial(pd *PdCode) (p LaurentPoly, err error)
```

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `pd` | `*PdCode` | none (dimensionless) | The diagram, as a PD code (a checked list of crossings). | 0 to 20 crossings; one loop only |

- **Result:** `LaurentPoly`. A polynomial in `z`. The unknot gives 1.
- **Errors:** The function returns an `error`. Test it with `errors.Is`, as the Errors section shows.
  - `knots.ErrInvalidInput`. Cause: The diagram is a link (more than one loop). Correct: Give a diagram of a knot, with one loop.
  - `knots.ErrInvalidInput`. Cause: The diagram has more than 20 crossings. Correct: Give a diagram with at most 20 crossings.
  - `knots.ErrNoValue`. Cause: A number is too large for its type, or the result has too many terms. Correct: Use a smaller diagram. The exact result cannot be stored.

- **Example:**

```go
w, err := knots.NewBraidWord(2, []int8{1, 1, 1})
if err != nil {
	panic(err)
}
pd, err := knots.BraidClosure(&w)
if err != nil {
	panic(err)
}
p, err := knots.ConwayPolynomial(&pd)
if err != nil {
	panic(err)
}
low, _ := p.LowExponent()
fmt.Println(low, p.Coefficients())
```

```text
0 [1 0 1]
```

- **Method:** It computes the Alexander polynomial and writes it in `z`.

### `KnotDeterminant`

**In plain words:** Gives you one whole number of a knot. You need it as a quick test: different numbers mean different knots.

- **Call:**

```go
func KnotDeterminant(pd *PdCode) (v uint64, err error)
```

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `pd` | `*PdCode` | none (dimensionless) | The diagram, as a PD code (a checked list of crossings). | 0 to 20 crossings; one loop only |

- **Result:** `uint64`. A whole number. The unknot gives 1.
- **Errors:** The function returns an `error`. Test it with `errors.Is`, as the Errors section shows.
  - `knots.ErrInvalidInput`. Cause: The diagram is a link (more than one loop). Correct: Give a diagram of a knot, with one loop.
  - `knots.ErrInvalidInput`. Cause: The diagram has more than 20 crossings. Correct: Give a diagram with at most 20 crossings.
  - `knots.ErrNoValue`. Cause: A number is too large for its type. Correct: Use a smaller diagram.

- **Example:**

```go
w, err := knots.NewBraidWord(2, []int8{1, 1, 1})
if err != nil {
	panic(err)
}
pd, err := knots.BraidClosure(&w)
if err != nil {
	panic(err)
}
d, err := knots.KnotDeterminant(&pd)
if err != nil {
	panic(err)
}
fmt.Println(d)
```

```text
3
```

- **Method:** It takes the absolute value of the Alexander polynomial at -1.

### `ArfInvariant`

**In plain words:** Tells you the Arf invariant of a knot: 0 or 1. You need it to tell apart some knots that other numbers do not separate.

- **Call:**

```go
func ArfInvariant(pd *PdCode) (uint8, error)
```

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `pd` | `*PdCode` | none (dimensionless) | The diagram, as a PD code (a checked list of crossings). | 0 to 20 crossings; one loop only |

- **Result:** `uint8`: 0 or 1. 0 or 1.
- **Errors:** The function returns an `error`. Test it with `errors.Is`, as the Errors section shows.
  - `knots.ErrInvalidInput`. Cause: The diagram is a link (more than one loop). Correct: Give a diagram of a knot, with one loop.
  - `knots.ErrInvalidInput`. Cause: The diagram has more than 20 crossings. Correct: Give a diagram with at most 20 crossings.
  - `knots.ErrNoValue`. Cause: A number is too large for its type. Correct: Use a smaller diagram.

- **Example:**

```go
w, err := knots.NewBraidWord(2, []int8{1, 1, 1})
if err != nil {
	panic(err)
}
pd, err := knots.BraidClosure(&w)
if err != nil {
	panic(err)
}
a, err := knots.ArfInvariant(&pd)
if err != nil {
	panic(err)
}
fmt.Println(a)
```

```text
1
```

- **Method:** It reads the coefficient of `z` squared in the Conway polynomial, modulo 2.

### `KauffmanBracket`

**In plain words:** Gives you the Kauffman bracket, a raw formula that you make from the diagram. You need it as the first step of the Jones polynomial.

- **Call:**

```go
func KauffmanBracket(pd *PdCode) (p LaurentPoly, err error)
```

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `pd` | `*PdCode` | none (dimensionless) | The diagram, as a PD code (a checked list of crossings). | 0 to 24 crossings; a link is allowed |

- **Result:** `LaurentPoly`. A Laurent polynomial in `A`. The unknot gives 1.
- **Errors:** The function returns an `error`. Test it with `errors.Is`, as the Errors section shows.
  - `knots.ErrInvalidInput`. Cause: The diagram has more than 24 crossings. Correct: Give a diagram with at most 24 crossings.
  - `knots.ErrNoValue`. Cause: A number is too large for its type, or the result has too many terms. Correct: Use a smaller diagram. The exact result cannot be stored.

- **Example:**

```go
w, err := knots.NewBraidWord(2, []int8{1, 1, 1})
if err != nil {
	panic(err)
}
pd, err := knots.BraidClosure(&w)
if err != nil {
	panic(err)
}
p, err := knots.KauffmanBracket(&pd)
if err != nil {
	panic(err)
}
low, _ := p.LowExponent()
fmt.Println(low, p.Coefficients())
```

```text
-7 [1 0 0 0 -1 0 0 0 0 0 0 0 -1]
```

- **Method:** It sums over all smoothings of all crossings. That is 2 to the power of the crossing count states.

### `JonesPolynomial`

**In plain words:** Gives you the Jones polynomial, a well known knot formula. You need it to tell a knot from its mirror image, and to tell many knots apart.

- **Call:**

```go
func JonesPolynomial(pd *PdCode) (p LaurentPoly, err error)
```

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `pd` | `*PdCode` | none (dimensionless) | The diagram, as a PD code (a checked list of crossings). | 0 to 24 crossings; a link is allowed |

- **Result:** `LaurentPoly`. A Laurent polynomial in `s`, where `s` squared is `t`. For a knot all powers are even.
- **Errors:** The function returns an `error`. Test it with `errors.Is`, as the Errors section shows.
  - `knots.ErrInvalidInput`. Cause: The diagram has more than 24 crossings. Correct: Give a diagram with at most 24 crossings.
  - `knots.ErrNoValue`. Cause: A number is too large for its type, or the result has too many terms. Correct: Use a smaller diagram. The exact result cannot be stored.

- **Example:**

```go
w, err := knots.NewBraidWord(2, []int8{1, 1, 1})
if err != nil {
	panic(err)
}
pd, err := knots.BraidClosure(&w)
if err != nil {
	panic(err)
}
p, err := knots.JonesPolynomial(&pd)
if err != nil {
	panic(err)
}
low, _ := p.LowExponent()
fmt.Println(low, p.Coefficients())
```

```text
2 [1 0 0 0 1 0 -1]
```

- **Method:** It computes the bracket and multiplies it by a factor that uses the writhe.

### `HomflyPolynomial`

**In plain words:** Gives you the HOMFLY-PT polynomial, a formula with two letters. It holds more than the Jones and Alexander formulas. You need it for a fine test of two knots.

- **Call:**

```go
func HomflyPolynomial(pd *PdCode) (p Poly2, err error)
```

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `pd` | `*PdCode` | none (dimensionless) | The diagram, as a PD code (a checked list of crossings). | 0 to 20 crossings; a link is allowed |

- **Result:** `Poly2`. A polynomial in `v` and `z` with exact whole coefficients. The powers of `v` run from -32 to 31, and the powers of `z` from -12 to 19.
- **Errors:** The function returns an `error`. Test it with `errors.Is`, as the Errors section shows.
  - `knots.ErrInvalidInput`. Cause: The diagram has more than 20 crossings. Correct: Give a diagram with at most 20 crossings.
  - `knots.ErrNoValue`. Cause: A coefficient is too large, or a power is outside the range of `v` (-32 to 31) or `z` (-12 to 19). Correct: Use a smaller diagram.

- **Example:**

```go
w, err := knots.NewBraidWord(2, []int8{1, 1, 1})
if err != nil {
	panic(err)
}
pd, err := knots.BraidClosure(&w)
if err != nil {
	panic(err)
}
p, err := knots.HomflyPolynomial(&pd)
if err != nil {
	panic(err)
}
fmt.Println(p.VRange())
fmt.Println(p.ZRange())
fmt.Println(p.Coefficient(2, 0), p.Coefficient(4, 0))
```

```text
2 4 true
0 2 true
2 -1
```

- **Method:** It uses the skein rule: it changes a crossing and smooths it, step by step.

### `BraidIndexLowerBound`

**In plain words:** Tells you the least number of strands that a braid needs to make this knot. The true number is this number or more. You need it to judge how complex a knot is.

- **Call:**

```go
func BraidIndexLowerBound(pd *PdCode) (int, error)
```

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `pd` | `*PdCode` | none (dimensionless) | The diagram, as a PD code (a checked list of crossings). | 0 to 20 crossings |

- **Result:** `int`. A whole number, at least 1. The unknot gives 1.
- **Errors:** The function returns an `error`. Test it with `errors.Is`, as the Errors section shows.
  - `knots.ErrInvalidInput`. Cause: The diagram has more than 20 crossings. Correct: Give a diagram with at most 20 crossings.
  - `knots.ErrNoValue`. Cause: The HOMFLY-PT polynomial does not fit its type. Correct: Use a smaller diagram.

- **Example:**

```go
w, err := knots.NewBraidWord(2, []int8{1, 1, 1})
if err != nil {
	panic(err)
}
pd, err := knots.BraidClosure(&w)
if err != nil {
	panic(err)
}
n, err := knots.BraidIndexLowerBound(&pd)
if err != nil {
	panic(err)
}
fmt.Println(n)
```

```text
2
```

- **Method:** It takes the width of the `v` powers of the HOMFLY-PT polynomial, halves it and adds 1.

### `IsAlternating`

**In plain words:** Tells you if the string goes over, under, over, under all along each loop. You need it because alternating knots have simpler rules.

- **Call:**

```go
func IsAlternating(pd *PdCode) bool
```

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `pd` | `*PdCode` | none (dimensionless) | The diagram, as a PD code (a checked list of crossings). | 0 to 64 crossings |

- **Result:** `bool`. `true` or `false`. The empty diagram gives `true`.
- **Errors:** None. The function returns no `error`.

- **Example:**

```go
w, err := knots.NewBraidWord(2, []int8{1, 1, 1})
if err != nil {
	panic(err)
}
pd, err := knots.BraidClosure(&w)
if err != nil {
	panic(err)
}
fmt.Println(knots.IsAlternating(&pd))
```

```text
true
```

- **Method:** It follows each loop and checks that each crossing swaps over and under.

### `KinkCount`

**In plain words:** Tells you how many small twists a diagram has. You need it to see if you can make the diagram simpler.

- **Call:**

```go
func KinkCount(pd *PdCode) int
```

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `pd` | `*PdCode` | none (dimensionless) | The diagram, as a PD code (a checked list of crossings). | 0 to 64 crossings |

- **Result:** `int`. A whole number.
- **Errors:** None. The function returns no `error`.

- **Example:**

```go
w, err := knots.NewBraidWord(2, []int8{1})
if err != nil {
	panic(err)
}
pd, err := knots.BraidClosure(&w)
if err != nil {
	panic(err)
}
fmt.Println(knots.KinkCount(&pd))
```

```text
1
```

- **Method:** It looks for a crossing whose two edges join each other.

### `RemoveKinks`

**In plain words:** Removes all small twists from a diagram. You need it as a first step, because a diagram with fewer crossings runs faster in the other functions.

- **Call:**

```go
func RemoveKinks(pd *PdCode) (PdCode, int, error)
```

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `pd` | `*PdCode` | none (dimensionless) | The diagram, as a PD code (a checked list of crossings). | 0 to 64 crossings |

- **Result:** `PdCode` and `int`. A pair: the new diagram and the count of kinks that it removed.
- **Errors:** The function returns an `error`. Test it with `errors.Is`, as the Errors section shows.
  - An `error`. Cause: A smoothing in the work does not give a valid diagram. Correct: Check the diagram. Read the error text to find the cause.

- **Example:**

```go
w, err := knots.NewBraidWord(2, []int8{1})
if err != nil {
	panic(err)
}
pd, err := knots.BraidClosure(&w)
if err != nil {
	panic(err)
}
r, circles, err := knots.RemoveKinks(&pd)
if err != nil {
	panic(err)
}
fmt.Println(r.CrossingCount(), circles)
```

```text
0 0
```

- **Method:** It smooths the crossing of each kink, one at a time, until none is left.

### `Mirror`

**In plain words:** Gives you the mirror image of a diagram. You need it to test if a knot is the same as its mirror image.

- **Call:**

```go
func Mirror(pd *PdCode) PdCode
```

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `pd` | `*PdCode` | none (dimensionless) | The diagram, as a PD code (a checked list of crossings). | 0 to 64 crossings |

- **Result:** `PdCode`. A new PD code with each crossing changed from over to under. The labels stay.
- **Errors:** None. The function returns no `error`.

- **Example:**

```go
w, err := knots.NewBraidWord(2, []int8{1, 1, 1})
if err != nil {
	panic(err)
}
pd, err := knots.BraidClosure(&w)
if err != nil {
	panic(err)
}
m := knots.Mirror(&pd)
fmt.Println(knots.Writhe(&pd), knots.Writhe(&m))
```

```text
3 -3
```

- **Method:** It swaps the over and under strand at each crossing.

### `IsPlusAdequate`

**In plain words:** Tells you if a diagram passes the plus adequacy test. A diagram that passes it shows its crossing count in the Jones polynomial. You need it to know how good a diagram is.

- **Call:**

```go
func IsPlusAdequate(pd *PdCode) bool
```

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `pd` | `*PdCode` | none (dimensionless) | The diagram, as a PD code (a checked list of crossings). | 0 to 64 crossings |

- **Result:** `bool`. `true` or `false`.
- **Errors:** None. The function returns no `error`.

- **Example:**

```go
w, err := knots.NewBraidWord(2, []int8{1, 1, 1})
if err != nil {
	panic(err)
}
pd, err := knots.BraidClosure(&w)
if err != nil {
	panic(err)
}
fmt.Println(knots.IsPlusAdequate(&pd))
```

```text
true
```

- **Method:** It smooths each crossing the A way, and tests that the two arcs at each crossing lie on different circles.

### `IsMinusAdequate`

**In plain words:** Tells you if a diagram passes the minus adequacy test. It is the same test with the other smoothing. You need it together with `is_plus_adequate`.

- **Call:**

```go
func IsMinusAdequate(pd *PdCode) bool
```

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `pd` | `*PdCode` | none (dimensionless) | The diagram, as a PD code (a checked list of crossings). | 0 to 64 crossings |

- **Result:** `bool`. `true` or `false`.
- **Errors:** None. The function returns no `error`.

- **Example:**

```go
w, err := knots.NewBraidWord(2, []int8{1, 1, 1})
if err != nil {
	panic(err)
}
pd, err := knots.BraidClosure(&w)
if err != nil {
	panic(err)
}
fmt.Println(knots.IsMinusAdequate(&pd))
```

```text
true
```

- **Method:** It smooths each crossing the B way, and tests that the two arcs at each crossing lie on different circles.

### `AllAStateCircles`

**In plain words:** Tells you how many circles you get when you smooth every crossing the A way. You need it for the adequacy tests and for the width of the bracket.

- **Call:**

```go
func AllAStateCircles(pd *PdCode) int
```

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `pd` | `*PdCode` | none (dimensionless) | The diagram, as a PD code (a checked list of crossings). | 0 to 64 crossings |

- **Result:** `int`. A whole number. The empty diagram gives 1.
- **Errors:** None. The function returns no `error`.

- **Example:**

```go
w, err := knots.NewBraidWord(2, []int8{1, 1, 1})
if err != nil {
	panic(err)
}
pd, err := knots.BraidClosure(&w)
if err != nil {
	panic(err)
}
fmt.Println(knots.AllAStateCircles(&pd))
```

```text
2
```

- **Method:** It joins the edges of each smoothing and counts the groups.

### `AllBStateCircles`

**In plain words:** Tells you how many circles you get when you smooth every crossing the B way. You need it together with `all_a_state_circles`.

- **Call:**

```go
func AllBStateCircles(pd *PdCode) int
```

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `pd` | `*PdCode` | none (dimensionless) | The diagram, as a PD code (a checked list of crossings). | 0 to 64 crossings |

- **Result:** `int`. A whole number. The empty diagram gives 1.
- **Errors:** None. The function returns no `error`.

- **Example:**

```go
w, err := knots.NewBraidWord(2, []int8{1, 1, 1})
if err != nil {
	panic(err)
}
pd, err := knots.BraidClosure(&w)
if err != nil {
	panic(err)
}
fmt.Println(knots.AllBStateCircles(&pd))
```

```text
3
```

- **Method:** It joins the edges of each smoothing and counts the groups.

### `FoxColoringCount`

**In plain words:** Tells you how many ways you can colour the edges with numbers modulo a prime so that the colour rule holds at each crossing. You need it to tell knots apart.

- **Call:**

```go
func FoxColoringCount(pd *PdCode, p uint32) (*big.Int, error)
```

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `pd` | `*PdCode` | none (dimensionless) | The diagram, as a PD code (a checked list of crossings). | 0 to 64 crossings |
| `p` | `uint32` | none (dimensionless) | The number of colours. | a prime from 2 to 65535 |

- **Result:** `*big.Int`. A whole number. It includes the colourings that use one colour only. The unknot gives `p`.
- **Errors:** The function returns an `error`. Test it with `errors.Is`, as the Errors section shows.
  - `knots.ErrInvalidInput`. Cause: `p` is not a prime below 65536. Correct: Give a prime from 2 to 65535.
  - `knots.ErrNoValue`. Cause: The count does not fit 128 bits. Correct: Use a smaller diagram.

- **Example:**

```go
w, err := knots.NewBraidWord(2, []int8{1, 1, 1})
if err != nil {
	panic(err)
}
pd, err := knots.BraidClosure(&w)
if err != nil {
	panic(err)
}
n, err := knots.FoxColoringCount(&pd, 3)
if err != nil {
	panic(err)
}
fmt.Println(n)
```

```text
9
```

- **Method:** It solves the colour rule as a set of linear equations modulo `p`.

### `FoxColoringCountMod`

**In plain words:** Tells you the same count for any modulus, not only a prime. You need it when you work modulo 4, 6 or 9.

- **Call:**

```go
func FoxColoringCountMod(pd *PdCode, n uint32) (*big.Int, error)
```

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `pd` | `*PdCode` | none (dimensionless) | The diagram, as a PD code (a checked list of crossings). | 0 to 64 crossings |
| `n` | `uint32` | none (dimensionless) | The number of colours. | a whole number from 2 to 65535 |

- **Result:** `*big.Int`. A whole number. It includes the colourings that use one colour only. The unknot gives `n`.
- **Errors:** The function returns an `error`. Test it with `errors.Is`, as the Errors section shows.
  - `knots.ErrInvalidInput`. Cause: `n` is outside the range 2 to 65535. Correct: Give `n` from 2 to 65535.
  - `knots.ErrNoValue`. Cause: The count does not fit 128 bits. Correct: Use a smaller diagram.

- **Example:**

```go
w, err := knots.NewBraidWord(2, []int8{1, 1, 1})
if err != nil {
	panic(err)
}
pd, err := knots.BraidClosure(&w)
if err != nil {
	panic(err)
}
n, err := knots.FoxColoringCountMod(&pd, 6)
if err != nil {
	panic(err)
}
fmt.Println(n)
```

```text
18
```

- **Method:** It reduces the equations for each prime power of `n` and combines the results.

### `IsFoxColorable`

**In plain words:** Tells you if a diagram has a colouring with at least two different colours modulo `n`. You need it for a quick yes or no.

- **Call:**

```go
func IsFoxColorable(pd *PdCode, n uint32) (bool, error)
```

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `pd` | `*PdCode` | none (dimensionless) | The diagram, as a PD code (a checked list of crossings). | 0 to 64 crossings |
| `n` | `uint32` | none (dimensionless) | The number of colours. | a whole number from 2 to 65535 |

- **Result:** `bool`. `true` or `false`.
- **Errors:** The function returns an `error`. Test it with `errors.Is`, as the Errors section shows.
  - `knots.ErrInvalidInput`. Cause: `n` is outside the range 2 to 65535. Correct: Give `n` from 2 to 65535.

- **Example:**

```go
w, err := knots.NewBraidWord(2, []int8{1, 1, 1})
if err != nil {
	panic(err)
}
pd, err := knots.BraidClosure(&w)
if err != nil {
	panic(err)
}
ok, err := knots.IsFoxColorable(&pd, 5)
if err != nil {
	panic(err)
}
fmt.Println(ok)
```

```text
false
```

- **Method:** It compares the number of colourings with the number of one-colour ones.

### `IsTricolorable`

**In plain words:** Tells you if a diagram can be coloured with three colours and at least two different colours. You need it to prove that a knot is not the unknot.

- **Call:**

```go
func IsTricolorable(pd *PdCode) bool
```

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `pd` | `*PdCode` | none (dimensionless) | The diagram, as a PD code (a checked list of crossings). | 0 to 64 crossings |

- **Result:** `bool`. `true` or `false`.
- **Errors:** None. The function returns no `error`.

- **Example:**

```go
w, err := knots.NewBraidWord(2, []int8{1, 1, 1})
if err != nil {
	panic(err)
}
pd, err := knots.BraidClosure(&w)
if err != nil {
	panic(err)
}
fmt.Println(knots.IsTricolorable(&pd))
```

```text
true
```

- **Method:** It checks for a colouring modulo 3 that is not constant.

## Errors

A function that can fail returns a value and an error. Test the error with `errors.Is` and one of these two values:

- `knots.ErrInvalidInput`: you gave an input that breaks a rule. Correct the input.
- `knots.ErrNoValue`: the input is valid, but the exact result does not fit the checked limits. Use a smaller input.

To read the fields, use `errors.As` with `*knots.InvalidInputError` (fields `Name` and `Reason`) or `*knots.NoValueError` (field `Reason`). The error text is `invalid input {name}: {reason}` or `no value: {reason}`. The second quick start program shows both tests.

## Number types

- A count is an `int`. A sum of signs is an `int32`. A determinant is a `uint64`. An Arf invariant is a `uint8`.
- A count of colourings is a `*big.Int`. It is checked to fit 128 bits.
- A `LaurentPoly` holds at most 128 `int64` coefficients, with `int32` exponents. A zero polynomial has no exponent range.
- A `Poly2` holds `int64` coefficients for `v` from -32 to 31 and `z` from -12 to 19.
- PD labels are `uint8`. Braid letters are `int8`. A loop number or crossing number counts from 0.
- A result that does not fit gives `ErrNoValue`. The package never rounds.

## Accuracy

Every result is an exact whole number or an exact polynomial with whole coefficients. The package uses no floating-point numbers, so the largest error is 0. The tests compare the results of each function with exact tables made by separate Python programs. They compare whole numbers with `==`. Some calculations take a long time: the Kauffman bracket and the HOMFLY-PT polynomial have a cost that grows exponentially with the crossing count.

## Release notes

Newest first. The full list is in [CHANGELOG.md](https://github.com/ricemath/ricemath-knots/blob/main/CHANGELOG.md). The list for this package is in [go/CHANGELOG.md](https://github.com/ricemath/ricemath-knots/blob/main/go/CHANGELOG.md).

- **0.1.1:** The first Go version. It has the 31 functions of the Rust crate, and the types `PdCode`, `Roles`, `BraidWord`, `LaurentPoly` and `Poly2`. It is not released: the form of a release will be the git tag `go/v0.1.1`.

## Help

Ask a question or report a fault on the [issues page](https://github.com/ricemath/ricemath-knots/issues).

## Technical notes

- The package `ricemath.com/knots/cgo` (imported as `knotscgo`) calls the Rust library through the C library. It needs a C compiler and a build of `ricemath-knots-capi`. See [docs/go.md](https://github.com/ricemath/ricemath-knots/blob/main/docs/go.md).
- The Go checks run with `GOTOOLCHAIN=local GOPROXY=off GOWORK=off`. The gate runs `go build`, `go vet`, `gofumpt`, `goimports`, `staticcheck`, `golangci-lint` and the tests with the race detector. Run it from the repository root with `tools/gate.sh`.
- The tests replay the rows of the generated tables and compare exact results and errors. The examples on this page run in `go/pages_test.go`, which compares the printed output with the text block after each example.
- A release is the git tag `go/vX.Y.Z`. The version is the version of the Rust crate. Version 0 makes no stability promise.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-knots/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-knots/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
