# knots, for Swift

**Languages:** [Rust](https://github.com/ricemath/ricemath-knots/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-knots/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-knots/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-knots/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-knots/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-knots/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-knots/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-knots/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-knots/blob/main/docs/ada.md) | [Kotlin](https://github.com/ricemath/ricemath-knots/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-knots/blob/main/fortran/README.md) | [COBOL](https://github.com/ricemath/ricemath-knots/blob/main/cobol/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-knots/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-knots/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-knots/blob/main/docs/excel.md) | [PHP](https://github.com/ricemath/ricemath-knots/blob/main/php/README.md) | [Swift](https://github.com/ricemath/ricemath-knots/blob/main/swift/README.md) | [Visual Basic](https://github.com/ricemath/ricemath-knots/blob/main/vb/README.md) | [Blood](https://github.com/ricemath/ricemath-knots/blob/main/blood/README.md)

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

This package is for Swift 6 on Linux. The parts for iPhone and Mac are not in this release. The package is not on a package index: use it from the source.

1. Build the C library: `cargo build --release -p ricemath-knots-capi`. It makes the file `libricemath_knots_capi.so` in the folder `target/release`.
2. Add the `swift/` folder of this repository as a path dependency in your `Package.swift`:

```text
dependencies: [
    .package(path: "../ricemath-knots/swift"),
],
targets: [
    .executableTarget(
        name: "MyProgram",
        dependencies: [.product(name: "RiceMathKnots", package: "swift")]
    ),
]
```

3. Build and run with the folder of the C library on the link path and on the run path:

```sh
swift build -Xlinker -L -Xlinker /path/to/ricemath-knots/target/release -Xlinker -rpath -Xlinker /path/to/ricemath-knots/target/release
```

The package has no dependency and no `unsafeFlags`.

## An example

Save this as `main.swift` in an executable target. It is in `swift/Sources/RiceMathKnotsExample/main.swift` too.

```swift
import RiceMathKnots

let trefoil = PdCode(crossings: [[1, 5, 2, 4], [3, 1, 4, 6], [5, 3, 6, 2]])
do {
    let alexander = try alexanderPolynomial(trefoil)
    print("lowest power \(alexander.low), coefficients \(alexander.coeffs)")
    print("determinant \(try knotDeterminant(trefoil))")
    print("tricolorable \(try isTricolorable(trefoil))")
    _ = try writhe(PdCode(crossings: [[1, 2, 3, 9]]))
} catch let error as KnotsError {
    print("error \(error.kind) in \(error.field): \(error.reason)")
}
```

It prints:

```text
lowest power -1, coefficients [1, -1, 1]
determinant 3
tricolorable true
error invalidInput in crossings: a label is outside 1..=2n
```

## Types

- `PdCode`: a diagram. `PdCode(crossings:)` takes one array of four labels for each crossing. A result also has `signs`, one sign for each crossing.
- `Braid`: a braid word. `Braid(strands:letters:)`.
- `Laurent`: a polynomial with `low`, the lowest power, and `coeffs`, the coefficients from there up.
- `Poly2`: a polynomial in v and z. `coefficient(a, b)` gives the coefficient of v^a z^b.
- `RemovedKinks`: the result of `removeKinks`, with `diagram` and `circles`.
- `KnotsError` and `KnotsErrorKind`: the error of a call.

All result types are `Sendable` structs. The library has no real-number input or output, so there is no `Double` or `Float` form of a function. It has no call that gives a standard deviation, so there is no result with a note about one.

## How to read an error

A call that the library rejects throws `KnotsError`. The number codes of the C library never reach you. You get these:

- `kind`: `invalidInput` (an input is wrong), `noValue` (there is no result that fits), `nullPointer`, `panic` or `unknownError`.
- `argument`: the zero-based position of the argument that is wrong, or -1.
- `field` and `reason`: the name of the input and the reason in plain words.
- `expected`, `found`, `index`, `expectedValue` and `foundValue`: extra facts, when the library gives them. Each is `nil` when it is not given.

The example above shows one error: the label 9 is too large for a diagram of one crossing. The process goes on after an error.

## Threads and memory

Each call has its own memory on the stack, and no memory stays after the call. The functions have no shared state, so you can call them from more than one thread at the same time.

## All functions in one table

The library has no `bulk` call and no `batch` call. Each function has one line.

| Function | Swift call | Inputs (no unit: counts and labels) | Result (no unit) |
|---|---|---|---|
| `version` | `version() -> String` | none | The version text of the core library. |
| `version` | `version() -> String` | `pd`: a PD code (a checked list of crossings, 0 to 64 crossings). | A whole number: the count of loops. The empty diagram gives 1 (the unknot). |
| `writhe` | `writhe(_ pd: PdCode) throws -> Int` | `pd`: a PD code (0 to 64 crossings). | A whole number (positive, zero or negative). |
| `linking_number` | `linkingNumber(_ pd: PdCode, _ i: Int, _ j: Int) throws -> Int` | `pd`: a PD code (0 to 64 crossings). `i` and `j`: the numbers of two loops, counted from 0. Each must be below the loop count, and they must differ. | A whole number: half the sum of the signs of the crossings between the two loops. |
| `seifert_circle_count` | `seifertCircleCount(_ pd: PdCode) throws -> Int` | `pd`: a PD code (0 to 64 crossings). | A whole number: the count of circles. The empty diagram gives 1. |
| `braid_closure` | `braidClosure(_ b: Braid) throws -> PdCode` | `b`: a braid word (2 to 16 strands, 0 to 64 letters). Each letter is a whole number with a sign. Its size is from 1 to the strand count minus 1. | A PD code of the closure. |
| `exponent_sum` | `exponentSum(_ b: Braid) throws -> Int` | `b`: a braid word (2 to 16 strands, 0 to 64 letters). | A whole number from -64 to 64. |
| `handle_reduce` | `handleReduce(_ b: Braid) throws -> Braid` | `b`: a braid word (2 to 16 strands, 0 to 64 letters). | A new braid word with the same number of strands. |
| `is_trivial_braid` | `isTrivialBraid(_ b: Braid) throws -> Bool` | `b`: a braid word (2 to 16 strands, 0 to 64 letters). | `true` when the braid is the identity, `false` when it is not. |
| `braids_equal` | `braidsEqual(_ a: Braid, _ b: Braid) throws -> Bool` | `a` and `b`: two braid words with the same number of strands (2 to 16). Each has 0 to 64 letters. | `true` when both words give the same braid. |
| `sigma_compare` | `sigmaCompare(_ a: Braid, _ b: Braid) throws -> Int` | `a` and `b`: two braid words with the same number of strands (2 to 16). Each has 0 to 64 letters. | `Less`, `Equal` or `Greater`. |
| `burau_matrix` | `burauMatrix(_ b: Braid) throws -> [Laurent]` | `b`: a braid word (2 to 16 strands, 0 to 64 letters). The package makes the buffer for the table. | An array of the entries, row by row: strands times strands of them. |
| `alexander_polynomial` | `alexanderPolynomial(_ pd: PdCode) throws -> Laurent` | `pd`: a PD code of a knot (one loop), with 0 to 20 crossings. | A Laurent polynomial in `t`. The unknot gives 1. |
| `conway_polynomial` | `conwayPolynomial(_ pd: PdCode) throws -> Laurent` | `pd`: a PD code of a knot (one loop), with 0 to 20 crossings. | A polynomial in `z`. The unknot gives 1. |
| `knot_determinant` | `knotDeterminant(_ pd: PdCode) throws -> UInt64` | `pd`: a PD code of a knot (one loop), with 0 to 20 crossings. | A whole number. The unknot gives 1. |
| `arf_invariant` | `arfInvariant(_ pd: PdCode) throws -> Int` | `pd`: a PD code of a knot (one loop), with 0 to 20 crossings. | 0 or 1. |
| `kauffman_bracket` | `kauffmanBracket(_ pd: PdCode) throws -> Laurent` | `pd`: a PD code with 0 to 24 crossings. It can be a link. | A Laurent polynomial in `A`. The unknot gives 1. |
| `jones_polynomial` | `jonesPolynomial(_ pd: PdCode) throws -> Laurent` | `pd`: a PD code with 0 to 24 crossings. It can be a link. | A Laurent polynomial in `s`, where `s` squared is `t`. For a knot all powers are even. |
| `homfly_polynomial` | `homflyPolynomial(_ pd: PdCode) throws -> Poly2` | `pd`: a PD code with 0 to 20 crossings. It can be a link. | A polynomial in `v` and `z` with exact whole coefficients. The powers of `v` run from -32 to 31, and the powers of `z` from -12 to 19. |
| `braid_index_lower_bound` | `braidIndexLowerBound(_ pd: PdCode) throws -> Int` | `pd`: a PD code with 0 to 20 crossings. | A whole number, at least 1. The unknot gives 1. |
| `is_alternating` | `isAlternating(_ pd: PdCode) throws -> Bool` | `pd`: a PD code (0 to 64 crossings). | `true` or `false` (`Bool`). The empty diagram gives `true`. |
| `kink_count` | `kinkCount(_ pd: PdCode) throws -> Int` | `pd`: a PD code (0 to 64 crossings). | A whole number. |
| `remove_kinks` | `removeKinks(_ pd: PdCode) throws -> RemovedKinks` | `pd`: a PD code (0 to 64 crossings). | A pair: the new diagram and the count of kinks that it removed. |
| `mirror` | `mirror(_ pd: PdCode) throws -> PdCode` | `pd`: a PD code (0 to 64 crossings). | A new PD code with each crossing changed from over to under. The labels stay. |
| `is_plus_adequate` | `isPlusAdequate(_ pd: PdCode) throws -> Bool` | `pd`: a PD code (0 to 64 crossings). | `true` or `false` (`Bool`). |
| `is_minus_adequate` | `isMinusAdequate(_ pd: PdCode) throws -> Bool` | `pd`: a PD code (0 to 64 crossings). | `true` or `false` (`Bool`). |
| `all_a_state_circles` | `allAStateCircles(_ pd: PdCode) throws -> Int` | `pd`: a PD code (0 to 64 crossings). | A whole number. The empty diagram gives 1. |
| `all_b_state_circles` | `allBStateCircles(_ pd: PdCode) throws -> Int` | `pd`: a PD code (0 to 64 crossings). | A whole number. The empty diagram gives 1. |
| `fox_coloring_count` | `foxColoringCount(_ pd: PdCode, p: UInt32) throws -> ColouringCount` | `pd`: a PD code (0 to 64 crossings). `p`: a prime from 2 to 65535. | A whole number. It includes the colourings that use one colour only. The unknot gives `p`. |
| `fox_coloring_count_mod` | `foxColoringCountMod(_ pd: PdCode, n: UInt32) throws -> ColouringCount` | `pd`: a PD code (0 to 64 crossings). `n`: a whole number from 2 to 65535. | A whole number. It includes the colourings that use one colour only. The unknot gives `n`. |
| `is_fox_colorable` | `isFoxColorable(_ pd: PdCode, n: UInt32) throws -> Bool` | `pd`: a PD code (0 to 64 crossings). `n`: a whole number from 2 to 65535. | `true` or `false` (`Bool`). |
| `is_tricolorable` | `isTricolorable(_ pd: PdCode) throws -> Bool` | `pd`: a PD code (0 to 64 crossings). | `true` or `false` (`Bool`). |

Not in this package: `error_kind` and `error_kind_name`. They turn a status number into a kind, and the package does that for you.

## Functions

Each function is a free Swift function of the module `RiceMathKnots`, with the name of the function in lowerCamelCase. Each function except `version` can throw `KnotsError`. The plain words and the inputs are the same as for the other languages. A PD code in the text means a `PdCode`, and a braid word means a `Braid`. A count that can be larger than 2^64 comes back as `ColouringCount` (a `UInt128`).

The C library has no callback, so no function takes a closure.

### version

**Swift:** `version() -> String`

Gives the version text of the core library.

### error_kind and error_kind_name

The C functions `error_kind` and `error_kind_name` (written `error_kind` and `error_kind_name` in the C header) have no Swift function. They turn a status number into a kind. The Swift package does that for you and gives `KnotsError.kind`, so no number goes back to you.

### component_count

**Swift:** `componentCount(_ pd: PdCode) throws -> Int`

**In plain words:** Tells you how many separate loops the diagram has. You need it to know if you have a knot (one loop) or a link (more loops).

**Inputs:** `pd`: a PD code (a checked list of crossings, 0 to 64 crossings).

**Result:** A whole number: the count of loops. The empty diagram gives 1 (the unknot).

**It fails when:** It fails only when the PD code is wrong.

**Method:** It follows each loop from edge to edge and counts the loops.

### writhe

**Swift:** `writhe(_ pd: PdCode) throws -> Int`

**In plain words:** Tells you the sum of the signs of all crossings. It shows how much the diagram twists. You need it to turn a bracket into a Jones polynomial.

**Inputs:** `pd`: a PD code (0 to 64 crossings).

**Result:** A whole number (positive, zero or negative).

**It fails when:** It fails only when the input is wrong.

**Method:** It adds the sign of each crossing.

### linking_number

**Swift:** `linkingNumber(_ pd: PdCode, _ i: Int, _ j: Int) throws -> Int`

**In plain words:** Tells you how many times two loops of a link wind around each other. You need it when a link has two or more loops.

**Inputs:** `pd`: a PD code (0 to 64 crossings). `i` and `j`: the numbers of two loops, counted from 0. Each must be below the loop count, and they must differ.

**Result:** A whole number: half the sum of the signs of the crossings between the two loops.

**It fails when:** `i` is not below the loop count. `j` is not below the loop count, or `j` equals `i`.

**Method:** It adds the signs of the crossings that join loop `i` and loop `j`, and halves the sum.

### seifert_circle_count

**Swift:** `seifertCircleCount(_ pd: PdCode) throws -> Int`

**In plain words:** Tells you how many circles you get when you smooth every crossing along the direction of the string. You need it for questions about the genus and the braid index.

**Inputs:** `pd`: a PD code (0 to 64 crossings).

**Result:** A whole number: the count of circles. The empty diagram gives 1.

**It fails when:** It fails only when the input is wrong.

**Method:** It joins the edges that meet at each smoothed crossing and counts the groups.

## Braids

### braid_closure

**Swift:** `braidClosure(_ b: Braid) throws -> PdCode`

**In plain words:** Turns a braid into the diagram of its closed loop. You need it when you have a braid and want a knot invariant.

**Inputs:** `b`: a braid word (2 to 16 strands, 0 to 64 letters). Each letter is a whole number with a sign. Its size is from 1 to the strand count minus 1.

**Result:** A PD code of the closure.

**It fails when:** A strand takes part in no letter, so the closure is not a valid diagram.

**Method:** It joins the top of each strand to its bottom and numbers the edges.

### exponent_sum

**Swift:** `exponentSum(_ b: Braid) throws -> Int`

**In plain words:** Tells you the number of positive letters minus the number of negative letters of a braid word. You need it as a quick check of a braid.

**Inputs:** `b`: a braid word (2 to 16 strands, 0 to 64 letters).

**Result:** A whole number from -64 to 64.

**It fails when:** It fails only when the input is wrong.

**Method:** It counts the letters by sign.

### handle_reduce

**Swift:** `handleReduce(_ b: Braid) throws -> Braid`

**In plain words:** Makes a braid word shorter without a change of the braid. You need it when you want a simpler word.

**Inputs:** `b`: a braid word (2 to 16 strands, 0 to 64 letters).

**Result:** A new braid word with the same number of strands.

**It fails when:** The work needs more than 4096 letters. The result has more than 64 letters.

**Method:** It uses Dehornoy handle reduction: it removes handles one at a time.

### is_trivial_braid

**Swift:** `isTrivialBraid(_ b: Braid) throws -> Bool`

**In plain words:** Tells you if a braid does nothing, so that it is the same as no crossings at all. You need it to test a long word.

**Inputs:** `b`: a braid word (2 to 16 strands, 0 to 64 letters).

**Result:** `true` when the braid is the identity, `false` when it is not.

**It fails when:** The work needs more than 4096 letters.

**Method:** It reduces the word by handle reduction and tests whether no letters stay.

### braids_equal

**Swift:** `braidsEqual(_ a: Braid, _ b: Braid) throws -> Bool`

**In plain words:** Tells you if two braid words give the same braid, even when they look different. You need it to compare two words.

**Inputs:** `a` and `b`: two braid words with the same number of strands (2 to 16). Each has 0 to 64 letters.

**Result:** `true` when both words give the same braid.

**It fails when:** The two words have different numbers of strands. The work needs more than 4096 letters.

**Method:** It reduces the word of `a` inverse followed by `b`, and tests whether the result is the identity.

### sigma_compare

**Swift:** `sigmaCompare(_ a: Braid, _ b: Braid) throws -> Int`

**In plain words:** Tells you which of two braids is smaller in the Dehornoy order. You need it to sort braids.

**Inputs:** `a` and `b`: two braid words with the same number of strands (2 to 16). Each has 0 to 64 letters.

**Result:** `Less`, `Equal` or `Greater`.

**It fails when:** The two words have different numbers of strands. The work needs more than 4096 letters.

**Method:** It reduces `a` inverse followed by `b` and reads the sign of the first letter of the result.

### burau_matrix

**Swift:** `burauMatrix(_ b: Braid) throws -> [Laurent]`

**In plain words:** Gives you the Burau matrix of a braid: a table of polynomials that describes the braid. You need it for algebra work on braids.

**Inputs:** `b`: a braid word (2 to 16 strands, 0 to 64 letters). The package makes the buffer for the table.

**Result:** An array of the entries, row by row: strands times strands of them.

**It fails when:** A coefficient or a polynomial is too large for its type.

**Method:** It multiplies one small matrix for each letter.

## Polynomial invariants of a knot or link

### alexander_polynomial

**Swift:** `alexanderPolynomial(_ pd: PdCode) throws -> Laurent`

**In plain words:** Gives you the Alexander polynomial, a formula that is the same for the same knot. You need it to tell two knots apart.

**Inputs:** `pd`: a PD code of a knot (one loop), with 0 to 20 crossings.

**Result:** A Laurent polynomial in `t`. The unknot gives 1.

**It fails when:** The diagram is a link. It has more than 20 crossings. A number is too large for its type.

**Method:** It builds the Alexander matrix, removes one row and one column, and takes the determinant exactly.

### conway_polynomial

**Swift:** `conwayPolynomial(_ pd: PdCode) throws -> Laurent`

**In plain words:** Gives you the Conway polynomial, the same knot formula in another letter. You need it when you want small whole numbers in front of the powers of `z`.

**Inputs:** `pd`: a PD code of a knot (one loop), with 0 to 20 crossings.

**Result:** A polynomial in `z`. The unknot gives 1.

**It fails when:** The diagram is a link. It has more than 20 crossings. A number is too large for its type, or the result has too many terms.

**Method:** It computes the Alexander polynomial and writes it in `z`.

### knot_determinant

**Swift:** `knotDeterminant(_ pd: PdCode) throws -> UInt64`

**In plain words:** Gives you one whole number of a knot. You need it as a quick test: different numbers mean different knots.

**Inputs:** `pd`: a PD code of a knot (one loop), with 0 to 20 crossings.

**Result:** A whole number. The unknot gives 1.

**It fails when:** The diagram is a link. It has more than 20 crossings. The number is too large for its type.

**Method:** It takes the absolute value of the Alexander polynomial at -1.

### arf_invariant

**Swift:** `arfInvariant(_ pd: PdCode) throws -> Int`

**In plain words:** Tells you the Arf invariant of a knot: 0 or 1. You need it to tell apart some knots that other numbers do not separate.

**Inputs:** `pd`: a PD code of a knot (one loop), with 0 to 20 crossings.

**Result:** 0 or 1.

**It fails when:** The diagram is a link. It has more than 20 crossings. A number is too large for its type.

**Method:** It reads the coefficient of `z` squared in the Conway polynomial, modulo 2.

### kauffman_bracket

**Swift:** `kauffmanBracket(_ pd: PdCode) throws -> Laurent`

**In plain words:** Gives you the Kauffman bracket, a raw formula that you make from the diagram. You need it as the first step of the Jones polynomial.

**Inputs:** `pd`: a PD code with 0 to 24 crossings. It can be a link.

**Result:** A Laurent polynomial in `A`. The unknot gives 1.

**It fails when:** The diagram has more than 24 crossings. A number is too large, or the result has too many terms.

**Method:** It sums over all smoothings of all crossings. That is 2 to the power of the crossing count states.

### jones_polynomial

**Swift:** `jonesPolynomial(_ pd: PdCode) throws -> Laurent`

**In plain words:** Gives you the Jones polynomial, a well known knot formula. You need it to tell a knot from its mirror image, and to tell many knots apart.

**Inputs:** `pd`: a PD code with 0 to 24 crossings. It can be a link.

**Result:** A Laurent polynomial in `s`, where `s` squared is `t`. For a knot all powers are even.

**It fails when:** The diagram has more than 24 crossings. A number is too large, or the result has too many terms.

**Method:** It computes the bracket and multiplies it by a factor that uses the writhe.

### homfly_polynomial

**Swift:** `homflyPolynomial(_ pd: PdCode) throws -> Poly2`

**In plain words:** Gives you the HOMFLY-PT polynomial, a formula with two letters. It holds more than the Jones and Alexander formulas. You need it for a fine test of two knots.

**Inputs:** `pd`: a PD code with 0 to 20 crossings. It can be a link.

**Result:** A polynomial in `v` and `z` with exact whole coefficients. The powers of `v` run from -32 to 31, and the powers of `z` from -12 to 19.

**It fails when:** The diagram has more than 20 crossings. A coefficient is too large. A power is outside the range.

**Method:** It uses the skein rule: it changes a crossing and smooths it, step by step.

### braid_index_lower_bound

**Swift:** `braidIndexLowerBound(_ pd: PdCode) throws -> Int`

**In plain words:** Tells you the least number of strands that a braid needs to make this knot. The true number is this number or more. You need it to judge how complex a knot is.

**Inputs:** `pd`: a PD code with 0 to 20 crossings.

**Result:** A whole number, at least 1. The unknot gives 1.

**It fails when:** The diagram has more than 20 crossings. The HOMFLY-PT polynomial does not fit its type.

**Method:** It takes the width of the `v` powers of the HOMFLY-PT polynomial, halves it and adds 1.

## Tests and changes on a diagram

### is_alternating

**Swift:** `isAlternating(_ pd: PdCode) throws -> Bool`

**In plain words:** Tells you if the string goes over, under, over, under all along each loop. You need it because alternating knots have simpler rules.

**Inputs:** `pd`: a PD code (0 to 64 crossings).

**Result:** `true` or `false` (`Bool`). The empty diagram gives `true`.

**It fails when:** It fails only when the input is wrong.

**Method:** It follows each loop and checks that each crossing swaps over and under.

### kink_count

**Swift:** `kinkCount(_ pd: PdCode) throws -> Int`

**In plain words:** Tells you how many small twists a diagram has. You need it to see if you can make the diagram simpler.

**Inputs:** `pd`: a PD code (0 to 64 crossings).

**Result:** A whole number.

**It fails when:** It fails only when the input is wrong.

**Method:** It looks for a crossing whose two edges join each other.

### remove_kinks

**Swift:** `removeKinks(_ pd: PdCode) throws -> RemovedKinks`

**In plain words:** Removes all small twists from a diagram. You need it as a first step, because a diagram with fewer crossings runs faster in the other functions.

**Inputs:** `pd`: a PD code (0 to 64 crossings).

**Result:** A pair: the new diagram and the count of kinks that it removed.

**It fails when:** A smoothing in the work does not give a valid diagram.

**Method:** It smooths the crossing of each kink, one at a time, until none is left.

### mirror

**Swift:** `mirror(_ pd: PdCode) throws -> PdCode`

**In plain words:** Gives you the mirror image of a diagram. You need it to test if a knot is the same as its mirror image.

**Inputs:** `pd`: a PD code (0 to 64 crossings).

**Result:** A new PD code with each crossing changed from over to under. The labels stay.

**It fails when:** It fails only when the input is wrong.

**Method:** It swaps the over and under strand at each crossing.

### is_plus_adequate

**Swift:** `isPlusAdequate(_ pd: PdCode) throws -> Bool`

**In plain words:** Tells you if a diagram passes the plus adequacy test. A diagram that passes it shows its crossing count in the Jones polynomial. You need it to know how good a diagram is.

**Inputs:** `pd`: a PD code (0 to 64 crossings).

**Result:** `true` or `false` (`Bool`).

**It fails when:** It fails only when the input is wrong.

**Method:** It smooths each crossing the A way, and tests that the two arcs at each crossing lie on different circles.

### is_minus_adequate

**Swift:** `isMinusAdequate(_ pd: PdCode) throws -> Bool`

**In plain words:** Tells you if a diagram passes the minus adequacy test. It is the same test with the other smoothing. You need it together with `is_plus_adequate`.

**Inputs:** `pd`: a PD code (0 to 64 crossings).

**Result:** `true` or `false` (`Bool`).

**It fails when:** It fails only when the input is wrong.

**Method:** It smooths each crossing the B way, and tests that the two arcs at each crossing lie on different circles.

### all_a_state_circles

**Swift:** `allAStateCircles(_ pd: PdCode) throws -> Int`

**In plain words:** Tells you how many circles you get when you smooth every crossing the A way. You need it for the adequacy tests and for the width of the bracket.

**Inputs:** `pd`: a PD code (0 to 64 crossings).

**Result:** A whole number. The empty diagram gives 1.

**It fails when:** It fails only when the input is wrong.

**Method:** It joins the edges of each smoothing and counts the groups.

### all_b_state_circles

**Swift:** `allBStateCircles(_ pd: PdCode) throws -> Int`

**In plain words:** Tells you how many circles you get when you smooth every crossing the B way. You need it together with `all_a_state_circles`.

**Inputs:** `pd`: a PD code (0 to 64 crossings).

**Result:** A whole number. The empty diagram gives 1.

**It fails when:** It fails only when the input is wrong.

**Method:** It joins the edges of each smoothing and counts the groups.

## Fox colourings

### fox_coloring_count

**Swift:** `foxColoringCount(_ pd: PdCode, p: UInt32) throws -> ColouringCount`

**In plain words:** Tells you how many ways you can colour the edges with numbers modulo a prime so that the colour rule holds at each crossing. You need it to tell knots apart.

**Inputs:** `pd`: a PD code (0 to 64 crossings). `p`: a prime from 2 to 65535.

**Result:** A whole number. It includes the colourings that use one colour only. The unknot gives `p`.

**It fails when:** `p` is not a prime below 65536. The count does not fit its type.

**Method:** It solves the colour rule as a set of linear equations modulo `p`.

### fox_coloring_count_mod

**Swift:** `foxColoringCountMod(_ pd: PdCode, n: UInt32) throws -> ColouringCount`

**In plain words:** Tells you the same count for any modulus, not only a prime. You need it when you work modulo 4, 6 or 9.

**Inputs:** `pd`: a PD code (0 to 64 crossings). `n`: a whole number from 2 to 65535.

**Result:** A whole number. It includes the colourings that use one colour only. The unknot gives `n`.

**It fails when:** `n` is outside the range 2 to 65535. The count does not fit its type.

**Method:** It reduces the equations for each prime power of `n` and combines the results.

### is_fox_colorable

**Swift:** `isFoxColorable(_ pd: PdCode, n: UInt32) throws -> Bool`

**In plain words:** Tells you if a diagram has a colouring with at least two different colours modulo `n`. You need it for a quick yes or no.

**Inputs:** `pd`: a PD code (0 to 64 crossings). `n`: a whole number from 2 to 65535.

**Result:** `true` or `false` (`Bool`).

**It fails when:** `n` is outside the range 2 to 65535.

**Method:** It compares the number of colourings with the number of one-colour ones.

### is_tricolorable

**Swift:** `isTricolorable(_ pd: PdCode) throws -> Bool`

**In plain words:** Tells you if a diagram can be coloured with three colours and at least two different colours. You need it to prove that a knot is not the unknot.

**Inputs:** `pd`: a PD code (0 to 64 crossings).

**Result:** `true` or `false` (`Bool`).

**It fails when:** It fails only when the input is wrong.

**Method:** It checks for a colouring modulo 3 that is not constant.

## Release notes

Newest first.

- **Unreleased:** the first version of the Swift package for Linux, with all the functions of the C library. It has no part for iPhone or Mac.

## Help

Ask a question or report a fault on the [issues page](https://github.com/ricemath/ricemath-knots/issues). The sources of this page are at <https://github.com/ricemath/ricemath-knots/tree/main/swift>.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-knots/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-knots/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
