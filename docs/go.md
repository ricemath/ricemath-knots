# Go library

`go/` is a pure Go port of the Rust crate, with package name `knots`.
It computes exact integers and integer polynomials from caller-given diagrams
and braid words. It uses only the Go standard library and is unpublished.

## Status

| Part | Work | Status |
|---:|---|---|
| 1 | Module, errors and fixture reader | Done |
| 2 | Diagram, braid and polynomial types | Done |
| 3 | Components, writhe, linking and braid closure | Done |
| 4 | Bracket, Jones and adequacy | Done |
| 5 | Alexander, Conway, determinant and Arf invariant | Done |
| 6 | Handle reduction, Burau matrix and Fox colorings | Done |
| 7 | HOMFLY-PT and diagram moves; all 31 functions ported | Done |
| 8 | This document, checked examples and README link | Done |
| 9 | cgo package | Planned |

## Use

Go 1.24 or newer is required. The module path is
`github.com/ricemath/ricemath-knots-rust/go`; import it as package `knots`.
No third-party module or C compiler is needed to use the pure Go package.
The module is not published. From a clone beside your application, add these
lines to your application's `go.mod` (adjust the local path):

```go
require github.com/ricemath/ricemath-knots-rust/go v0.0.0

replace github.com/ricemath/ricemath-knots-rust/go => ../ricemath-knots-rust/go
```

Then import it in Go source:

```go
import "github.com/ricemath/ricemath-knots-rust/go"
```

Construct diagrams with `NewPdCode` or `PdCodeFromOriented`, and braid words
with `NewBraidWord`. Use validated values for subsequent calls. `PdCodeUnknot`
represents one circle with no crossings. Links with crossing-free components
are not represented. A zero `PdCode` is the unknot; a zero `BraidWord` is not
a validated braid.

## API

All quantities are dimensionless: counts, indices, coefficients and polynomial
variables have no physical units. Component and crossing indices start at zero;
edge labels start at one. Fallible functions return a value and `error`;
`RemoveKinks` and `Smoothed` also return an extra circle count.

| Rust function | Go function | Result or convention |
|---|---|---|
| `component_count` | `ComponentCount` | Component count; unknot has one |
| `writhe` | `Writhe` | Signed crossing sum, `int32` |
| `linking_number` | `LinkingNumber` | Half the signed crossing sum between distinct components, `int32` |
| `braid_closure` | `BraidClosure` | Oriented `PdCode`; every strand position must participate |
| `exponent_sum` | `ExponentSum` | Sum of letter signs, `int32` |
| `kauffman_bracket` | `KauffmanBracket` | `LaurentPoly` in A, unknot normalized to one; at most 24 crossings |
| `jones_polynomial` | `JonesPolynomial` | `LaurentPoly` in s = t^(1/2); at most 24 crossings |
| `all_a_state_circles` | `AllAStateCircles` | Circle count for all A smoothings |
| `all_b_state_circles` | `AllBStateCircles` | Circle count for all B smoothings |
| `is_plus_adequate` | `IsPlusAdequate` | All-A adequacy, `bool` |
| `is_minus_adequate` | `IsMinusAdequate` | All-B adequacy, `bool` |
| `alexander_polynomial` | `AlexanderPolynomial` | Symmetric `LaurentPoly` in t, value one at t = 1; knots only, at most 20 crossings |
| `conway_polynomial` | `ConwayPolynomial` | `LaurentPoly` in z = t^(1/2) - t^(-1/2); same knot and crossing limits |
| `knot_determinant` | `KnotDeterminant` | Absolute Alexander value at t = -1, `uint64`; same limits |
| `arf_invariant` | `ArfInvariant` | Conway z^2 coefficient modulo two, `uint8`; same limits |
| `homfly_polynomial` | `HomflyPolynomial` | `Poly2` in v,z; v^-1 P(L+) - v P(L-) = z P(L0); at most 20 crossings |
| `braid_index_lower_bound` | `BraidIndexLowerBound` | Half the HOMFLY-PT v span plus one; same crossing limit |
| `handle_reduce` | `HandleReduce` | Reduced `BraidWord`, at most 64 output letters; not a canonical normal form |
| `is_trivial_braid` | `IsTrivialBraid` | Whether reduction is empty, `bool` |
| `braids_equal` | `BraidsEqual` | Equality for matching strand counts, `bool` |
| `sigma_compare` | `SigmaCompare` | Dehornoy order as `int`: -1, 0, 1 |
| `burau_matrix` | `BurauMatrix` | Writes row-major `[]LaurentPoly` in t, returns strands squared; output may be partly written on error |
| `fox_coloring_count` | `FoxColoringCount` | Count including constant colorings, `*big.Int`, prime p below 2^16 |
| `is_tricolorable` | `IsTricolorable` | Nonconstant Fox 3-coloring exists, `bool` |
| `fox_coloring_count_mod` | `FoxColoringCountMod` | Count modulo n including constant colorings, `*big.Int`, 2 <= n < 2^16 |
| `is_fox_colorable` | `IsFoxColorable` | Nonconstant coloring modulo n exists, `bool`; same modulus limits |
| `mirror` | `Mirror` | `PdCode` with every crossing switched, labels preserved |
| `seifert_circle_count` | `SeifertCircleCount` | Circle count after oriented smoothing |
| `is_alternating` | `IsAlternating` | Alternation of this diagram, `bool` |
| `kink_count` | `KinkCount` | Number of removable kinks |
| `remove_kinks` | `RemoveKinks` | Diagram after successive kink removal and extra crossing-free circle count |

The shared types and their constructors and methods map as follows.
Go methods use the same receiver type as their Rust counterparts.

| Rust type or member | Go name |
|---|---|
| `PdCode` | `PdCode` |
| `PdCode::new`, `unknot`, `from_oriented` | `NewPdCode`, `PdCodeUnknot`, `PdCodeFromOriented` |
| `PdCode::crossings`, `crossing_count`, `edge_count` | `Crossings`, `CrossingCount`, `EdgeCount` |
| `PdCode::component_count`, `component_of`, `next_edge` | `ComponentCount`, `ComponentOf`, `NextEdge` |
| `PdCode::roles`, `sign`, `switched`, `smoothed` | `Roles`, `Sign`, `Switched`, `Smoothed` |
| `Roles` | `Roles` |
| `Roles` fields `under_in`, `under_out`, `over_in`, `over_out`, `positive` | `UnderIn`, `UnderOut`, `OverIn`, `OverOut`, `Positive` |
| `Roles::tuple`, `switched` | `Tuple`, `Switched` |
| `BraidWord` | `BraidWord` |
| `BraidWord::new` | `NewBraidWord` |
| `BraidWord::strands`, `letters`, `len`, `is_empty`, `inverse` | `Strands`, `Letters`, `Len`, `IsEmpty`, `Inverse` |
| `LaurentPoly` | `LaurentPoly` |
| `LaurentPoly::zero`, `one`, `monomial`, `from_coefficients` | `LaurentPolyZero`, `LaurentPolyOne`, `LaurentPolyMonomial`, `LaurentPolyFromCoefficients` |
| `LaurentPoly::is_zero`, `low_exponent`, `high_exponent`, `coefficients`, `coefficient` | `IsZero`, `LowExponent`, `HighExponent`, `Coefficients`, `Coefficient` |
| `LaurentPoly::checked_add`, `checked_sub`, `checked_scale`, `checked_mul`, `shifted`, `evaluate` | `CheckedAdd`, `CheckedSub`, `CheckedScale`, `CheckedMul`, `Shifted`, `Evaluate` |
| `Poly2` | `Poly2` |
| `Poly2::zero`, `one`, `add_term`, `checked_add` | `Poly2Zero`, `Poly2One`, `AddTerm`, `CheckedAdd` |
| `Poly2::coefficient`, `is_zero`, `v_range`, `z_range` | `Coefficient`, `IsZero`, `VRange`, `ZRange` |
| `Error` | Built-in `error` interface |
| `Error::InvalidInput { name, reason }` | `*InvalidInputError { Name, Reason }`, `ErrInvalidInput` |
| `Error::NoValue { reason }` | `*NoValueError { Reason }`, `ErrNoValue` |
| `core::cmp::Ordering` | `int` (-1, 0, 1) |

Methods corresponding to Rust `Option<T>` return `(T, bool)` in Go.
PD tuples are `[4]uint8`, with edges counterclockwise from incoming under edge
a in `[a,b,c,d]`; c is outgoing under. Constructors check at most 64 crossings,
labels `1..=2n` occurring twice, planarity and consecutive oriented labels.
Braid letters are `int8`, with nonzero absolute value below the strand count;
there are 2 to 16 strands and at most 64 letters. Positive letters use the same
crossing convention as Rust `braid_closure`.

`LaurentPoly` stores a span of at most `LaurentTerms = 128` coefficients of
type `int64`. Exponents are `int32`. `Poly2` stores `int64` coefficients with
`Poly2VMin = -32`, `Poly2VMax = 31`, `Poly2ZMin = -12`, `Poly2ZMax = 19`.
Zero polynomials have no exponent range. Handle reduction has a work capacity
of `MaxWorkLetters = 4096`; the output word must still fit 64 letters.

## Errors

Success returns a nil error. The two sentinels are `ErrInvalidInput` and
`ErrNoValue`. Use `errors.Is(err, knots.ErrInvalidInput)` or
`errors.Is(err, knots.ErrNoValue)` to classify an error, including wrapped errors.
Use `errors.As` with a `*knots.InvalidInputError` or `*knots.NoValueError` target
to read its fields. The Example section shows both checks for invalid input.

`InvalidInputError` contains `Name` (the argument) and `Reason`.
`NoValueError` contains `Reason`: valid input can exceed arithmetic, polynomial
or work storage limits, including through an intermediate result.
Their error strings equal the Rust `Display` formats:

```text
invalid input {name}: {reason}
no value: {reason}
```

## Results

The Go functions follow the steps of the Rust code, with matching signed and
unsigned integer widths and checked arithmetic limits. There are no floats in
either API. Rust `usize` counts and indices map to Go `int`; Rust `i128` results
from polynomial evaluation and `u128` coloring counts map to `*big.Int`, checked
against the corresponding 128-bit range. Polynomial coefficients remain `int64`.
Overflow returns `ErrNoValue` rather than a wrapped integer.

The Go implementation may allocate, including for `math/big`; it does not share
the Rust crate's allocation-free guarantee. Bracket and HOMFLY-PT calculations
have exponential cost; input limits are not execution-time guarantees.
The Go tests replay the same generated fixture rows as the Rust tests and check
exact equality, including errors and the available independent oracle column.
No floating-point tolerance is used and no knot table data is shipped.

## Tests

Fixture replays read `tests/fixtures/exact.tsv` and the generated extension
files `tests/data/adequacy.tsv`, `tests/data/burau.tsv`,
`tests/data/coloring_mod.tsv`, `tests/data/braid_index.tsv` and
`tests/data/kinks.tsv`. Paths are relative to the repository root.
Arf tests use the Conway rows in `exact.tsv` to check the z^2 coefficient modulo two.
The fixtures come from the oracle generators; examples use the first successful
rows for their functions and the first `linking_number` error row.

Run the full project gate from the repository root:

```sh
nice -n 10 tools/gate.sh
```

The Go checks use local tools with `GOTOOLCHAIN=local GOPROXY=off GOWORK=off`.
From the repository root, the corresponding Go commands are:

```sh
cd go
go build ./...
go vet ./...
gofumpt -l .
goimports -l .
staticcheck ./...
golangci-lint run --config .golangci.yml ./...
CGO_ENABLED=1 go test -race -count=1 ./...
CGO_ENABLED=1 go test -run '^$' -bench . -benchtime 1x ./...
for pair in linux/arm64 darwin/arm64 windows/amd64 js/wasm linux/s390x; do
    CGO_ENABLED=0 GOOS="${pair%/*}" GOARCH="${pair#*/}" go build ./...
done
CGO_ENABLED=0 GOOS=linux GOARCH=s390x go vet ./...
```

The gate checks that gofumpt and goimports print no filenames, uses
`go/.golangci.yml` for golangci-lint, and rejects `require` entries or `go.sum`
in the library module. Optional tools are skipped when absent. The race detector
requires a C compiler; without one, the gate runs plain tests and benchmarks
with `CGO_ENABLED=0`. Cross builds include big-endian linux/s390x; these compile
the package but do not execute tests on those platforms.

Run the examples and document checks alone with:

```sh
cd go
go test -race -run 'Example|Docs' -v ./...
```

## Example

The marked functions in [go/example_test.go](../go/example_test.go) appear below.
Their `Output` comments are checked by `go test`; `TestDocsGoHoldsTheExample`
also checks these Go blocks and the combined output block. Import `errors`,
`fmt` and the module as `knots`, as in that file. Integers print exactly;
no significant digits are discarded.

```go
func ExampleAlexanderPolynomial() {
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

```go
func Example_errors() {
	// First linking_number error row in exact.tsv: t2_2, i=0, j=0.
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
	// Output:
	// invalid input: true
	// argument: j
	// reason: must be below the component count and differ from i
	// error: invalid input j: must be below the component count and differ from i
}
```

<!-- expected output of go/example_test.go -->
```text
Alexander (t): low=0 coeffs=[1]
invalid input: true
argument: j
reason: must be below the component count and differ from i
error: invalid input j: must be below the component count and differ from i
```
