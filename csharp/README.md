# knots, for C# and .NET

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

You need .NET 10 or later.

Until then, build it from the source:

1. Build the C library: `cargo build --release -p ricemath-knots-capi`. It makes the file `libricemath_knots_capi.so` (on macOS `libricemath_knots_capi.dylib`, on Windows `ricemath_knots_capi.dll`) in the folder `target/release`.
2. Build the project: `dotnet build csharp/src/RiceMath.Knots.csproj -c Release`.
3. In your project, add a reference to it: `dotnet add reference csharp/src/RiceMath.Knots.csproj`. In a project file, this is:

```xml
<ItemGroup>
  <ProjectReference Include="csharp/src/RiceMath.Knots.csproj" />
</ItemGroup>
```

4. Set the environment variable `RICEMATH_KNOTS_LIB` to the full path of the C library file from step 1.

When the package is on NuGet, this command installs it:

```text
dotnet add package RiceMath.Knots
```

The package then holds the C library `ricemath_knots_capi` in `runtimes/<rid>/native/` for these platforms: linux-x64, linux-arm64, osx-x64, osx-arm64 and win-x64. It has no other package as a dependency.

The platform win-arm64 is not built yet (the release workflows build no Windows Arm library). On that platform, build the C library yourself and set `RICEMATH_KNOTS_LIB`.

The assembly finds the C library in this order:

1. The file named by the environment variable `RICEMATH_KNOTS_LIB`.
2. The library of the package, in the folder `runtimes/<rid>/native` or next to the assembly.
3. The system library path.

When none of them works, the error message names the variable `RICEMATH_KNOTS_LIB` and the file name that it expects.

## An example

Save this as `Program.cs` in a console project that references the assembly. It is in `csharp/examples/Program.cs` too.

```csharp
using RiceMath.Knots;

PdCode trefoil = PdCode.Of(new[]
{
    new[] { 1, 5, 2, 4 }, new[] { 3, 1, 4, 6 }, new[] { 5, 3, 6, 2 },
});
Laurent alexander = Knots.AlexanderPolynomial(trefoil);
Console.WriteLine($"lowest power {alexander.Low}, coefficients [{string.Join(", ", alexander.Coeffs)}]");
Console.WriteLine($"determinant {Knots.KnotDeterminant(trefoil)}");
Console.WriteLine($"tricolorable {Knots.IsTricolorable(trefoil)}");
try
{
    Knots.Writhe(PdCode.Of(new[] { new[] { 1, 2, 3, 9 } }));
}
catch (KnotsException e)
{
    Console.WriteLine($"error {e.Kind} in {e.Field}: {e.Reason}");
}
```

Run it with the environment variable `RICEMATH_KNOTS_LIB` set to the library file. It prints:

```text
lowest power -1, coefficients [1, -1, 1]
determinant 3
tricolorable True
error InvalidInput in crossings: a label is outside 1..=2n
```

## Types

- `PdCode`: a diagram. `PdCode.Of(crossings)` takes one array of four labels for each crossing. A result also has `Signs`, one sign for each crossing.
- `Braid`: a braid word. It has `Strands` and `Letters`. `Braid.Of(strands, letters)` takes a `ReadOnlySpan<int>`.
- `Laurent`: a polynomial with `Low`, the lowest power, and `Coeffs`, the coefficients from there up.
- `Poly2`: a polynomial in v and z. `Coefficient(a, b)` gives the coefficient of v^a z^b.
- `RemovedKinks`: the result of `RemoveKinks`, with `Diagram` and `Circles`.

All of them are `readonly record struct` types. A whole number that can be larger than 2^64 comes back as a `UInt128`. The library has no real-number input or output, so there is no `double` or `float` form of a function.

## How to read an error

A call that the library rejects throws `KnotsException`. The number codes of the C library never reach you. You get these:

- `Kind`: `InvalidInput` (an input is wrong), `NoValue` (there is no result that fits), `NullPointer`, `Panic` or `UnknownError`.
- `Argument`: the zero-based position of the argument that is wrong, or -1.
- `Field` and `Reason`: the name of the input and the reason in plain words.
- `Expected`, `Found`, `Index`, `ExpectedValue` and `FoundValue`: extra facts, or null when the library gives none.

The example above shows one error: the label 9 is too large for a diagram of one crossing. The process goes on after an error.

## Threads and memory

Each call has its own buffers, and no memory stays after the call. The methods have no shared state, so you can call them from more than one thread at the same time.

## Functions

Each function has a static method of the same name in PascalCase in the class `Knots`. The plain words and the inputs are the same as for the other languages. A PD code in the text means a `PdCode`, and a braid word means a `Braid`.

The C library has no callback, so no method takes a delegate. It has no `float` form of a function, so there is no `float` overload.

### version

**C#:** `Knots.string Version()`

Gives the version text of the core library.

### error_kind and error_kind_name

The C functions `error_kind` and `error_kind_name` have no C# method. They turn a status number into a kind. The C# package does that for you and gives `KnotsException.Kind`, so no number goes back to you.

### component_count

**C#:** `Knots.ulong ComponentCount(PdCode pd)`

**In plain words:** Tells you how many separate loops the diagram has. You need it to know if you have a knot (one loop) or a link (more loops).

**Inputs:** `pd`: a PD code (a checked list of crossings, 0 to 64 crossings).

**Result:** A whole number: the count of loops. The empty diagram gives 1 (the unknot).

**It fails when:** It does not fail. The PD code is checked when you build it.

**Method:** It follows each loop from edge to edge and counts the loops.

### writhe

**C#:** `Knots.int Writhe(PdCode pd)`

**In plain words:** Tells you the sum of the signs of all crossings. It shows how much the diagram twists. You need it to turn a bracket into a Jones polynomial.

**Inputs:** `pd`: a PD code (0 to 64 crossings).

**Result:** A whole number (positive, zero or negative).

**It fails when:** It does not fail.

**Method:** It adds the sign of each crossing.

### linking_number

**C#:** `Knots.int LinkingNumber(PdCode pd, ulong i, ulong j)`

**In plain words:** Tells you how many times two loops of a link wind around each other. You need it when a link has two or more loops.

**Inputs:** `pd`: a PD code (0 to 64 crossings). `i` and `j`: the numbers of two loops, counted from 0. Each must be below the loop count, and they must differ.

**Result:** A whole number: half the sum of the signs of the crossings between the two loops.

**It fails when:** `i` is not below the loop count. `j` is not below the loop count, or `j` equals `i`.

**Method:** It adds the signs of the crossings that join loop `i` and loop `j`, and halves the sum.

### seifert_circle_count

**C#:** `Knots.ulong SeifertCircleCount(PdCode pd)`

**In plain words:** Tells you how many circles you get when you smooth every crossing along the direction of the string. You need it for questions about the genus and the braid index.

**Inputs:** `pd`: a PD code (0 to 64 crossings).

**Result:** A whole number: the count of circles. The empty diagram gives 1.

**It fails when:** It does not fail.

**Method:** It joins the edges that meet at each smoothed crossing and counts the groups.

## Braids

### braid_closure

**C#:** `Knots.PdCode BraidClosure(Braid b)`

**In plain words:** Turns a braid into the diagram of its closed loop. You need it when you have a braid and want a knot invariant.

**Inputs:** `b`: a braid word (2 to 16 strands, 0 to 64 letters). Each letter is a whole number with a sign. Its size is from 1 to the strand count minus 1.

**Result:** A PD code of the closure.

**It fails when:** A strand takes part in no letter, so the closure is not a valid diagram.

**Method:** It joins the top of each strand to its bottom and numbers the edges.

### exponent_sum

**C#:** `Knots.int ExponentSum(Braid b)`

**In plain words:** Tells you the number of positive letters minus the number of negative letters of a braid word. You need it as a quick check of a braid.

**Inputs:** `b`: a braid word (2 to 16 strands, 0 to 64 letters).

**Result:** A whole number from -64 to 64.

**It fails when:** It does not fail.

**Method:** It counts the letters by sign.

### handle_reduce

**C#:** `Knots.Braid HandleReduce(Braid b)`

**In plain words:** Makes a braid word shorter without a change of the braid. You need it when you want a simpler word.

**Inputs:** `b`: a braid word (2 to 16 strands, 0 to 64 letters).

**Result:** A new braid word with the same number of strands.

**It fails when:** The work needs more than 4096 letters. The result has more than 64 letters.

**Method:** It uses Dehornoy handle reduction: it removes handles one at a time.

### is_trivial_braid

**C#:** `Knots.bool IsTrivialBraid(Braid b)`

**In plain words:** Tells you if a braid does nothing, so that it is the same as no crossings at all. You need it to test a long word.

**Inputs:** `b`: a braid word (2 to 16 strands, 0 to 64 letters).

**Result:** `true` when the braid is the identity, `false` when it is not.

**It fails when:** The work needs more than 4096 letters.

**Method:** It reduces the word by handle reduction and tests whether no letters stay.

### braids_equal

**C#:** `Knots.bool BraidsEqual(Braid a, Braid b)`

**In plain words:** Tells you if two braid words give the same braid, even when they look different. You need it to compare two words.

**Inputs:** `a` and `b`: two braid words with the same number of strands (2 to 16). Each has 0 to 64 letters.

**Result:** `true` when both words give the same braid.

**It fails when:** The two words have different numbers of strands. The work needs more than 4096 letters.

**Method:** It reduces the word of `a` inverse followed by `b`, and tests whether the result is the identity.

### sigma_compare

**C#:** `Knots.int SigmaCompare(Braid a, Braid b)`

**In plain words:** Tells you which of two braids is smaller in the Dehornoy order. You need it to sort braids.

**Inputs:** `a` and `b`: two braid words with the same number of strands (2 to 16). Each has 0 to 64 letters.

**Result:** `Less`, `Equal` or `Greater`.

**It fails when:** The two words have different numbers of strands. The work needs more than 4096 letters.

**Method:** It reduces `a` inverse followed by `b` and reads the sign of the first letter of the result.

### burau_matrix

**C#:** `Knots.Laurent[] BurauMatrix(Braid b)`

**In plain words:** Gives you the Burau matrix of a braid: a table of polynomials that describes the braid. You need it for algebra work on braids.

**Inputs:** `b`: a braid word (2 to 16 strands, 0 to 64 letters). `out`: a buffer for the table, with at least strands times strands entries.

**Result:** The count of entries written. The table goes in `out`, row by row.

**It fails when:** `out` is too short. A coefficient or a polynomial is too large for its type.

**Method:** It multiplies one small matrix for each letter.

## Polynomial invariants of a knot or link

### alexander_polynomial

**C#:** `Knots.Laurent AlexanderPolynomial(PdCode pd)`

**In plain words:** Gives you the Alexander polynomial, a formula that is the same for the same knot. You need it to tell two knots apart.

**Inputs:** `pd`: a PD code of a knot (one loop), with 0 to 20 crossings.

**Result:** A Laurent polynomial in `t`. The unknot gives 1.

**It fails when:** The diagram is a link. It has more than 20 crossings. A number is too large for its type.

**Method:** It builds the Alexander matrix, removes one row and one column, and takes the determinant exactly.

### conway_polynomial

**C#:** `Knots.Laurent ConwayPolynomial(PdCode pd)`

**In plain words:** Gives you the Conway polynomial, the same knot formula in another letter. You need it when you want small whole numbers in front of the powers of `z`.

**Inputs:** `pd`: a PD code of a knot (one loop), with 0 to 20 crossings.

**Result:** A polynomial in `z`. The unknot gives 1.

**It fails when:** The diagram is a link. It has more than 20 crossings. A number is too large for its type, or the result has too many terms.

**Method:** It computes the Alexander polynomial and writes it in `z`.

### knot_determinant

**C#:** `Knots.ulong KnotDeterminant(PdCode pd)`

**In plain words:** Gives you one whole number of a knot. You need it as a quick test: different numbers mean different knots.

**Inputs:** `pd`: a PD code of a knot (one loop), with 0 to 20 crossings.

**Result:** A whole number. The unknot gives 1.

**It fails when:** The diagram is a link. It has more than 20 crossings. The number is too large for its type.

**Method:** It takes the absolute value of the Alexander polynomial at -1.

### arf_invariant

**C#:** `Knots.int ArfInvariant(PdCode pd)`

**In plain words:** Tells you the Arf invariant of a knot: 0 or 1. You need it to tell apart some knots that other numbers do not separate.

**Inputs:** `pd`: a PD code of a knot (one loop), with 0 to 20 crossings.

**Result:** 0 or 1.

**It fails when:** The diagram is a link. It has more than 20 crossings. A number is too large for its type.

**Method:** It reads the coefficient of `z` squared in the Conway polynomial, modulo 2.

### kauffman_bracket

**C#:** `Knots.Laurent KauffmanBracket(PdCode pd)`

**In plain words:** Gives you the Kauffman bracket, a raw formula that you make from the diagram. You need it as the first step of the Jones polynomial.

**Inputs:** `pd`: a PD code with 0 to 24 crossings. It can be a link.

**Result:** A Laurent polynomial in `A`. The unknot gives 1.

**It fails when:** The diagram has more than 24 crossings. A number is too large, or the result has too many terms.

**Method:** It sums over all smoothings of all crossings. That is 2 to the power of the crossing count states.

### jones_polynomial

**C#:** `Knots.Laurent JonesPolynomial(PdCode pd)`

**In plain words:** Gives you the Jones polynomial, a well known knot formula. You need it to tell a knot from its mirror image, and to tell many knots apart.

**Inputs:** `pd`: a PD code with 0 to 24 crossings. It can be a link.

**Result:** A Laurent polynomial in `s`, where `s` squared is `t`. For a knot all powers are even.

**It fails when:** The diagram has more than 24 crossings. A number is too large, or the result has too many terms.

**Method:** It computes the bracket and multiplies it by a factor that uses the writhe.

### homfly_polynomial

**C#:** `Knots.Poly2 HomflyPolynomial(PdCode pd)`

**In plain words:** Gives you the HOMFLY-PT polynomial, a formula with two letters. It holds more than the Jones and Alexander formulas. You need it for a fine test of two knots.

**Inputs:** `pd`: a PD code with 0 to 20 crossings. It can be a link.

**Result:** A polynomial in `v` and `z` with exact whole coefficients. The powers of `v` run from -32 to 31, and the powers of `z` from -12 to 19.

**It fails when:** The diagram has more than 20 crossings. A coefficient is too large. A power is outside the range.

**Method:** It uses the skein rule: it changes a crossing and smooths it, step by step.

### braid_index_lower_bound

**C#:** `Knots.ulong BraidIndexLowerBound(PdCode pd)`

**In plain words:** Tells you the least number of strands that a braid needs to make this knot. The true number is this number or more. You need it to judge how complex a knot is.

**Inputs:** `pd`: a PD code with 0 to 20 crossings.

**Result:** A whole number, at least 1. The unknot gives 1.

**It fails when:** The diagram has more than 20 crossings. The HOMFLY-PT polynomial does not fit its type.

**Method:** It takes the width of the `v` powers of the HOMFLY-PT polynomial, halves it and adds 1.

## Tests and changes on a diagram

### is_alternating

**C#:** `Knots.bool IsAlternating(PdCode pd)`

**In plain words:** Tells you if the string goes over, under, over, under all along each loop. You need it because alternating knots have simpler rules.

**Inputs:** `pd`: a PD code (0 to 64 crossings).

**Result:** `true` or `false`. The empty diagram gives `true`.

**It fails when:** It does not fail.

**Method:** It follows each loop and checks that each crossing swaps over and under.

### kink_count

**C#:** `Knots.ulong KinkCount(PdCode pd)`

**In plain words:** Tells you how many small twists a diagram has. You need it to see if you can make the diagram simpler.

**Inputs:** `pd`: a PD code (0 to 64 crossings).

**Result:** A whole number.

**It fails when:** It does not fail.

**Method:** It looks for a crossing whose two edges join each other.

### remove_kinks

**C#:** `Knots.RemovedKinks RemoveKinks(PdCode pd)`

**In plain words:** Removes all small twists from a diagram. You need it as a first step, because a diagram with fewer crossings runs faster in the other functions.

**Inputs:** `pd`: a PD code (0 to 64 crossings).

**Result:** A pair: the new diagram and the count of kinks that it removed.

**It fails when:** A smoothing in the work does not give a valid diagram.

**Method:** It smooths the crossing of each kink, one at a time, until none is left.

### mirror

**C#:** `Knots.PdCode Mirror(PdCode pd)`

**In plain words:** Gives you the mirror image of a diagram. You need it to test if a knot is the same as its mirror image.

**Inputs:** `pd`: a PD code (0 to 64 crossings).

**Result:** A new PD code with each crossing changed from over to under. The labels stay.

**It fails when:** It does not fail.

**Method:** It swaps the over and under strand at each crossing.

### is_plus_adequate

**C#:** `Knots.bool IsPlusAdequate(PdCode pd)`

**In plain words:** Tells you if a diagram passes the plus adequacy test. A diagram that passes it shows its crossing count in the Jones polynomial. You need it to know how good a diagram is.

**Inputs:** `pd`: a PD code (0 to 64 crossings).

**Result:** `true` or `false`.

**It fails when:** It does not fail.

**Method:** It smooths each crossing the A way, and tests that the two arcs at each crossing lie on different circles.

### is_minus_adequate

**C#:** `Knots.bool IsMinusAdequate(PdCode pd)`

**In plain words:** Tells you if a diagram passes the minus adequacy test. It is the same test with the other smoothing. You need it together with `is_plus_adequate`.

**Inputs:** `pd`: a PD code (0 to 64 crossings).

**Result:** `true` or `false`.

**It fails when:** It does not fail.

**Method:** It smooths each crossing the B way, and tests that the two arcs at each crossing lie on different circles.

### all_a_state_circles

**C#:** `Knots.ulong AllAStateCircles(PdCode pd)`

**In plain words:** Tells you how many circles you get when you smooth every crossing the A way. You need it for the adequacy tests and for the width of the bracket.

**Inputs:** `pd`: a PD code (0 to 64 crossings).

**Result:** A whole number. The empty diagram gives 1.

**It fails when:** It does not fail.

**Method:** It joins the edges of each smoothing and counts the groups.

### all_b_state_circles

**C#:** `Knots.ulong AllBStateCircles(PdCode pd)`

**In plain words:** Tells you how many circles you get when you smooth every crossing the B way. You need it together with `all_a_state_circles`.

**Inputs:** `pd`: a PD code (0 to 64 crossings).

**Result:** A whole number. The empty diagram gives 1.

**It fails when:** It does not fail.

**Method:** It joins the edges of each smoothing and counts the groups.

## Fox colourings

### fox_coloring_count

**C#:** `Knots.UInt128 FoxColoringCount(PdCode pd, uint p)`

**In plain words:** Tells you how many ways you can colour the edges with numbers modulo a prime so that the colour rule holds at each crossing. You need it to tell knots apart.

**Inputs:** `pd`: a PD code (0 to 64 crossings). `p`: a prime from 2 to 65535.

**Result:** A whole number. It includes the colourings that use one colour only. The unknot gives `p`.

**It fails when:** `p` is not a prime below 65536. The count does not fit its type.

**Method:** It solves the colour rule as a set of linear equations modulo `p`.

### fox_coloring_count_mod

**C#:** `Knots.UInt128 FoxColoringCountMod(PdCode pd, uint n)`

**In plain words:** Tells you the same count for any modulus, not only a prime. You need it when you work modulo 4, 6 or 9.

**Inputs:** `pd`: a PD code (0 to 64 crossings). `n`: a whole number from 2 to 65535.

**Result:** A whole number. It includes the colourings that use one colour only. The unknot gives `n`.

**It fails when:** `n` is outside the range 2 to 65535. The count does not fit its type.

**Method:** It reduces the equations for each prime power of `n` and combines the results.

### is_fox_colorable

**C#:** `Knots.bool IsFoxColorable(PdCode pd, uint n)`

**In plain words:** Tells you if a diagram has a colouring with at least two different colours modulo `n`. You need it for a quick yes or no.

**Inputs:** `pd`: a PD code (0 to 64 crossings). `n`: a whole number from 2 to 65535.

**Result:** `true` or `false`.

**It fails when:** `n` is outside the range 2 to 65535.

**Method:** It compares the number of colourings with the number of one-colour ones.

### is_tricolorable

**C#:** `Knots.bool IsTricolorable(PdCode pd)`

**In plain words:** Tells you if a diagram can be coloured with three colours and at least two different colours. You need it to prove that a knot is not the unknot.

**Inputs:** `pd`: a PD code (0 to 64 crossings).

**Result:** `true` or `false`.

**It fails when:** It does not fail.

**Method:** It checks for a colouring modulo 3 that is not constant.

## F# and Visual Basic

The assembly works from every .NET language. In F#:

```fsharp
open RiceMath.Knots

let trefoil = PdCode.Of [| [| 1; 5; 2; 4 |]; [| 3; 1; 4; 6 |]; [| 5; 3; 6; 2 |] |]
let alexander = Knots.AlexanderPolynomial trefoil
printfn "lowest power %d, determinant %d" alexander.Low (Knots.KnotDeterminant trefoil)
```

It prints `lowest power -1, determinant 3`. In Visual Basic:

```vb
Imports RiceMath.Knots

Module Program
    Sub Main()
        Dim trefoil = PdCode.Of({ {1, 5, 2, 4}, {3, 1, 4, 6}, {5, 3, 6, 2} })
        Dim alexander = Knots.AlexanderPolynomial(trefoil)
        Console.WriteLine("lowest power " & alexander.Low & ", determinant " & Knots.KnotDeterminant(trefoil))
    End Sub
End Module
```

It prints `lowest power -1, determinant 3`.

## Release notes

Newest first.

- **Unreleased:** the first version of the C# package, with all the functions of the C library except `error_kind` and `error_kind_name`.

## Help

Ask a question or report a fault on the [issues page](https://github.com/ricemath/ricemath-knots/issues). The sources of this page are at <https://github.com/ricemath/ricemath-knots/tree/main/csharp>.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-knots/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-knots/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
