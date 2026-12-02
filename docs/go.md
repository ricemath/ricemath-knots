# Go library

`go/` (package `knots`) ports the Rust crate using only the Go standard library.
It computes exact integers and integer polynomials from caller-given diagrams and braid words. It is unpublished.

## Status

| Part | Work | Status |
|---:|---|---|
| 1 | Module, errors and fixture reader | Done |
| 2 | Diagram and braid types | Done |
| 3 | Polynomial types | Done |
| 4 | Replay helper, Alexander, Conway, determinant, Arf and braids | Done |
| 5 | Fox colorings | Done |
| 6 | Handle reduction, Burau matrix, diagram functions, bracket and Jones | Done |
| 7 | HOMFLY-PT and diagram moves; all 31 functions ported | Done |
| 8 | This document, checked examples and README link | Done |
| 9 | cgo package | Done |

## Use

Use Go 1.24 or newer; no third-party module or C compiler is required.
The unpublished module is `github.com/ricemath/ricemath-knots-rust/go`, package `knots`.
From a clone beside your application, add this to your application's `go.mod` (adjust the local path):

```go
require github.com/ricemath/ricemath-knots-rust/go v0.0.0

replace github.com/ricemath/ricemath-knots-rust/go => ../ricemath-knots-rust/go
```

Import the module as `knots`. Construct validated inputs with `NewPdCode`, `PdCodeFromOriented` or
`NewBraidWord`; `PdCodeUnknot` represents one circle without crossings.

## API

All quantities are dimensionless. Component and crossing indices start at zero; edge labels start at one.
Fallible functions return a value and `error`; `RemoveKinks` and `Smoothed` also return an extra circle count.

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

Shared types and constructors map as follows.

| Rust type or member | Go name |
|---|---|
| `PdCode` | `PdCode` |
| `PdCode::new`, `unknot`, `from_oriented` | `NewPdCode`, `PdCodeUnknot`, `PdCodeFromOriented` |
| `Roles` | `Roles` |
| `Roles` fields `under_in`, `under_out`, `over_in`, `over_out`, `positive` | `UnderIn`, `UnderOut`, `OverIn`, `OverOut`, `Positive` |
| `BraidWord` | `BraidWord` |
| `BraidWord::new` | `NewBraidWord` |
| `LaurentPoly` | `LaurentPoly` |
| `LaurentPoly::zero`, `one`, `monomial`, `from_coefficients` | `LaurentPolyZero`, `LaurentPolyOne`, `LaurentPolyMonomial`, `LaurentPolyFromCoefficients` |
| `Poly2` | `Poly2` |
| `Poly2::zero`, `one`, `add_term`, `checked_add` | `Poly2Zero`, `Poly2One`, `AddTerm`, `CheckedAdd` |
| `Error` | Built-in `error` interface |
| `Error::InvalidInput { name, reason }` | `*InvalidInputError { Name, Reason }`, `ErrInvalidInput` |
| `Error::NoValue { reason }` | `*NoValueError { Reason }`, `ErrNoValue` |
| `core::cmp::Ordering` | `int` (-1, 0, 1) |

Rust `Option<T>` maps to `(T, bool)`. PD labels are `uint8`; braid letters are `int8`.
`LaurentPoly` holds at most 128 `int64` coefficients with `int32` exponents.
`Poly2` holds `int64` coefficients in v = -32..31, z = -12..19. Zero polynomials have no exponent range.

## Errors

Success returns nil. Classify errors, including wrapped errors, with `errors.Is(err, knots.ErrInvalidInput)`
or `errors.Is(err, knots.ErrNoValue)`. Read fields with `errors.As` targeting `*knots.InvalidInputError`
or `*knots.NoValueError`; the Example section demonstrates both checks for invalid input.
`InvalidInputError` has argument `Name` and `Reason`; `NoValueError` has `Reason` for arithmetic,
polynomial or work limits, including intermediate results. Error strings match Rust `Display`:

```text
invalid input {name}: {reason}
no value: {reason}
```

## Results

Go follows the Rust steps with matching integer widths and checked arithmetic. Neither API uses floats.
Rust `usize` maps to Go `int`; evaluation's `i128` and coloring counts' `u128` map to `*big.Int`,
checked against their 128-bit ranges. Overflow returns `ErrNoValue`. Go may allocate.
Go tests replay Rust's generated fixture rows, comparing exact results, errors and independent oracle values.
Bracket and HOMFLY-PT have exponential cost; input limits do not bound execution time.

## cgo package

The optional package `github.com/ricemath/ricemath-knots-rust/go/cgo` (package name `knotscgo`)
returns the Rust results through the C library. It uses the pure Go package's input, output and error
types. Build the static library from the repository root before building a Go application that imports it:

```sh
cargo build --release -p ricemath-knots-capi
```

A C compiler and `CGO_ENABLED=1` are required. The package links the static library at
`target/release/libricemath_knots_capi.a` and the host libraries `dl`, `pthread` and `m`.
Each call owns its output and error detail record; concurrent calls share no error state.
`errors.Is` and `errors.As` work with the same error types and input names as the pure Go package.
The package covers all 20 invariant functions exposed by the C header. Its package documentation
lists the 11 additional invariant functions available only in pure Go. With cgo disabled, only the
package documentation builds; the cgo functions are absent, so applications that import those
functions need their own cgo build tags or must choose pure Go.

One run of `cd go && go test -run '^$' -bench . -benchtime 1x ./cgo/` on
Intel(R) Xeon(R) CPU @ 2.80GHz gave:

| Benchmark | ns/op |
|---|---:|
| BenchmarkHomflyPolynomialGo | 48017 |
| BenchmarkHomflyPolynomialCgo | 209804 |
| BenchmarkAlexanderPolynomialGo | 12141 |
| BenchmarkAlexanderPolynomialCgo | 28182 |

Each benchmark uses the first successful row of its function in `exact.tsv`, the unknot.
These single-iteration measurements include call and result conversion costs and are not a throughput
prediction for larger diagrams. Choose pure Go by default for simpler builds, cross compilation,
and the full 31-function API. Choose cgo when the Rust implementation's results are required and
the native build and link requirements fit the application. Measure representative diagrams before
choosing a package for speed.

## Tests

Replays read `tests/fixtures/exact.tsv` and generated extensions `tests/data/adequacy.tsv`,
`tests/data/burau.tsv`, `tests/data/coloring_mod.tsv`, `tests/data/braid_index.tsv` and `tests/data/kinks.tsv`
(paths relative to the repository root). Arf tests check the Conway z^2 coefficient modulo two.
Fixtures come from oracle generators. Examples use each function's first successful row and the first
`linking_number` error row.

Run the full project gate from the repository root:

```sh
nice -n 10 tools/gate.sh
```

Go checks use local tools with `GOTOOLCHAIN=local GOPROXY=off GOWORK=off`. Equivalent commands:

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

The gate requires empty gofumpt/goimports output and no library `require` entries or `go.sum`.
It uses `go/.golangci.yml`; optional tools are skipped when absent. Without a C compiler, tests and
benchmarks run with `CGO_ENABLED=0` instead of the race detector. Cross builds compile without running tests.

## Example

Marked functions from [go/example_test.go](../go/example_test.go) follow. `go test` checks their `Output`
comments; `TestDocsGoHoldsTheExample` checks the Go blocks and combined output. Import `errors`, `fmt`
and the module as `knots`, as in that file. Integers print exactly, without discarded significant digits.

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
