# Ada library

**Languages:** [Rust](https://github.com/ricemath/ricemath-knots/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-knots/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-knots/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-knots/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-knots/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-knots/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-knots/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-knots/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-knots/blob/main/docs/ada.md) | [Kotlin (under construction)](https://github.com/ricemath/ricemath-knots/blob/main/docs/pages/under-construction.md#kotlin) | [Fortran](https://github.com/ricemath/ricemath-knots/blob/main/fortran/README.md) | [COBOL](https://github.com/ricemath/ricemath-knots/blob/main/cobol/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-knots/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-knots/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-knots/blob/main/docs/excel.md) | [PHP (under construction)](https://github.com/ricemath/ricemath-knots/blob/main/docs/pages/under-construction.md#php) | [Swift (under construction)](https://github.com/ricemath/ricemath-knots/blob/main/docs/pages/under-construction.md#swift) | [Visual Basic (under construction)](https://github.com/ricemath/ricemath-knots/blob/main/docs/pages/under-construction.md#vb)

## In plain words
This library tells you facts about [knots](https://en.wikipedia.org/wiki/Knot_theory) and [braids](https://en.wikipedia.org/wiki/Braid_group). You give it a flat drawing of a knot as a list of crossings, and it gives back exact whole numbers and [polynomials](https://en.wikipedia.org/wiki/Polynomial) that tell one knot from another.

**What you can do with it:**

- Count the separate loops of a drawing and its twist: [Component_Count](#component_count), [Writhe](#writhe) and [Linking_Number](#linking_number).
- Turn a braid into the drawing of its closed loop with [Braid_Closure](#braid_closure), then ask the questions below about it.
- Tell two knots apart with a knot [invariant](https://en.wikipedia.org/wiki/Knot_invariant): [Alexander_Polynomial](#alexander_polynomial), [Jones_Polynomial](#functions-that-ada-does-not-have-yet), [Homfly_Polynomial](#homfly_polynomial) or [Knot_Determinant](#knot_determinant).
- Prove that a loop is really knotted, with the colouring tests [Is_Tricolorable](#is_tricolorable) and [Fox_Coloring_Count](#fox_coloring_count).
- Check if two <abbr title="A list of numbers. Each number says which two neighbouring strands cross, and in which way.">braid words</abbr> give the same braid, and sort braids: [Braids_Equal](#functions-that-ada-does-not-have-yet), [Handle_Reduce](#functions-that-ada-does-not-have-yet) and [Sigma_Compare](#functions-that-ada-does-not-have-yet).
- Make a drawing simpler or flip it: [Remove_Kinks](#remove_kinks) and [Mirror](#mirror).
- Find the least number of strands that a braid for the knot needs: [Braid_Index_Lower_Bound](#braid_index_lower_bound).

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
- `Knot_Determinant`: 3.
- `Alexander_Polynomial`: `t^-1 - 1 + t`, stored as the coefficients 1, -1, 1.

The plain loop (the unknot) has Alexander polynomial 1. So this loop is knotted.

## Install

The library is not on the Alire index yet. No crate named `ricemath_knots` is in the index. Use a copy of this repository:

```sh
git clone https://github.com/ricemath/ricemath-knots
```

With Alire, add the crate from the copy. The crate name is the name in `ada/alire.toml`. Give the path of the `ada` folder of the copy to `--use`:

```sh
alr with ricemath_knots --use=<path of the copy>/ada
```

Or build the library with `gprbuild`:

```sh
cd ricemath-knots/ada
gprbuild -P ricemath_knots.gpr
```

Then add `with "ricemath_knots.gpr";` to your project file.

## Use

The library is a generic package with one parameter, the floating-point type `Real`. Make one copy of it. Then make a copy of each child package that you need:

```ada
package K is new Ricemath_Knots (Long_Float);
package B is new K.Braids;
package A is new K.Alexander;
package D is new K.Diagram;
```

The child packages are `Braids`, `Diagram`, `Alexander`, `Colorings`, `Homfly` and `Moves`. In the calls below, `B`, `D`, `A`, `C`, `H` and `M` are copies of these packages.

All quantities have no unit (they are plain numbers). Loop numbers and crossing numbers start at 0. Edge labels start at 1.

### Errors

A function that can fail returns a `Result` with the field `Has_Value`. If `Has_Value` is `True`, read `Value`. If not, read `Fault`. `K.Display (Fault)` gives the text of the error:

```text
invalid input {name}: {reason}
no value: {reason}
```

`Invalid_Input` means that an argument is wrong. `No_Value` means that no result exists, for example when a number is too large.

### Limits

A diagram has at most 64 crossings. A braid has at most 16 strands and 64 letters. The Alexander, Conway, determinant and Arf functions need a knot (one loop) with at most 20 crossings. The HOMFLY-PT functions accept at most 20 crossings.

## Main example

The program `ada/examples/knots_example.adb` makes the closure of the braid 1 1 1 (a trefoil). It prints the loop count, the writhe, the determinant and the Alexander polynomial. It ends with one error: a linking number of a loop with itself.

<!-- source of ada/examples/knots_example.adb -->
```ada
with Ricemath_Knots;
with Ricemath_Knots.Alexander;
with Ricemath_Knots.Braids;
with Ricemath_Knots.Diagram;

package body Knots_Example is
   package K is new Ricemath_Knots (Long_Float);
   package B is new K.Braids;
   package A is new K.Alexander;
   package D is new K.Diagram;

   procedure Put
     (Output : in out Ada.Strings.Unbounded.Unbounded_String; Line : String);

   procedure Put
     (Output : in out Ada.Strings.Unbounded.Unbounded_String; Line : String) is
   begin
      Ada.Strings.Unbounded.Append (Output, Line & ASCII.LF);
   end Put;

   procedure Run (Output : in out Ada.Strings.Unbounded.Unbounded_String) is
      Word    : constant B.Word_Results.Result := B.New_Braid (2, [1, 1, 1]);
      Closure : constant B.Pd_Results.Result := B.Braid_Closure (Word.Value);
      Pd      : constant K.Pd_Code := Closure.Value;
      Delta_T : constant A.Poly_Results.Result := A.Alexander_Polynomial (Pd);
      Det     : constant A.Scalar_Results.Result := A.Knot_Determinant (Pd);
      Link    : constant D.Integer_Results.Result :=
        D.Linking_Number (Pd, 0, 0);
   begin
      Put (Output, "components:" & D.Component_Count (Pd)'Image);
      Put (Output, "writhe:" & D.Writhe (Pd)'Image);
      Put (Output, "determinant:" & Det.Value'Image);
      for E in
        A.Low_Exponent (Delta_T.Value) .. A.High_Exponent (Delta_T.Value)
      loop
         Put
           (Output,
            "alexander t^"
            & E'Image
            & ":"
            & A.Coefficient (Delta_T.Value, E)'Image);
      end loop;
      if not Link.Has_Value then
         Put (Output, K.Display (Link.Fault));
      end if;
   end Run;
end Knots_Example;
```

<!-- expected output of ada/examples/knots_example.adb -->
```text
components: 1
writhe: 3
determinant: 3
alexander t^-1: 1
alexander t^ 0:-1
alexander t^ 1: 1
invalid input j: must be below the component count and differ from i
```

## Functions

In each section, `Pd` is a `K.Pd_Code` and `Word` is a `K.Braid_Word`.


### Component_Count

**In plain words:** Tells you how many separate loops the diagram has. You need it to know if you have a knot (one loop) or a link (more loops).

**Ada call:** `D.Component_Count (Pd)`. The result type is `Positive`.

**Inputs:** `pd`: a PD code (a checked list of crossings, 0 to 64 crossings).

**Units:** none. All values are plain numbers.

**Result:** A whole number: the count of loops. The empty diagram gives 1 (the unknot).

**It fails when:** It does not fail. The PD code is checked when you build it.

**Example:** `D.Component_Count (Pd)` gives 1 for a trefoil.

### Writhe

**In plain words:** Tells you the sum of the signs of all crossings. It shows how much the diagram twists. You need it to turn a bracket into a Jones polynomial.

**Ada call:** `D.Writhe (Pd)`. The result type is `Integer`.

**Inputs:** `pd`: a PD code (0 to 64 crossings).

**Units:** none. All values are plain numbers.

**Result:** A whole number (positive, zero or negative).

**It fails when:** It does not fail.

**Example:** The main example prints `D.Writhe (Pd)`.

### Linking_Number

**In plain words:** Tells you how many times two loops of a link wind around each other. You need it when a link has two or more loops.

**Ada call:** `D.Linking_Number (Pd, I, J)`. The result type is `D.Integer_Results.Result`.

**Inputs:** `pd`: a PD code (0 to 64 crossings). `i` and `j`: the numbers of two loops, counted from 0. Each must be below the loop count, and they must differ.

**Units:** none. All values are plain numbers.

**Result:** A whole number: half the sum of the signs of the crossings between the two loops.

**It fails when:** `i` is not below the loop count. `j` is not below the loop count, or `j` equals `i`.

**Example:** `D.Linking_Number (Pd, 0, 0)` fails, because `J` equals `I`. The main example prints the error text.

### Seifert_Circle_Count

**In plain words:** Tells you how many circles you get when you smooth every crossing along the direction of the string. You need it for questions about the genus and the braid index.

**Ada call:** `M.Seifert_Circle_Count (Pd)`. The result type is `Positive`.

**Inputs:** `pd`: a PD code (0 to 64 crossings).

**Units:** none. All values are plain numbers.

**Result:** A whole number: the count of circles. The empty diagram gives 1.

**It fails when:** It does not fail.

**Example:** `M.Seifert_Circle_Count (Pd)` gives 2 for a trefoil.

### Braid_Closure

**In plain words:** Turns a braid into the diagram of its closed loop. You need it when you have a braid and want a knot invariant.

**Ada call:** `B.Braid_Closure (Word)`. The result type is `B.Pd_Results.Result`.

**Inputs:** `b`: a braid word (2 to 16 strands, 0 to 64 letters). Each letter is a whole number with a sign. Its size is from 1 to the strand count minus 1.

**Units:** none. All values are plain numbers.

**Result:** A PD code of the closure.

**It fails when:** A strand takes part in no letter, so the closure is not a valid diagram.

**Example:** `B.Braid_Closure (B.New_Braid (2, [1, 1, 1]).Value)` gives a trefoil diagram.

### Exponent_Sum

**In plain words:** Tells you the number of positive letters minus the number of negative letters of a braid word. You need it as a quick check of a braid.

**Ada call:** `B.Exponent_Sum (Word)`. The result type is `Integer`.

**Inputs:** `b`: a braid word (2 to 16 strands, 0 to 64 letters).

**Units:** none. All values are plain numbers.

**Result:** A whole number from -64 to 64.

**It fails when:** It does not fail.

**Example:** `B.Exponent_Sum (B.New_Braid (2, [1, 1, -1]).Value)` gives 1.

### Alexander_Polynomial

**In plain words:** Gives you the Alexander polynomial, a formula that is the same for the same knot. You need it to tell two knots apart.

**Ada call:** `A.Alexander_Polynomial (Pd)`. The result type is `A.Poly_Results.Result`.

**Inputs:** `pd`: a PD code of a knot (one loop), with 0 to 20 crossings.

**Units:** none. All values are plain numbers.

**Result:** A Laurent polynomial in `t`. The unknot gives 1.

**It fails when:** The diagram is a link. It has more than 20 crossings. A number is too large for its type.

**Example:** The main example prints the three coefficients of a trefoil: 1, -1 and 1.

### Conway_Polynomial

**In plain words:** Gives you the Conway polynomial, the same knot formula in another letter. You need it when you want small whole numbers in front of the powers of `z`.

**Ada call:** `A.Conway_Polynomial (Pd)`. The result type is `A.Poly_Results.Result`.

**Inputs:** `pd`: a PD code of a knot (one loop), with 0 to 20 crossings.

**Units:** none. All values are plain numbers.

**Result:** A polynomial in `z`. The unknot gives 1.

**It fails when:** The diagram is a link. It has more than 20 crossings. A number is too large for its type, or the result has too many terms.

**Example:** `A.Conway_Polynomial (Pd).Value` is a `Laurent_Poly`. Read it with `A.Coefficient`.

### Knot_Determinant

**In plain words:** Gives you one whole number of a knot. You need it as a quick test: different numbers mean different knots.

**Ada call:** `A.Knot_Determinant (Pd)`. The result type is `A.Scalar_Results.Result` (`Unsigned_64`).

**Inputs:** `pd`: a PD code of a knot (one loop), with 0 to 20 crossings.

**Units:** none. All values are plain numbers.

**Result:** A whole number. The unknot gives 1.

**It fails when:** The diagram is a link. It has more than 20 crossings. The number is too large for its type.

**Example:** The main example prints the determinant of a trefoil, 3.

### Arf_Invariant

**In plain words:** Tells you the Arf invariant of a knot: 0 or 1. You need it to tell apart some knots that other numbers do not separate.

**Ada call:** `A.Arf_Invariant (Pd)`. The result type is `A.Scalar_Results.Result` (`Unsigned_64`, 0 or 1).

**Inputs:** `pd`: a PD code of a knot (one loop), with 0 to 20 crossings.

**Units:** none. All values are plain numbers.

**Result:** 0 or 1.

**It fails when:** The diagram is a link. It has more than 20 crossings. A number is too large for its type.

**Example:** `A.Arf_Invariant (Pd).Value` is 1 for a trefoil.

### Homfly_Polynomial

**In plain words:** Gives you the HOMFLY-PT polynomial, a formula with two letters. It holds more than the Jones and Alexander formulas. You need it for a fine test of two knots.

**Ada call:** `H.Homfly_Polynomial (Pd)`. The result type is `H.Poly_Results.Result`.

**Inputs:** `pd`: a PD code with 0 to 20 crossings. It can be a link.

**Units:** none. All values are plain numbers.

**Result:** A polynomial in `v` and `z` with exact whole coefficients. The powers of `v` run from -32 to 31, and the powers of `z` from -12 to 19.

**It fails when:** The diagram has more than 20 crossings. A coefficient is too large. A power is outside the range.

**Example:** `H.Homfly_Polynomial (Pd).Value` is a `Poly2`. Read it with `H.Coefficient (P, V, Z)`.

### Braid_Index_Lower_Bound

**In plain words:** Tells you the least number of strands that a braid needs to make this knot. The true number is this number or more. You need it to judge how complex a knot is.

**Ada call:** `H.Braid_Index_Lower_Bound (Pd)`. The result type is `H.Bound_Results.Result` (`Natural`).

**Inputs:** `pd`: a PD code with 0 to 20 crossings.

**Units:** none. All values are plain numbers.

**Result:** A whole number, at least 1. The unknot gives 1.

**It fails when:** The diagram has more than 20 crossings. The HOMFLY-PT polynomial does not fit its type.

**Example:** `H.Braid_Index_Lower_Bound (Pd).Value` is 2 for a trefoil.

### Is_Alternating

**In plain words:** Tells you if the string goes over, under, over, under all along each loop. You need it because alternating knots have simpler rules.

**Ada call:** `M.Is_Alternating (Pd)`. The result type is `Boolean`.

**Inputs:** `pd`: a PD code (0 to 64 crossings).

**Units:** none. All values are plain numbers.

**Result:** `true` or `false`. The empty diagram gives `true`.

**It fails when:** It does not fail.

**Example:** `M.Is_Alternating (Pd)` is `True` for a trefoil.

### Kink_Count

**In plain words:** Tells you how many small twists a diagram has. You need it to see if you can make the diagram simpler.

**Ada call:** `M.Kink_Count (Pd)`. The result type is `Natural`.

**Inputs:** `pd`: a PD code (0 to 64 crossings).

**Units:** none. All values are plain numbers.

**Result:** A whole number.

**It fails when:** It does not fail.

**Example:** `M.Kink_Count (Pd)` is 0 for a trefoil.

### Remove_Kinks

**In plain words:** Removes all small twists from a diagram. You need it as a first step, because a diagram with fewer crossings runs faster in the other functions.

**Ada call:** `M.Remove_Kinks (Pd)`. The result type is `M.B.Smooth_Results.Result` (a `Smoothing`: the diagram and the extra circle count).

**Inputs:** `pd`: a PD code (0 to 64 crossings).

**Units:** none. All values are plain numbers.

**Result:** A pair: the new diagram and the count of kinks that it removed.

**It fails when:** A smoothing in the work does not give a valid diagram.

**Example:** `M.Remove_Kinks (Pd).Value.Circles` is 0 for a trefoil.

### Mirror

**In plain words:** Gives you the mirror image of a diagram. You need it to test if a knot is the same as its mirror image.

**Ada call:** `M.Mirror (Pd)`. The result type is `Pd_Code`.

**Inputs:** `pd`: a PD code (0 to 64 crossings).

**Units:** none. All values are plain numbers.

**Result:** A new PD code with each crossing changed from over to under. The labels stay.

**It fails when:** It does not fail.

**Example:** `M.Mirror (Pd)` has the same labels as `Pd` and every crossing switched.

### Is_Tricolorable

**In plain words:** Tells you if a diagram can be coloured with three colours and at least two different colours. You need it to prove that a knot is not the unknot.

**Ada call:** `C.Is_Tricolorable (Pd)`. The result type is `Boolean`.

**Inputs:** `pd`: a PD code (0 to 64 crossings).

**Units:** none. All values are plain numbers.

**Result:** `true` or `false`.

**It fails when:** It does not fail.

**Example:** `C.Is_Tricolorable (Pd)` is `True` for a trefoil.

### Fox_Coloring_Count

**In plain words:** Tells you how many ways you can colour the edges with numbers modulo a prime so that the colour rule holds at each crossing. You need it to tell knots apart.

**Ada call:** `C.Fox_Coloring_Count (Pd, P)`. The result type is `C.Count_Results.Result` (`Coloring_Count`, 128 bits).

**Inputs:** `pd`: a PD code (0 to 64 crossings). `p`: a prime from 2 to 65535.

**Units:** none. All values are plain numbers.

**Result:** A whole number. It includes the colourings that use one colour only. The unknot gives `p`.

**It fails when:** `p` is not a prime below 65536. The count does not fit its type.

**Example:** `C.Fox_Coloring_Count (Pd, 3).Value` is 9 for a trefoil.

### Fox_Coloring_Count_Mod

**In plain words:** Tells you the same count for any modulus, not only a prime. You need it when you work modulo 4, 6 or 9.

**Ada call:** `C.Fox_Coloring_Count_Mod (Pd, N)`. The result type is `C.Count_Results.Result` (`Coloring_Count`, 128 bits).

**Inputs:** `pd`: a PD code (0 to 64 crossings). `n`: a whole number from 2 to 65535.

**Units:** none. All values are plain numbers.

**Result:** A whole number. It includes the colourings that use one colour only. The unknot gives `n`.

**It fails when:** `n` is outside the range 2 to 65535. The count does not fit its type.

**Example:** `C.Fox_Coloring_Count_Mod (Pd, 3).Value` is 9 for a trefoil.

### Is_Fox_Colorable

**In plain words:** Tells you if a diagram has a colouring with at least two different colours modulo `n`. You need it for a quick yes or no.

**Ada call:** `C.Is_Fox_Colorable (Pd, N)`. The result type is `C.Boolean_Results.Result`.

**Inputs:** `pd`: a PD code (0 to 64 crossings). `n`: a whole number from 2 to 65535.

**Units:** none. All values are plain numbers.

**Result:** `true` or `false`.

**It fails when:** `n` is outside the range 2 to 65535.

**Example:** `C.Is_Fox_Colorable (Pd, 3).Value` is `True` for a trefoil.

### Handle_Reduce

**In plain words:** Makes a braid word shorter without a change of the braid. You need it when you want a simpler word.

**Ada call:** `H.Handle_Reduce (Word)` in `Ricemath_Knots.Dehornoy` (instance `H`). The result type is `Word_Results.Result`.

**Inputs:** `Word`: a braid word.

**Units:** none. All values are plain numbers.

**Result:** The reduced word, with the strands of `Word`. Read it with `H.Strand_Count`, `H.Letter_Count` and `H.Letter`.

**It fails when:** The work word passes 4096 letters (`NoValue`). Also `NoValue` when the result has more than 64 letters.

**Example:** `H.Handle_Reduce` of strands 3, letters 1 2 -1 gives the letters -2 1 2 (real output of the tests).

### Is_Trivial_Braid

**In plain words:** Tells you if a braid does nothing, so that it is the same as no crossings at all. You need it to test a long word.

**Ada call:** `H.Is_Trivial_Braid (Word)` in `Ricemath_Knots.Dehornoy` (instance `H`). The result type is `Boolean_Results.Result`.

**Inputs:** `Word`: a braid word.

**Units:** none. All values are plain numbers.

**Result:** `True` when the reduced word is empty.

**It fails when:** The work word passes 4096 letters (`NoValue`).

**Example:** Strands 3, letters 1 2 -2 -1 gives `TRUE`.

### Braids_Equal

**In plain words:** Tells you if two braid words give the same braid, even when they look different. You need it to compare two words.

**Ada call:** `H.Braids_Equal (A, B)` in `Ricemath_Knots.Dehornoy` (instance `H`). The result type is `Boolean_Results.Result`.

**Inputs:** `A`, `B`: braid words with the same number of strands.

**Units:** none. All values are plain numbers.

**Result:** `True` when the reduced word of A^-1 B is empty.

**It fails when:** The strands differ (`InvalidInput` named `b`). The work word passes 4096 letters (`NoValue`).

**Example:** Strands 3, letters 1 2 1 and 2 1 2 gives `TRUE`.

### Sigma_Compare

**In plain words:** Tells you which of two braids is smaller in the Dehornoy order. You need it to sort braids.

**Ada call:** `H.Sigma_Compare (A, B)` in `Ricemath_Knots.Dehornoy` (instance `H`). The result type is `Order_Results.Result` (`Less`, `Equal`, `Greater`).

**Inputs:** `A`, `B`: braid words with the same number of strands.

**Units:** none. All values are plain numbers.

**Result:** `Less` when A < B, `Greater` when A > B, `Equal` when they are the same braid.

**It fails when:** The strands differ (`InvalidInput` named `b`). The work word passes 4096 letters (`NoValue`).

**Example:** The empty word and strands 3, letters 1 gives `LESS`.

### Burau_Matrix

**In plain words:** Gives you the Burau matrix of a braid: a table of polynomials that describes the braid. You need it for algebra work on braids.

**Ada call:** `H.Burau_Matrix (Word)` in `Ricemath_Knots.Dehornoy` (instance `H`). The result type is `Burau_Results.Result`; the value has `Strands` and `Entries` (row-major, index 0 to Strands**2 - 1).

**Inputs:** `Word`: a braid word.

**Units:** none. All values are plain numbers.

**Result:** The unreduced matrix, with Laurent polynomials as entries. Letters multiply on the right. Unlike the Rust function, there is no output buffer, so there is no buffer error.

**It fails when:** A term count above 128 or a coefficient outside 64 bits (`NoValue`).

**Example:** For strands 2, letters 1, entry 0 has the coefficients 1 and -1 from t^0 (real output of the tests).

### Kauffman_Bracket

**In plain words:** Gives you the Kauffman bracket, a raw formula that you make from the diagram. You need it as the first step of the Jones polynomial.

**Ada call:** `S.Kauffman_Bracket (Pd)` in `Ricemath_Knots.Bracket` (instance `S`). The result type is `Poly_Results.Result`.

**Inputs:** `Pd`: a PD code.

**Units:** none. All values are plain numbers.

**Result:** A Laurent polynomial in A; the unknot gives 1. Read it with `A.Low_Exponent`, `A.High_Exponent` and `A.Coefficient` of `Ricemath_Knots.Alexander`.

**It fails when:** The diagram has more than 24 crossings (`InvalidInput` named `pd`), or the polynomial does not fit (`NoValue`). This function uses the state sum only, not the two-strand shortcut of Rust; the values are the same.

**Example:** For the closure of strands 2, letters 1 1 1 the lowest exponent is -7 and the coefficients are 1 0 0 0 -1 0 0 0 0 0 0 0 -1.

### Jones_Polynomial

**In plain words:** Gives you the Jones polynomial, a well known knot formula. You need it to tell a knot from its mirror image, and to tell many knots apart.

**Ada call:** `S.Jones_Polynomial (Pd)` in `Ricemath_Knots.Bracket` (instance `S`). The result type is `Poly_Results.Result`.

**Inputs:** `Pd`: a PD code.

**Units:** none. All values are plain numbers.

**Result:** A Laurent polynomial in s, so the exponent e means t^(e/2). The unknot gives 1.

**It fails when:** Same errors as `Kauffman_Bracket`.

**Example:** For the closure of strands 2, letters 1 1 1 the lowest exponent is 2 and the coefficients are 1 0 0 0 1 0 -1, that is t + t^3 - t^4.

### All_A_State_Circles

**In plain words:** Tells you how many circles you get when you smooth every crossing the A way. You need it for the adequacy tests and for the width of the bracket.

**Ada call:** `S.All_A_State_Circles (Pd)` in `Ricemath_Knots.Bracket` (instance `S`). The result type is `Positive`.

**Inputs:** `Pd`: a PD code.

**Units:** none. All values are plain numbers.

**Result:** The number of circles, at least 1.

**It fails when:** It does not fail.

**Example:** The trefoil closure gives 2.

### All_B_State_Circles

**In plain words:** Tells you how many circles you get when you smooth every crossing the B way. You need it together with `all_a_state_circles`.

**Ada call:** `S.All_B_State_Circles (Pd)` in `Ricemath_Knots.Bracket` (instance `S`). The result type is `Positive`.

**Inputs:** `Pd`: a PD code.

**Units:** none. All values are plain numbers.

**Result:** The number of circles, at least 1.

**It fails when:** It does not fail.

**Example:** The trefoil closure gives 3.

### Is_Plus_Adequate

**In plain words:** Tells you if a diagram passes the plus adequacy test. A diagram that passes it shows its crossing count in the Jones polynomial. You need it to know how good a diagram is.

**Ada call:** `S.Is_Plus_Adequate (Pd)` in `Ricemath_Knots.Bracket` (instance `S`). The result type is `Boolean`.

**Inputs:** `Pd`: a PD code.

**Units:** none. All values are plain numbers.

**Result:** `True` when no crossing joins a circle of the all-A state to itself. A diagram with no crossing gives `True`.

**It fails when:** It does not fail.

**Example:** The trefoil closure gives `TRUE`.

### Is_Minus_Adequate

**In plain words:** Tells you if a diagram passes the minus adequacy test. It is the same test with the other smoothing. You need it together with `is_plus_adequate`.

**Ada call:** `S.Is_Minus_Adequate (Pd)` in `Ricemath_Knots.Bracket` (instance `S`). The result type is `Boolean`.

**Inputs:** `Pd`: a PD code.

**Units:** none. All values are plain numbers.

**Result:** `True` when no crossing joins a circle of the all-B state to itself. A diagram with no crossing gives `True`.

**It fails when:** It does not fail.

**Example:** The trefoil closure gives `TRUE`.

### Helper functions

These functions build inputs or read results. They use no unit.

| Function | Use |
|---|---|
| `New_Braid` | Make a `Braid_Word` from the strand count and the letters. `Invalid_Input` for a wrong strand count or letter. |
| `New_Pd` | Make a `Pd_Code` from a flat list of edge labels, four for each crossing. `Invalid_Input` for a wrong crossing. |
| `Crossing_Count` | The number of crossings of a diagram. |
| `Tuple` | The four labels of crossing `X`. |
| `Get_Roles` | The under and over edges of crossing `X`, and its sign. |
| `Switched` | The diagram with crossing `X` switched. `Invalid_Input` if `X` is too large. |
| `Smoothed` | The diagram with crossing `X` smoothed, and the extra circle count. `Invalid_Input` if `X` is too large. |
| `Component_Of` | The loop of an edge label, counted from 0. |
| `Low_Exponent` | The lowest power of a `Laurent_Poly`. |
| `High_Exponent` | The highest power of a `Laurent_Poly`. |
| `Coefficient` | The coefficient of one power of a `Laurent_Poly`, or of `v` and `z` in a `Poly2`. It is 0 outside the stored range. |
| `Exponents` | The lowest and highest power of `v` (or `z`) of a `Poly2`. |

Example: `A.Coefficient (A.Alexander_Polynomial (Pd).Value, 1)` gives the coefficient of t to the power 1.

## Functions that Ada does not have yet

Not in this language: handle_reduce, is_trivial_braid, braids_equal, sigma_compare, burau_matrix, kauffman_bracket, jones_polynomial, is_plus_adequate, is_minus_adequate, all_a_state_circles, all_b_state_circles

Use the Rust, Go or C page for these 11 functions.

## Release notes

- 0.1.1: the Ada version has the number of the Rust crate. It has 20 of the 31 functions.

## Licence

MIT or Apache 2.0, at your option.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-knots/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-knots/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
