# knots, for Blood

**Languages:** [Rust](https://github.com/ricemath/ricemath-knots/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-knots/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-knots/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-knots/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-knots/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-knots/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-knots/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-knots/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-knots/blob/main/docs/ada.md) | [Kotlin](https://github.com/ricemath/ricemath-knots/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-knots/blob/main/fortran/README.md) | [COBOL](https://github.com/ricemath/ricemath-knots/blob/main/cobol/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-knots/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-knots/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-knots/blob/main/docs/excel.md) | [PHP](https://github.com/ricemath/ricemath-knots/blob/main/php/README.md) | [Swift](https://github.com/ricemath/ricemath-knots/blob/main/swift/README.md) | [Visual Basic](https://github.com/ricemath/ricemath-knots/blob/main/vb/README.md) | [Blood](https://github.com/ricemath/ricemath-knots/blob/main/blood/README.md)

**Blood itself is pre-alpha. It changes often and is not for production use. This package is tested with Blood 0.0.25 only.**

## In plain words
This library tells you facts about [knots](https://en.wikipedia.org/wiki/Knot_theory) and [braids](https://en.wikipedia.org/wiki/Braid_group). You give it a flat drawing of a knot as a list of crossings, or a braid as a list of letters. It gives back numbers and polynomials that tell knots apart.

This package is written in Blood only. It calls no C library and no Rust library. Its functions have the same results as the functions of the Rust library, and a test of the package compares them with a table that the Rust library wrote.

**What you can do with it:**

- Count the loops of a drawing and its twist: `component_count`, `writhe` and `linking_number`.
- Turn a braid into the drawing of its closed loop with `braid_closure`.
- Tell two knots apart with a knot invariant: `alexander_polynomial`, `jones_polynomial` and `homfly_polynomial`.
- Test if a loop is really knotted with the colouring tests `is_tricolorable` and `fox_coloring_count`.
- Compare and sort braids, make a drawing simpler, and find the least number of strands of a braid for a knot.

## Install

Blood has no package registry. Add the package from its Git address with `blood pkg add`, a tag or a full commit, and `--path blood/knots`. The command `blood guide packages` tells more.

```sh
blood pkg add github:ricemath/ricemath-knots@TAG --path blood/knots
blood pkg add github:ricemath/ricemath-knots@FULL_COMMIT_SHA --path blood/knots
```

Write for `TAG` a tag of the repository that has the folder `blood/knots`, or use the full 40-digit commit instead. The package name is `ricemath_knots`. It needs no capability (`caps: []`), so `blood check` grants it nothing. Pin the compiler with `blood toolchain use 0.0.25`.

## An example

This program is in `blood/example/example.blood`. Its package has `deps: [Dep { name: "ricemath_knots" }]`. Run it with `blood run example.main` in the folder `blood/`.

```blood
namespace example

// The example of blood/README.md: the Alexander polynomial of a trefoil, and one error.
priv fn say(line: str) needs { std.sys.Stdio } fails { std.sys.IoError } {
    std.sys.Stdio.write_out(std.bytes.of_str("$line\n"))?
}

priv fn list_text(values: [i64]) -> str {
    let text = ""
    for i in 0..values.len() {
        if i > 0 { text.push(", ") }
        text.push("${values[i]}")
    }
    "[$text]"
}

pub fn main() fails { std.sys.IoError } {
    provide { std.sys.Host } {
        match try ricemath_knots.PdCode.new([[4, 2, 5, 1], [2, 6, 3, 5], [6, 4, 1, 3]]) {
            .Ok(trefoil) => {
                match try ricemath_knots.alexander_polynomial(trefoil) {
                    .Ok(alexander) => {
                        let low = alexander.low_exponent() ?? 0
                        say("lowest power $low, coefficients ${list_text(alexander.coefficients())}")?
                    },
                    .Err(e) => say("error: ${e.message()}")?
                }
                match try ricemath_knots.knot_determinant(trefoil) {
                    .Ok(d) => say("determinant $d")?,
                    .Err(e) => say("error: ${e.message()}")?
                }
            },
            .Err(e) => say("error: ${e.message()}")?
        }
        match try ricemath_knots.PdCode.new([[1, 2, 3, 9]]) {
            .Ok(_) => say("no error")?,
            .Err(e) => say("error: ${e.message()}")?
        }
    }
}
```

It prints:

```text
lowest power -1, coefficients [1, -1, 1]
determinant 3
error: invalid input crossings: a label is outside 1..=2n
```

## How to read an error

A function that can fail has `fails { Error }` in its signature. Call it with `try` and handle the result with `match`, as the example does. `Error` has two forms:

- `InvalidInput { name, reason }`: the input `name` is wrong, for the reason in plain words.
- `NoValue { reason }`: no result fits, for example because a number is too large for its type.

`Error.message` gives the text: `invalid input crossings: a label is outside 1..=2n`. The process goes on after an error.

## Functions

Each function below has the same name as in the Rust library. A PD code is a `PdCode`, a braid word is a `BraidWord`, and a polynomial is a `LaurentPoly` or a `Poly2`. The Blood source of each module is in the folder `blood/knots/`.

### alexander_polynomial

```blood
alexander_polynomial(pd: PdCode) -> LaurentPoly fails { Error }
```

**In plain words:** Gives you the Alexander polynomial, a formula that is the same for the same knot. You need it to tell two knots apart.

**Inputs:** `pd`: a PD code of a knot (one loop), with 0 to 20 crossings.

**Result:** A Laurent polynomial in `t`. The unknot gives 1.

**It fails when:** The diagram is a link. It has more than 20 crossings. A number is too large for its type.

### all_a_state_circles

```blood
all_a_state_circles(pd: PdCode) -> u64
```

**In plain words:** Tells you how many circles you get when you smooth every crossing the A way. You need it for the adequacy tests and for the width of the bracket.

**Inputs:** `pd`: a PD code (0 to 64 crossings).

**Result:** A whole number. The empty diagram gives 1.

**It fails when:** It does not fail.

### all_b_state_circles

```blood
all_b_state_circles(pd: PdCode) -> u64
```

**In plain words:** Tells you how many circles you get when you smooth every crossing the B way. You need it together with `all_a_state_circles`.

**Inputs:** `pd`: a PD code (0 to 64 crossings).

**Result:** A whole number. The empty diagram gives 1.

**It fails when:** It does not fail.

### arf_invariant

```blood
arf_invariant(pd: PdCode) -> u8 fails { Error }
```

**In plain words:** Tells you the Arf invariant of a knot: 0 or 1. You need it to tell apart some knots that other numbers do not separate.

**Inputs:** `pd`: a PD code of a knot (one loop), with 0 to 20 crossings.

**Result:** 0 or 1.

**It fails when:** The diagram is a link. It has more than 20 crossings. A number is too large for its type.

### braid_closure

```blood
braid_closure(b: BraidWord) -> PdCode fails { Error }
```

**In plain words:** Turns a braid into the diagram of its closed loop. You need it when you have a braid and want a knot invariant.

**Inputs:** `b`: a braid word (2 to 16 strands, 0 to 64 letters). Each letter is a whole number with a sign. Its size is from 1 to the strand count minus 1.

**Result:** A PD code of the closure.

**It fails when:** A strand takes part in no letter, so the closure is not a valid diagram.

### braid_index_lower_bound

```blood
braid_index_lower_bound(pd: PdCode) -> u64 fails { Error }
```

**In plain words:** Tells you the least number of strands that a braid needs to make this knot. The true number is this number or more. You need it to judge how complex a knot is.

**Inputs:** `pd`: a PD code with 0 to 20 crossings.

**Result:** A whole number, at least 1. The unknot gives 1.

**It fails when:** The diagram has more than 20 crossings. The HOMFLY-PT polynomial does not fit its type.

### braids_equal

```blood
braids_equal(a: BraidWord, b: BraidWord) -> bool fails { Error }
```

**In plain words:** Tells you if two braid words give the same braid, even when they look different. You need it to compare two words.

**Inputs:** `a` and `b`: two braid words with the same number of strands (2 to 16). Each has 0 to 64 letters.

**Result:** `true` when both words give the same braid.

**It fails when:** The two words have different numbers of strands. The work needs more than 4096 letters.

### burau_matrix

```blood
burau_matrix(b: BraidWord, mut out: [LaurentPoly]) -> u64 fails { Error }
```

**In plain words:** Gives you the Burau matrix of a braid: a table of polynomials that describes the braid. You need it for algebra work on braids.

**Inputs:** `b`: a braid word (2 to 16 strands, 0 to 64 letters). `out`: a buffer for the table, with at least strands times strands entries.

**Result:** The count of entries written. The table goes in `out`, row by row.

**It fails when:** `out` is too short. A coefficient or a polynomial is too large for its type.

### component_count

```blood
component_count(pd: PdCode) -> u64
```

**In plain words:** Tells you how many separate loops the diagram has. You need it to know if you have a knot (one loop) or a link (more loops).

**Inputs:** `pd`: a PD code (a checked list of crossings, 0 to 64 crossings).

**Result:** A whole number: the count of loops. The empty diagram gives 1 (the unknot).

**It fails when:** It does not fail. The PD code is checked when you build it.

### conway_polynomial

```blood
conway_polynomial(pd: PdCode) -> LaurentPoly fails { Error }
```

**In plain words:** Gives you the Conway polynomial, the same knot formula in another letter. You need it when you want small whole numbers in front of the powers of `z`.

**Inputs:** `pd`: a PD code of a knot (one loop), with 0 to 20 crossings.

**Result:** A polynomial in `z`. The unknot gives 1.

**It fails when:** The diagram is a link. It has more than 20 crossings. A number is too large for its type, or the result has too many terms.

### exponent_sum

```blood
exponent_sum(b: BraidWord) -> i32
```

**In plain words:** Tells you the number of positive letters minus the number of negative letters of a braid word. You need it as a quick check of a braid.

**Inputs:** `b`: a braid word (2 to 16 strands, 0 to 64 letters).

**Result:** A whole number from -64 to 64.

**It fails when:** It does not fail.

### fox_coloring_count

```blood
fox_coloring_count(pd: PdCode, p: u32) -> Count128 fails { Error }
```

**In plain words:** Tells you how many ways you can colour the edges with numbers modulo a prime so that the colour rule holds at each crossing. You need it to tell knots apart.

**Inputs:** `pd`: a PD code (0 to 64 crossings). `p`: a prime from 2 to 65535.

**Result:** A whole number. It includes the colourings that use one colour only. The unknot gives `p`.

**It fails when:** `p` is not a prime below 65536. The count does not fit its type.

### fox_coloring_count_mod

```blood
fox_coloring_count_mod(pd: PdCode, n: u32) -> Count128 fails { Error }
```

**In plain words:** Tells you the same count for any modulus, not only a prime. You need it when you work modulo 4, 6 or 9.

**Inputs:** `pd`: a PD code (0 to 64 crossings). `n`: a whole number from 2 to 65535.

**Result:** A whole number. It includes the colourings that use one colour only. The unknot gives `n`.

**It fails when:** `n` is outside the range 2 to 65535. The count does not fit its type.

### handle_reduce

```blood
handle_reduce(b: BraidWord) -> BraidWord fails { Error }
```

**In plain words:** Makes a braid word shorter without a change of the braid. You need it when you want a simpler word.

**Inputs:** `b`: a braid word (2 to 16 strands, 0 to 64 letters).

**Result:** A new braid word with the same number of strands.

**It fails when:** The work needs more than 4096 letters. The result has more than 64 letters.

### homfly_polynomial

```blood
homfly_polynomial(pd: PdCode) -> Poly2 fails { Error }
```

**In plain words:** Gives you the HOMFLY-PT polynomial, a formula with two letters. It holds more than the Jones and Alexander formulas. You need it for a fine test of two knots.

**Inputs:** `pd`: a PD code with 0 to 20 crossings. It can be a link.

**Result:** A polynomial in `v` and `z` with exact whole coefficients. The powers of `v` run from -32 to 31, and the powers of `z` from -12 to 19.

**It fails when:** The diagram has more than 20 crossings. A coefficient is too large. A power is outside the range.

### is_alternating

```blood
is_alternating(pd: PdCode) -> bool
```

**In plain words:** Tells you if the string goes over, under, over, under all along each loop. You need it because alternating knots have simpler rules.

**Inputs:** `pd`: a PD code (0 to 64 crossings).

**Result:** `true` or `false`. The empty diagram gives `true`.

**It fails when:** It does not fail.

### is_fox_colorable

```blood
is_fox_colorable(pd: PdCode, n: u32) -> bool fails { Error }
```

**In plain words:** Tells you if a diagram has a colouring with at least two different colours modulo `n`. You need it for a quick yes or no.

**Inputs:** `pd`: a PD code (0 to 64 crossings). `n`: a whole number from 2 to 65535.

**Result:** `true` or `false`.

**It fails when:** `n` is outside the range 2 to 65535.

### is_minus_adequate

```blood
is_minus_adequate(pd: PdCode) -> bool
```

**In plain words:** Tells you if a diagram passes the minus adequacy test. It is the same test with the other smoothing. You need it together with `is_plus_adequate`.

**Inputs:** `pd`: a PD code (0 to 64 crossings).

**Result:** `true` or `false`.

**It fails when:** It does not fail.

### is_plus_adequate

```blood
is_plus_adequate(pd: PdCode) -> bool
```

**In plain words:** Tells you if a diagram passes the plus adequacy test. A diagram that passes it shows its crossing count in the Jones polynomial. You need it to know how good a diagram is.

**Inputs:** `pd`: a PD code (0 to 64 crossings).

**Result:** `true` or `false`.

**It fails when:** It does not fail.

### is_tricolorable

```blood
is_tricolorable(pd: PdCode) -> bool
```

**In plain words:** Tells you if a diagram can be coloured with three colours and at least two different colours. You need it to prove that a knot is not the unknot.

**Inputs:** `pd`: a PD code (0 to 64 crossings).

**Result:** `true` or `false`.

**It fails when:** It does not fail.

### is_trivial_braid

```blood
is_trivial_braid(b: BraidWord) -> bool fails { Error }
```

**In plain words:** Tells you if a braid does nothing, so that it is the same as no crossings at all. You need it to test a long word.

**Inputs:** `b`: a braid word (2 to 16 strands, 0 to 64 letters).

**Result:** `true` when the braid is the identity, `false` when it is not.

**It fails when:** The work needs more than 4096 letters.

### jones_polynomial

```blood
jones_polynomial(pd: PdCode) -> LaurentPoly fails { Error }
```

**In plain words:** Gives you the Jones polynomial, a well known knot formula. You need it to tell a knot from its mirror image, and to tell many knots apart.

**Inputs:** `pd`: a PD code with 0 to 24 crossings. It can be a link.

**Result:** A Laurent polynomial in `s`, where `s` squared is `t`. For a knot all powers are even.

**It fails when:** The diagram has more than 24 crossings. A number is too large, or the result has too many terms.

### kauffman_bracket

```blood
kauffman_bracket(pd: PdCode) -> LaurentPoly fails { Error }
```

**In plain words:** Gives you the Kauffman bracket, a raw formula that you make from the diagram. You need it as the first step of the Jones polynomial.

**Inputs:** `pd`: a PD code with 0 to 24 crossings. It can be a link.

**Result:** A Laurent polynomial in `A`. The unknot gives 1.

**It fails when:** The diagram has more than 24 crossings. A number is too large, or the result has too many terms.

### kink_count

```blood
kink_count(pd: PdCode) -> u64
```

**In plain words:** Tells you how many small twists a diagram has. You need it to see if you can make the diagram simpler.

**Inputs:** `pd`: a PD code (0 to 64 crossings).

**Result:** A whole number.

**It fails when:** It does not fail.

### knot_determinant

```blood
knot_determinant(pd: PdCode) -> u64 fails { Error }
```

**In plain words:** Gives you one whole number of a knot. You need it as a quick test: different numbers mean different knots.

**Inputs:** `pd`: a PD code of a knot (one loop), with 0 to 20 crossings.

**Result:** A whole number. The unknot gives 1.

**It fails when:** The diagram is a link. It has more than 20 crossings. The number is too large for its type.

### linking_number

```blood
linking_number(pd: PdCode, i: u64, j: u64) -> i32 fails { Error }
```

**In plain words:** Tells you how many times two loops of a link wind around each other. You need it when a link has two or more loops.

**Inputs:** `pd`: a PD code (0 to 64 crossings). `i` and `j`: the numbers of two loops, counted from 0. Each must be below the loop count, and they must differ.

**Result:** A whole number: half the sum of the signs of the crossings between the two loops.

**It fails when:** `i` is not below the loop count. `j` is not below the loop count, or `j` equals `i`.

### mirror

```blood
mirror(pd: PdCode) -> PdCode
```

**In plain words:** Gives you the mirror image of a diagram. You need it to test if a knot is the same as its mirror image.

**Inputs:** `pd`: a PD code (0 to 64 crossings).

**Result:** A new PD code with each crossing changed from over to under. The labels stay.

**It fails when:** It does not fail.

### remove_kinks

```blood
remove_kinks(pd: PdCode) -> (PdCode, u64) fails { Error }
```

**In plain words:** Removes all small twists from a diagram. You need it as a first step, because a diagram with fewer crossings runs faster in the other functions.

**Inputs:** `pd`: a PD code (0 to 64 crossings).

**Result:** A pair: the new diagram and the count of extra circles with no crossing that the smoothing leaves. A diagram without a kink gives 0.

**It fails when:** A smoothing in the work does not give a valid diagram.

### seifert_circle_count

```blood
seifert_circle_count(pd: PdCode) -> u64
```

**In plain words:** Tells you how many circles you get when you smooth every crossing along the direction of the string. You need it for questions about the genus and the braid index.

**Inputs:** `pd`: a PD code (0 to 64 crossings).

**Result:** A whole number: the count of circles. The empty diagram gives 1.

**It fails when:** It does not fail.

### sigma_compare

```blood
sigma_compare(a: BraidWord, b: BraidWord) -> Ordering fails { Error }
```

**In plain words:** Tells you which of two braids is smaller in the Dehornoy order. You need it to sort braids.

**Inputs:** `a` and `b`: two braid words with the same number of strands (2 to 16). Each has 0 to 64 letters.

**Result:** `Less`, `Equal` or `Greater`.

**It fails when:** The two words have different numbers of strands. The work needs more than 4096 letters.

### writhe

```blood
writhe(pd: PdCode) -> i32
```

**In plain words:** Tells you the sum of the signs of all crossings. It shows how much the diagram twists. You need it to turn a bracket into a Jones polynomial.

**Inputs:** `pd`: a PD code (0 to 64 crossings).

**Result:** A whole number (positive, zero or negative).

**It fails when:** It does not fail.

## Not in this language

Not in this language: the number forms with the endings _ratio, _i64, _u and _propagate (they need the shared number types as a Blood package).

Each function above is in the package. Each other public function of the Rust library has a Blood twin, so no other function is left out.

## Known faults of the compiler

The file [blood/COMPILER-BUGS.md](https://github.com/ricemath/ricemath-knots/blob/main/blood/COMPILER-BUGS.md) lists the limits and faults of Blood 0.0.25 that the package works around.

## Source

The source is in the folder [blood/knots](https://github.com/ricemath/ricemath-knots/tree/main/blood/knots).

## Release notes

No release yet.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-knots/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-knots/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
