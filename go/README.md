# knots

[![Go Reference](https://pkg.go.dev/badge/ricemath.com/knots.svg)](https://pkg.go.dev/ricemath.com/knots)

This package calculates knot and braid invariants from diagrams that you give. It uses exact integer arithmetic. It is a port of the Rust crate of this repository.

## Install

```sh
go get ricemath.com/knots@latest
```

Use Go 1.24 or later. The package needs no cgo and no other module.

## Example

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

## Functions

| Function or type | Use |
|---|---|
| `ComponentCount` | Component count of a diagram |
| `Writhe` | Signed crossing sum |
| `LinkingNumber` | Linking number of two components |
| `BraidClosure` | Oriented diagram of a braid closure |
| `ExponentSum` | Sum of the letter signs of a braid word |
| `KauffmanBracket` | Kauffman bracket, at most 24 crossings |
| `JonesPolynomial` | Jones polynomial in s = t^(1/2), at most 24 crossings |
| `AllAStateCircles`, `AllBStateCircles` | Circle count of the all-A or all-B smoothing |
| `IsPlusAdequate`, `IsMinusAdequate` | Adequacy of a diagram |
| `AlexanderPolynomial` | Alexander polynomial of a knot, at most 20 crossings |
| `ConwayPolynomial` | Conway polynomial of a knot |
| `KnotDeterminant` | Absolute Alexander value at t = -1 |
| `ArfInvariant` | Arf invariant of a knot |
| `HomflyPolynomial` | HOMFLY-PT polynomial, at most 20 crossings |
| `BraidIndexLowerBound` | Lower bound of the braid index |
| `HandleReduce` | Handle reduction of a braid word |
| `IsTrivialBraid`, `BraidsEqual`, `SigmaCompare` | Braid tests and Dehornoy order |
| `BurauMatrix` | Burau matrix of a braid word |
| `FoxColoringCount`, `FoxColoringCountMod` | Count of Fox colorings |
| `IsTricolorable`, `IsFoxColorable` | Existence of a nonconstant coloring |
| `Mirror` | Diagram with every crossing switched |
| `SeifertCircleCount` | Seifert circle count |
| `IsAlternating` | Alternation of a diagram |
| `KinkCount`, `RemoveKinks` | Count and removal of kinks |
| `PdCode`, `Roles`, `BraidWord`, `LaurentPoly`, `Poly2` | Types of the package |

## Errors

A function that can fail returns a value and an error. Use `errors.Is` with `knots.ErrInvalidInput` or `knots.ErrNoValue`. Use `errors.As` with `*knots.InvalidInputError` or `*knots.NoValueError` to read the fields. The error text is `invalid input {name}: {reason}` or `no value: {reason}`.

## Accuracy

Every result is exact. The package uses no floating-point numbers. A result that does not fit the checked integer limits returns `ErrNoValue`. The tests replay the generated fixture rows of the Rust crate and compare exact values. Bracket and HOMFLY-PT calculations have exponential cost.

## Versions

A release is the git tag `go/vX.Y.Z`. The version is the version of the Rust crate. Version v0 makes no stability promise. See [CHANGELOG.md](CHANGELOG.md).

## Documentation

- https://pkg.go.dev/ricemath.com/knots
- https://github.com/ricemath/ricemath-knots/blob/HEAD/docs/go.md

## Licence

MIT OR Apache-2.0. See [LICENSE-MIT](LICENSE-MIT) and [LICENSE-APACHE](LICENSE-APACHE).
