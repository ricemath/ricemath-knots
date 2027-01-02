# knots, for Kotlin

**Languages:** [Rust](https://github.com/ricemath/ricemath-knots/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-knots/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-knots/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-knots/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-knots/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-knots/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-knots/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-knots/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-knots/blob/main/docs/ada.md) | [Kotlin](https://github.com/ricemath/ricemath-knots/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-knots/blob/main/fortran/README.md) | [COBOL](https://github.com/ricemath/ricemath-knots/blob/main/cobol/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-knots/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-knots/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-knots/blob/main/docs/excel.md) | [PHP](https://github.com/ricemath/ricemath-knots/blob/main/php/README.md) | [Swift](https://github.com/ricemath/ricemath-knots/blob/main/swift/README.md) | [Visual Basic](https://github.com/ricemath/ricemath-knots/blob/main/vb/README.md) | [Blood](https://github.com/ricemath/ricemath-knots/blob/main/blood/README.md)

## In plain words
This library tells you facts about [knots](https://en.wikipedia.org/wiki/Knot_theory) and [braids](https://en.wikipedia.org/wiki/Braid_group). You give it a flat drawing of a knot as a list of crossings, and it gives back exact whole numbers and [polynomials](https://en.wikipedia.org/wiki/Polynomial) that tell one knot from another.

**What you can do with it:**

- Count the separate loops of a drawing and its twist: [componentCount](#component_count), [writhe](#writhe) and [linking_number](#linking_number).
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
You need Java 22 or later on a desktop or a server. The package does not run on Android. The package is not on a package server yet: build it from the source folder with `javac` and `kotlinc`.

1. Build the C library: `cargo build --release -p ricemath-knots-capi`. It makes the file `libricemath_knots_capi.so` (on macOS `libricemath_knots_capi.dylib`, on Windows `ricemath_knots_capi.dll`) in the folder `target/release`.
2. Compile the Java classes: `javac --release 22 -d out/java $(find java/src/main/java -name '*.java')`.
3. Compile the Kotlin layer: `kotlinc -jvm-target 22 -cp out/java -d out/kotlin $(find kotlin/src/main/kotlin -name '*.kt')`.
4. Compile your program with `kotlinc -jvm-target 22 -cp out/kotlin:out/java -d out/app YourProgram.kt`.
5. Run it with `java --enable-native-access=ALL-UNNAMED -Dricemath.knots.lib=target/release/libricemath_knots_capi.so -cp out/app:out/kotlin:out/java:<kotlin-stdlib.jar> YourProgramKt`. The file `kotlin-stdlib.jar` is in the folder `lib` of your Kotlin install.

The Kotlin layer does no calculation and makes no native call. It calls the Java classes, and these load the C library. Read the page [Java](https://github.com/ricemath/ricemath-knots/blob/main/java/README.md) for the other ways to give the path of the C library.

## An example
Save this as `Example.kt`. It is in `kotlin/examples/Example.kt` too.

```kotlin
import com.ricemath.knots.KnotsException
import com.ricemath.knots.kotlin.alexanderPolynomial
import com.ricemath.knots.kotlin.isTricolorable
import com.ricemath.knots.kotlin.knotDeterminant
import com.ricemath.knots.kotlin.pdCodeOf
import com.ricemath.knots.kotlin.writhe

fun main() {
    val trefoil = pdCodeOf(listOf(listOf(1, 5, 2, 4), listOf(3, 1, 4, 6), listOf(5, 3, 6, 2)))
    val alexander = alexanderPolynomial(trefoil)
    println("lowest power ${alexander.low()}, coefficients ${alexander.coeffs().toList()}")
    println("determinant ${knotDeterminant(trefoil)}")
    println("tricolorable ${isTricolorable(trefoil)}")
    try {
        writhe(pdCodeOf(listOf(listOf(1, 2, 3, 9))))
    } catch (e: KnotsException) {
        println("error ${e.kind()} in ${e.field()}: ${e.reason()}")
    }
}
```

Run it as in the install steps. It prints:

```text
lowest power -1, coefficients [1, -1, 1]
determinant 3
tricolorable true
error INVALID_INPUT in crossings: a label is outside 1..=2n
```

## Types
- `PdCode`: a diagram. `pdCodeOf(crossings)` takes one list of four labels for each crossing. A result also has `signs()`, one sign for each crossing.
- `Braid`: a braid word. `braidOf(strands = 3, letters = listOf(1, -2))` makes one. It has `strands()` and `letters()`.
- `Laurent`: a polynomial with `low()`, the lowest power, and `coeffs()`, the coefficients from there up.
- `Poly2`: a polynomial in v and z. `coefficient(a, b)` gives the coefficient of v^a z^b.
- `RemovedKinks`: the result of `removeKinks`, with `diagram()` and `circles()`.

A whole number that can be larger than 2^63 comes back as a `BigInteger`. The library has no real-number input or output, so there is no `Double` or `Float` form of a function, and no result with a standard deviation and a note.

## How to read an error
A call that the library rejects throws `KnotsException`. It is an unchecked exception. The number codes of the C library never reach you. You get these:
- `kind()`: `INVALID_INPUT` (an input is wrong), `NO_VALUE` (there is no result that fits), `NULL_POINTER`, `PANIC` or `UNKNOWN_ERROR`.
- `argument()`: the zero-based position of the argument that is wrong, or -1.
- `field()` and `reason()`: the name of the input and the reason in plain words.
- `expected()`, `found()`, `index()`, `expectedValue()` and `foundValue()`: extra facts, when the library gives them.

The example above shows one error: the label 9 is too large for a diagram of one crossing. The process goes on after an error.

## Functions
Each function has a Kotlin function of the same name in lowerCamelCase, in the package `com.ricemath.knots.kotlin`. Some inputs have names and default values, for example `linkingNumber(pd, first = 0, second = 1)`. A PD code in the text means a `PdCode`, and a braid word means a `Braid`. The library has no `bulk` or `batch` call.

| Function | Inputs | Result |
|---|---|---|
| `version()` | none | `String`: the version text |
| `componentCount(pd: PdCode)` | `pd`: a PD code (a checked list of crossings, 0 to 64 crossings) | `Long`: A whole number: the count of loops |
| `writhe(pd: PdCode)` | `pd`: a PD code (0 to 64 crossings) | `Int`: A whole number (positive, zero or negative) |
| `linkingNumber(pd: PdCode, first: Long = 0, second: Long = 1)` | `pd`: a PD code (0 to 64 crossings) | `Int`: A whole number: half the sum of the signs of the crossings between the two loops |
| `seifertCircleCount(pd: PdCode)` | `pd`: a PD code (0 to 64 crossings) | `Long`: A whole number: the count of circles |
| `braidClosure(braid: Braid)` | `b`: a braid word (2 to 16 strands, 0 to 64 letters) | `PdCode`: A PD code of the closure |
| `exponentSum(braid: Braid)` | `b`: a braid word (2 to 16 strands, 0 to 64 letters) | `Int`: A whole number from -64 to 64 |
| `handleReduce(braid: Braid)` | `b`: a braid word (2 to 16 strands, 0 to 64 letters) | `Braid`: A new braid word with the same number of strands |
| `isTrivialBraid(braid: Braid)` | `b`: a braid word (2 to 16 strands, 0 to 64 letters) | `Boolean`: `true` when the braid is the identity, `false` when it is not |
| `braidsEqual(first: Braid, second: Braid)` | `a` and `b`: two braid words with the same number of strands (2 to 16) | `Boolean`: `true` when both words give the same braid |
| `sigmaCompare(first: Braid, second: Braid)` | `a` and `b`: two braid words with the same number of strands (2 to 16) | `Int`: `Less`, `Equal` or `Greater` |
| `burauMatrix(braid: Braid)` | `b`: a braid word (2 to 16 strands, 0 to 64 letters) | `List<Laurent>`: The count of entries written |
| `alexanderPolynomial(pd: PdCode)` | `pd`: a PD code of a knot (one loop), with 0 to 20 crossings | `Laurent`: A Laurent polynomial in `t` |
| `conwayPolynomial(pd: PdCode)` | `pd`: a PD code of a knot (one loop), with 0 to 20 crossings | `Laurent`: A polynomial in `z` |
| `knotDeterminant(pd: PdCode)` | `pd`: a PD code of a knot (one loop), with 0 to 20 crossings | `BigInteger`: A whole number |
| `arfInvariant(pd: PdCode)` | `pd`: a PD code of a knot (one loop), with 0 to 20 crossings | `Int`: 0 or 1 |
| `kauffmanBracket(pd: PdCode)` | `pd`: a PD code with 0 to 24 crossings | `Laurent`: A Laurent polynomial in `A` |
| `jonesPolynomial(pd: PdCode)` | `pd`: a PD code with 0 to 24 crossings | `Laurent`: A Laurent polynomial in `s`, where `s` squared is `t` |
| `homflyPolynomial(pd: PdCode)` | `pd`: a PD code with 0 to 20 crossings | `Poly2`: A polynomial in `v` and `z` with exact whole coefficients |
| `braidIndexLowerBound(pd: PdCode)` | `pd`: a PD code with 0 to 20 crossings | `Long`: A whole number, at least 1 |
| `isAlternating(pd: PdCode)` | `pd`: a PD code (0 to 64 crossings) | `Boolean`: `true` or `false` |
| `kinkCount(pd: PdCode)` | `pd`: a PD code (0 to 64 crossings) | `Long`: A whole number |
| `removeKinks(pd: PdCode)` | `pd`: a PD code (0 to 64 crossings) | `RemovedKinks`: A pair: the new diagram and the count of kinks that it removed |
| `mirror(pd: PdCode)` | `pd`: a PD code (0 to 64 crossings) | `PdCode`: A new PD code with each crossing changed from over to under |
| `isPlusAdequate(pd: PdCode)` | `pd`: a PD code (0 to 64 crossings) | `Boolean`: `true` or `false` |
| `isMinusAdequate(pd: PdCode)` | `pd`: a PD code (0 to 64 crossings) | `Boolean`: `true` or `false` |
| `allAStateCircles(pd: PdCode)` | `pd`: a PD code (0 to 64 crossings) | `Long`: A whole number |
| `allBStateCircles(pd: PdCode)` | `pd`: a PD code (0 to 64 crossings) | `Long`: A whole number |
| `foxColoringCount(pd: PdCode, p: Long = 3)` | `pd`: a PD code (0 to 64 crossings) | `BigInteger`: A whole number |
| `foxColoringCountMod(pd: PdCode, modulus: Long)` | `pd`: a PD code (0 to 64 crossings) | `BigInteger`: A whole number |
| `isFoxColorable(pd: PdCode, modulus: Long = 3)` | `pd`: a PD code (0 to 64 crossings) | `Boolean`: `true` or `false` |
| `isTricolorable(pd: PdCode)` | `pd`: a PD code (0 to 64 crossings) | `Boolean`: `true` or `false` |

The C functions `error_kind` and `error_kind_name` have no Kotlin function. They turn a status number into a kind. The Java package does that for you and gives `KnotsException.kind()`, so no number goes back to you.

### version

**Kotlin:** `version(): String`

Gives the version text of the core library.

### component_count

**Kotlin:** `componentCount(pd: PdCode): Long`

**In plain words:** Tells you how many separate loops the diagram has. You need it to know if you have a knot (one loop) or a link (more loops).

**Inputs:** `pd`: a PD code (a checked list of crossings, 0 to 64 crossings).

**Result:** A whole number: the count of loops. The empty diagram gives 1 (the unknot).

**It fails when:** It does not fail. The PD code is checked when you build it.

**Method:** It follows each loop from edge to edge and counts the loops.

### writhe

**Kotlin:** `writhe(pd: PdCode): Int`

**In plain words:** Tells you the sum of the signs of all crossings. It shows how much the diagram twists. You need it to turn a bracket into a Jones polynomial.

**Inputs:** `pd`: a PD code (0 to 64 crossings).

**Result:** A whole number (positive, zero or negative).

**It fails when:** It does not fail.

**Method:** It adds the sign of each crossing.

### linking_number

**Kotlin:** `linkingNumber(pd: PdCode, first: Long = 0, second: Long = 1): Int`

**In plain words:** Tells you how many times two loops of a link wind around each other. You need it when a link has two or more loops.

**Inputs:** `pd`: a PD code (0 to 64 crossings). `i` and `j`: the numbers of two loops, counted from 0. Each must be below the loop count, and they must differ.

**Result:** A whole number: half the sum of the signs of the crossings between the two loops.

**It fails when:** `i` is not below the loop count. `j` is not below the loop count, or `j` equals `i`.

**Method:** It adds the signs of the crossings that join loop `i` and loop `j`, and halves the sum.

### seifert_circle_count

**Kotlin:** `seifertCircleCount(pd: PdCode): Long`

**In plain words:** Tells you how many circles you get when you smooth every crossing along the direction of the string. You need it for questions about the genus and the braid index.

**Inputs:** `pd`: a PD code (0 to 64 crossings).

**Result:** A whole number: the count of circles. The empty diagram gives 1.

**It fails when:** It does not fail.

**Method:** It joins the edges that meet at each smoothed crossing and counts the groups.

## Braids

### braid_closure

**Kotlin:** `braidClosure(braid: Braid): PdCode`

**In plain words:** Turns a braid into the diagram of its closed loop. You need it when you have a braid and want a knot invariant.

**Inputs:** `b`: a braid word (2 to 16 strands, 0 to 64 letters). Each letter is a whole number with a sign. Its size is from 1 to the strand count minus 1.

**Result:** A PD code of the closure.

**It fails when:** A strand takes part in no letter, so the closure is not a valid diagram.

**Method:** It joins the top of each strand to its bottom and numbers the edges.

### exponent_sum

**Kotlin:** `exponentSum(braid: Braid): Int`

**In plain words:** Tells you the number of positive letters minus the number of negative letters of a braid word. You need it as a quick check of a braid.

**Inputs:** `b`: a braid word (2 to 16 strands, 0 to 64 letters).

**Result:** A whole number from -64 to 64.

**It fails when:** It does not fail.

**Method:** It counts the letters by sign.

### handle_reduce

**Kotlin:** `handleReduce(braid: Braid): Braid`

**In plain words:** Makes a braid word shorter without a change of the braid. You need it when you want a simpler word.

**Inputs:** `b`: a braid word (2 to 16 strands, 0 to 64 letters).

**Result:** A new braid word with the same number of strands.

**It fails when:** The work needs more than 4096 letters. The result has more than 64 letters.

**Method:** It uses Dehornoy handle reduction: it removes handles one at a time.

### is_trivial_braid

**Kotlin:** `isTrivialBraid(braid: Braid): Boolean`

**In plain words:** Tells you if a braid does nothing, so that it is the same as no crossings at all. You need it to test a long word.

**Inputs:** `b`: a braid word (2 to 16 strands, 0 to 64 letters).

**Result:** `true` when the braid is the identity, `false` when it is not.

**It fails when:** The work needs more than 4096 letters.

**Method:** It reduces the word by handle reduction and tests whether no letters stay.

### braids_equal

**Kotlin:** `braidsEqual(first: Braid, second: Braid): Boolean`

**In plain words:** Tells you if two braid words give the same braid, even when they look different. You need it to compare two words.

**Inputs:** `a` and `b`: two braid words with the same number of strands (2 to 16). Each has 0 to 64 letters.

**Result:** `true` when both words give the same braid.

**It fails when:** The two words have different numbers of strands. The work needs more than 4096 letters.

**Method:** It reduces the word of `a` inverse followed by `b`, and tests whether the result is the identity.

### sigma_compare

**Kotlin:** `sigmaCompare(first: Braid, second: Braid): Int`

**In plain words:** Tells you which of two braids is smaller in the Dehornoy order. You need it to sort braids.

**Inputs:** `a` and `b`: two braid words with the same number of strands (2 to 16). Each has 0 to 64 letters.

**Result:** `Less`, `Equal` or `Greater`.

**It fails when:** The two words have different numbers of strands. The work needs more than 4096 letters.

**Method:** It reduces `a` inverse followed by `b` and reads the sign of the first letter of the result.

### burau_matrix

**Kotlin:** `burauMatrix(braid: Braid): List<Laurent>`

**In plain words:** Gives you the Burau matrix of a braid: a table of polynomials that describes the braid. You need it for algebra work on braids.

**Inputs:** `b`: a braid word (2 to 16 strands, 0 to 64 letters). `out`: a buffer for the table, with at least strands times strands entries.

**Result:** The count of entries written. The table goes in `out`, row by row.

**It fails when:** `out` is too short. A coefficient or a polynomial is too large for its type.

**Method:** It multiplies one small matrix for each letter.

## Polynomial invariants of a knot or link

### alexander_polynomial

**Kotlin:** `alexanderPolynomial(pd: PdCode): Laurent`

**In plain words:** Gives you the Alexander polynomial, a formula that is the same for the same knot. You need it to tell two knots apart.

**Inputs:** `pd`: a PD code of a knot (one loop), with 0 to 20 crossings.

**Result:** A Laurent polynomial in `t`. The unknot gives 1.

**It fails when:** The diagram is a link. It has more than 20 crossings. A number is too large for its type.

**Method:** It builds the Alexander matrix, removes one row and one column, and takes the determinant exactly.

### conway_polynomial

**Kotlin:** `conwayPolynomial(pd: PdCode): Laurent`

**In plain words:** Gives you the Conway polynomial, the same knot formula in another letter. You need it when you want small whole numbers in front of the powers of `z`.

**Inputs:** `pd`: a PD code of a knot (one loop), with 0 to 20 crossings.

**Result:** A polynomial in `z`. The unknot gives 1.

**It fails when:** The diagram is a link. It has more than 20 crossings. A number is too large for its type, or the result has too many terms.

**Method:** It computes the Alexander polynomial and writes it in `z`.

### knot_determinant

**Kotlin:** `knotDeterminant(pd: PdCode): BigInteger`

**In plain words:** Gives you one whole number of a knot. You need it as a quick test: different numbers mean different knots.

**Inputs:** `pd`: a PD code of a knot (one loop), with 0 to 20 crossings.

**Result:** A whole number. The unknot gives 1.

**It fails when:** The diagram is a link. It has more than 20 crossings. The number is too large for its type.

**Method:** It takes the absolute value of the Alexander polynomial at -1.

### arf_invariant

**Kotlin:** `arfInvariant(pd: PdCode): Int`

**In plain words:** Tells you the Arf invariant of a knot: 0 or 1. You need it to tell apart some knots that other numbers do not separate.

**Inputs:** `pd`: a PD code of a knot (one loop), with 0 to 20 crossings.

**Result:** 0 or 1.

**It fails when:** The diagram is a link. It has more than 20 crossings. A number is too large for its type.

**Method:** It reads the coefficient of `z` squared in the Conway polynomial, modulo 2.

### kauffman_bracket

**Kotlin:** `kauffmanBracket(pd: PdCode): Laurent`

**In plain words:** Gives you the Kauffman bracket, a raw formula that you make from the diagram. You need it as the first step of the Jones polynomial.

**Inputs:** `pd`: a PD code with 0 to 24 crossings. It can be a link.

**Result:** A Laurent polynomial in `A`. The unknot gives 1.

**It fails when:** The diagram has more than 24 crossings. A number is too large, or the result has too many terms.

**Method:** It sums over all smoothings of all crossings. That is 2 to the power of the crossing count states.

### jones_polynomial

**Kotlin:** `jonesPolynomial(pd: PdCode): Laurent`

**In plain words:** Gives you the Jones polynomial, a well known knot formula. You need it to tell a knot from its mirror image, and to tell many knots apart.

**Inputs:** `pd`: a PD code with 0 to 24 crossings. It can be a link.

**Result:** A Laurent polynomial in `s`, where `s` squared is `t`. For a knot all powers are even.

**It fails when:** The diagram has more than 24 crossings. A number is too large, or the result has too many terms.

**Method:** It computes the bracket and multiplies it by a factor that uses the writhe.

### homfly_polynomial

**Kotlin:** `homflyPolynomial(pd: PdCode): Poly2`

**In plain words:** Gives you the HOMFLY-PT polynomial, a formula with two letters. It holds more than the Jones and Alexander formulas. You need it for a fine test of two knots.

**Inputs:** `pd`: a PD code with 0 to 20 crossings. It can be a link.

**Result:** A polynomial in `v` and `z` with exact whole coefficients. The powers of `v` run from -32 to 31, and the powers of `z` from -12 to 19.

**It fails when:** The diagram has more than 20 crossings. A coefficient is too large. A power is outside the range.

**Method:** It uses the skein rule: it changes a crossing and smooths it, step by step.

### braid_index_lower_bound

**Kotlin:** `braidIndexLowerBound(pd: PdCode): Long`

**In plain words:** Tells you the least number of strands that a braid needs to make this knot. The true number is this number or more. You need it to judge how complex a knot is.

**Inputs:** `pd`: a PD code with 0 to 20 crossings.

**Result:** A whole number, at least 1. The unknot gives 1.

**It fails when:** The diagram has more than 20 crossings. The HOMFLY-PT polynomial does not fit its type.

**Method:** It takes the width of the `v` powers of the HOMFLY-PT polynomial, halves it and adds 1.

## Tests and changes on a diagram

### is_alternating

**Kotlin:** `isAlternating(pd: PdCode): Boolean`

**In plain words:** Tells you if the string goes over, under, over, under all along each loop. You need it because alternating knots have simpler rules.

**Inputs:** `pd`: a PD code (0 to 64 crossings).

**Result:** `true` or `false`. The empty diagram gives `true`.

**It fails when:** It does not fail.

**Method:** It follows each loop and checks that each crossing swaps over and under.

### kink_count

**Kotlin:** `kinkCount(pd: PdCode): Long`

**In plain words:** Tells you how many small twists a diagram has. You need it to see if you can make the diagram simpler.

**Inputs:** `pd`: a PD code (0 to 64 crossings).

**Result:** A whole number.

**It fails when:** It does not fail.

**Method:** It looks for a crossing whose two edges join each other.

### remove_kinks

**Kotlin:** `removeKinks(pd: PdCode): RemovedKinks`

**In plain words:** Removes all small twists from a diagram. You need it as a first step, because a diagram with fewer crossings runs faster in the other functions.

**Inputs:** `pd`: a PD code (0 to 64 crossings).

**Result:** A pair: the new diagram and the count of kinks that it removed.

**It fails when:** A smoothing in the work does not give a valid diagram.

**Method:** It smooths the crossing of each kink, one at a time, until none is left.

### mirror

**Kotlin:** `mirror(pd: PdCode): PdCode`

**In plain words:** Gives you the mirror image of a diagram. You need it to test if a knot is the same as its mirror image.

**Inputs:** `pd`: a PD code (0 to 64 crossings).

**Result:** A new PD code with each crossing changed from over to under. The labels stay.

**It fails when:** It does not fail.

**Method:** It swaps the over and under strand at each crossing.

### is_plus_adequate

**Kotlin:** `isPlusAdequate(pd: PdCode): Boolean`

**In plain words:** Tells you if a diagram passes the plus adequacy test. A diagram that passes it shows its crossing count in the Jones polynomial. You need it to know how good a diagram is.

**Inputs:** `pd`: a PD code (0 to 64 crossings).

**Result:** `true` or `false`.

**It fails when:** It does not fail.

**Method:** It smooths each crossing the A way, and tests that the two arcs at each crossing lie on different circles.

### is_minus_adequate

**Kotlin:** `isMinusAdequate(pd: PdCode): Boolean`

**In plain words:** Tells you if a diagram passes the minus adequacy test. It is the same test with the other smoothing. You need it together with `is_plus_adequate`.

**Inputs:** `pd`: a PD code (0 to 64 crossings).

**Result:** `true` or `false`.

**It fails when:** It does not fail.

**Method:** It smooths each crossing the B way, and tests that the two arcs at each crossing lie on different circles.

### all_a_state_circles

**Kotlin:** `allAStateCircles(pd: PdCode): Long`

**In plain words:** Tells you how many circles you get when you smooth every crossing the A way. You need it for the adequacy tests and for the width of the bracket.

**Inputs:** `pd`: a PD code (0 to 64 crossings).

**Result:** A whole number. The empty diagram gives 1.

**It fails when:** It does not fail.

**Method:** It joins the edges of each smoothing and counts the groups.

### all_b_state_circles

**Kotlin:** `allBStateCircles(pd: PdCode): Long`

**In plain words:** Tells you how many circles you get when you smooth every crossing the B way. You need it together with `all_a_state_circles`.

**Inputs:** `pd`: a PD code (0 to 64 crossings).

**Result:** A whole number. The empty diagram gives 1.

**It fails when:** It does not fail.

**Method:** It joins the edges of each smoothing and counts the groups.

## Fox colourings

### fox_coloring_count

**Kotlin:** `foxColoringCount(pd: PdCode, p: Long = 3): BigInteger`

**In plain words:** Tells you how many ways you can colour the edges with numbers modulo a prime so that the colour rule holds at each crossing. You need it to tell knots apart.

**Inputs:** `pd`: a PD code (0 to 64 crossings). `p`: a prime from 2 to 65535.

**Result:** A whole number. It includes the colourings that use one colour only. The unknot gives `p`.

**It fails when:** `p` is not a prime below 65536. The count does not fit its type.

**Method:** It solves the colour rule as a set of linear equations modulo `p`.

### fox_coloring_count_mod

**Kotlin:** `foxColoringCountMod(pd: PdCode, modulus: Long): BigInteger`

**In plain words:** Tells you the same count for any modulus, not only a prime. You need it when you work modulo 4, 6 or 9.

**Inputs:** `pd`: a PD code (0 to 64 crossings). `n`: a whole number from 2 to 65535.

**Result:** A whole number. It includes the colourings that use one colour only. The unknot gives `n`.

**It fails when:** `n` is outside the range 2 to 65535. The count does not fit its type.

**Method:** It reduces the equations for each prime power of `n` and combines the results.

### is_fox_colorable

**Kotlin:** `isFoxColorable(pd: PdCode, modulus: Long = 3): Boolean`

**In plain words:** Tells you if a diagram has a colouring with at least two different colours modulo `n`. You need it for a quick yes or no.

**Inputs:** `pd`: a PD code (0 to 64 crossings). `n`: a whole number from 2 to 65535.

**Result:** `true` or `false`.

**It fails when:** `n` is outside the range 2 to 65535.

**Method:** It compares the number of colourings with the number of one-colour ones.

### is_tricolorable

**Kotlin:** `isTricolorable(pd: PdCode): Boolean`

**In plain words:** Tells you if a diagram can be coloured with three colours and at least two different colours. You need it to prove that a knot is not the unknot.

**Inputs:** `pd`: a PD code (0 to 64 crossings).

**Result:** `true` or `false`.

**It fails when:** It does not fail.

**Method:** It checks for a colouring modulo 3 that is not constant.

## Release notes

Newest first.

- **Unreleased:** the first version of the Kotlin package, a layer over the Java package, with all the functions of the Java package.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-knots/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-knots/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
