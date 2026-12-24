# ricemath-knots for COBOL

**Languages:** [Rust](https://github.com/ricemath/ricemath-knots/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-knots/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-knots/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-knots/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-knots/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-knots/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-knots/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-knots/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-knots/blob/main/docs/ada.md) | [Kotlin (under construction)](https://github.com/ricemath/ricemath-knots/blob/main/docs/pages/under-construction.md#kotlin) | [Fortran](https://github.com/ricemath/ricemath-knots/blob/main/fortran/README.md) | [COBOL](https://github.com/ricemath/ricemath-knots/blob/main/cobol/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-knots/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-knots/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-knots/blob/main/docs/excel.md) | [PHP (under construction)](https://github.com/ricemath/ricemath-knots/blob/main/docs/pages/under-construction.md#php) | [Swift (under construction)](https://github.com/ricemath/ricemath-knots/blob/main/docs/pages/under-construction.md#swift) | [Visual Basic (under construction)](https://github.com/ricemath/ricemath-knots/blob/main/docs/pages/under-construction.md#vb)

This library answers questions about knots, links and braids with exact whole numbers. You describe a loop of string as a list of crossings. The library tells you, for example, if the loop is really knotted or how many loops there are. No result has a rounding error. This package calls the C library of `ricemath-knots` for the calculations.

The source folder of this package is https://github.com/ricemath/ricemath-knots/tree/main/cobol .

## Install

You need GnuCOBOL 3 or later (`cobc`), Git and Rust. Rust builds the C library that this package calls. The steps below are for Linux. Get the source and build the C library:

```sh
git clone https://github.com/ricemath/ricemath-knots
cd ricemath-knots
cargo build --release -p ricemath-knots-capi
```

The folder `cobol/copy` holds the copybooks. Compile your program with that folder and the C library. The path of the library goes after the source file:

```sh
cobc -x -Wall -fstatic-call -I cobol/copy -o myprog myprog.cob \
    target/release/libricemath_knots_capi.a -ldl -lpthread -lm
```

## Example

This program makes a trefoil, the simplest knot, from a braid. It asks three questions about the knot. Then it gives the library a wrong diagram and reads the error.

<!-- source of cobol/example/example.cob -->
```cobol
      *> Example of the COBOL binding: a trefoil from a braid, three
      *> questions about it, then a wrong diagram and its error.
       IDENTIFICATION DIVISION.
       PROGRAM-ID. EXAMPLE.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       COPY RMKCONST.
       COPY RMKPD REPLACING ==:P:== BY ==PD==.
       COPY RMKBRAID REPLACING ==:P:== BY ==BR==.
       COPY RMKLAU REPLACING ==:P:== BY ==JONES==.
       COPY RMKDET REPLACING ==:P:== BY ==DET==.
       01 NUL                       USAGE POINTER VALUE NULL.
       01 ST                        USAGE BINARY-LONG.
       01 KIND                      USAGE BINARY-LONG.
       01 DETERMINANT               USAGE BINARY-DOUBLE UNSIGNED.
       01 COMPONENTS                USAGE BINARY-C-LONG UNSIGNED.
       01 I                         PIC 9(4).
       01 SHOW-N                    PIC -(9)9.
       01 SHOW-U                    PIC Z(9)9.
       PROCEDURE DIVISION.
       MAIN.
      *> The closure of the braid s1 s1 s1 is the trefoil knot.
           MOVE 2 TO BR-STRANDS
           MOVE 3 TO BR-LEN
           MOVE 1 TO BR-LETTER (1) BR-LETTER (2) BR-LETTER (3)
           CALL "rm_knots_braid_closure" USING BY REFERENCE BR
               BY REFERENCE PD BY VALUE NUL RETURNING ST
           IF ST NOT = 0
               DISPLAY "closure failed"
               STOP RUN RETURNING 1
           END-IF
           CALL "rm_knots_knot_determinant" USING BY REFERENCE PD
               BY REFERENCE DETERMINANT BY VALUE NUL RETURNING ST
           MOVE DETERMINANT TO SHOW-U
           DISPLAY "determinant: " FUNCTION TRIM(SHOW-U)
           CALL "rm_knots_component_count" USING BY REFERENCE PD
               BY REFERENCE COMPONENTS BY VALUE NUL RETURNING ST
           MOVE COMPONENTS TO SHOW-U
           DISPLAY "components: " FUNCTION TRIM(SHOW-U)
           CALL "rm_knots_jones_polynomial" USING BY REFERENCE PD
               BY REFERENCE JONES BY VALUE NUL RETURNING ST
           MOVE JONES-LOW TO SHOW-N
           DISPLAY "jones: low=" FUNCTION TRIM(SHOW-N) " coeffs="
               NO ADVANCING
           PERFORM VARYING I FROM 1 BY 1 UNTIL I > JONES-LEN
               MOVE JONES-COEFF (I) TO SHOW-N
               DISPLAY FUNCTION TRIM(SHOW-N) " " NO ADVANCING
           END-PERFORM
           DISPLAY SPACE
      *> A diagram with a wrong label gives an error, not a stop.
           MOVE 1 TO PD-COUNT
           MOVE 1 TO PD-LABEL (1, 1) PD-LABEL (1, 2)
               PD-LABEL (1, 3) PD-LABEL (1, 4)
           CALL "rm_knots_knot_determinant" USING BY REFERENCE PD
               BY REFERENCE DETERMINANT BY REFERENCE DET
               RETURNING ST
           CALL "rm_knots_error_kind" USING BY VALUE ST
               RETURNING KIND
           MOVE KIND TO SHOW-N
           DISPLAY "error kind: " FUNCTION TRIM(SHOW-N)
      *> The C library ends the text with NUL bytes: show spaces.
           INSPECT DET-FIELD REPLACING ALL X"00" BY SPACE
           DISPLAY "field: " FUNCTION TRIM(DET-FIELD)
           STOP RUN.
```

Output:

<!-- expected output of cobol/example/example.cob -->
```text
determinant: 3
components: 1
jones: low=2 coeffs=1 0 0 0 1 0 -1
error kind: 1
field: crossings
```

The first number in `JONES-COEFF` belongs to the power `low`, here 2. The powers are those of `s`, where `s` squared is `t`. So this polynomial is `t + t^3 - t^4`.

## Inputs

All numbers are plain numbers without a unit. Each record has a copybook in `cobol/copy`. Use `COPY name REPLACING ==:P:== BY ==PREFIX==` to name its fields. Counts and labels start at 1 in COBOL tables.

- `RMKPD` is a PD code, a list of crossings. Set `PD-COUNT` to the number of crossings, from 0 to 64. Set `PD-LABEL (k, 1)` to `PD-LABEL (k, 4)` to the four edge labels of crossing `k`. Start at the edge that comes in below, and go counterclockwise. The labels are the whole numbers from 1 to twice the count, and each one appears two times. A count of 0 is the unknot. The library fills `PD-SIGN` in a result and does not read it.
- `RMKBRAID` is a braid word. Set `BR-STRANDS` from 2 to 16, `BR-LEN` from 0 to 64, and the first `BR-LEN` entries of `BR-LETTER`. Letter `k` means that strand `k` and strand `k+1` cross. The sign says in which way they cross.
- `RMKCONST` has the names of the limits and of the error kinds, for example `RMK-INVALID-INPUT`.

Pass a record `BY REFERENCE`. Pass a number that goes in `BY VALUE`. The last argument of each function is an `RMKDET` record, or `BY VALUE NUL` when you do not want the detail.

## Results

- `RMKLAU` is a polynomial in one letter. `LAU-COEFF (k)` is the number in front of the power `LAU-LOW + k - 1`, for `k` from 1 to `LAU-LEN`.
- `RMKPOLY2` is a polynomial in `v` and `z`. `POLY2-COEFF (a + 33, b + 13)` is the number in front of `v^a z^b`, with `a` from -32 to 31 and `b` from -12 to 19.

## Errors

Each function gives a `RETURNING` status of type `BINARY-LONG`. A status of 0 means that the result is good. Use the result only then. A wrong input does not stop your program.

You can pass an `RMKDET` record as the last argument. It tells you more about an error:

- `rm_knots_error_kind (ST)` gives the kind as a number: 1 is `RMK-INVALID-INPUT` and 2 is `RMK-NO-VALUE`. `rm_knots_error_kind_name (ST)` gives a pointer to its name as text.
- `DET-FIELD` is the name of the wrong input. The C library ends the text with NUL bytes. Replace them with spaces, as the example does.
- `DET-REASON` is the rule that the input breaks. It can be empty.

The kind `invalid_input` means that an input breaks a rule. The kind `no_value` means that the inputs are good but there is no result, for example because a number is too large. `rm_knots_version ()` gives a pointer to the version text of the C library.

Every function below also gives `invalid_input` when its PD code or braid word breaks a rule of the section Inputs. In the entries, `PD`, `BR`, `OUT`, `VALUE` and the other names are the names that you give your own fields. `DET` is an `RMKDET` record. For the functions with two braids, `BR-A` is the first one and `BR` the second.

## Facts about a diagram

### component_count

**In plain words:** Tells you how many separate loops the diagram has. You need it to know if you have a knot (one loop) or a link (more loops).

```cobol
CALL "rm_knots_component_count" USING BY REFERENCE PD BY REFERENCE VALUE
    BY REFERENCE DET RETURNING ST
```

**Inputs:** `PD`: a PD code (a checked list of crossings, 0 to 64 crossings).

**Result:** `value`: a whole number: the count of loops. The empty diagram gives 1 (the unknot). `value` is `BINARY-C-LONG UNSIGNED`.

**It fails when:** It does not fail.

### writhe

**In plain words:** Tells you the sum of the signs of all crossings. It shows how much the diagram twists. You need it to turn a bracket into a Jones polynomial.

```cobol
CALL "rm_knots_writhe" USING BY REFERENCE PD BY REFERENCE VALUE
    BY REFERENCE DET RETURNING ST
```

**Inputs:** `pd`: a PD code (0 to 64 crossings).

**Result:** `value`: a whole number (positive, zero or negative). `value` is `BINARY-LONG`.

**It fails when:** It does not fail.

### linking_number

**In plain words:** Tells you how many times two loops of a link wind around each other. You need it when a link has two or more loops.

```cobol
CALL "rm_knots_linking_number" USING BY REFERENCE PD BY VALUE I BY VALUE J
    BY REFERENCE VALUE BY REFERENCE DET RETURNING ST
```

**Inputs:** `pd`: a PD code (0 to 64 crossings). `i` and `j` (`BINARY-C-LONG UNSIGNED`): the numbers of two loops, counted from 0. Each must be below the loop count, and they must differ.

**Result:** `value`: a whole number: half the sum of the signs of the crossings between the two loops. `value` is `BINARY-LONG`.

**It fails when:** `i` is not below the loop count. `j` is not below the loop count, or `j` equals `i`.

### seifert_circle_count

**In plain words:** Tells you how many circles you get when you smooth every crossing along the direction of the string. You need it for questions about the genus and the braid index.

```cobol
CALL "rm_knots_seifert_circle_count" USING BY REFERENCE PD
    BY REFERENCE VALUE BY REFERENCE DET RETURNING ST
```

**Inputs:** `pd`: a PD code (0 to 64 crossings).

**Result:** `value`: a whole number: the count of circles. The empty diagram gives 1. `value` is `BINARY-C-LONG UNSIGNED`.

**It fails when:** It does not fail.

## Braids

### braid_closure

**In plain words:** Turns a braid into the diagram of its closed loop. You need it when you have a braid and want a knot invariant.

```cobol
CALL "rm_knots_braid_closure" USING BY REFERENCE BR BY REFERENCE OUT
    BY REFERENCE DET RETURNING ST
```

**Inputs:** `b`: a braid word (2 to 16 strands, 0 to 64 letters). Each letter is a whole number with a sign. Its size is from 1 to the strand count minus 1.

**Result:** `out`: a PD code of the closure. `out` is a record of the copybook `RMKPD`.

**It fails when:** A strand takes part in no letter, so the closure is not a valid diagram.

### exponent_sum

**In plain words:** Tells you the number of positive letters minus the number of negative letters of a braid word. You need it as a quick check of a braid.

```cobol
CALL "rm_knots_exponent_sum" USING BY REFERENCE BR BY REFERENCE VALUE
    BY REFERENCE DET RETURNING ST
```

**Inputs:** `b`: a braid word (2 to 16 strands, 0 to 64 letters).

**Result:** `value`: a whole number from -64 to 64. `value` is `BINARY-LONG`.

**It fails when:** It does not fail.

### handle_reduce

**In plain words:** Makes a braid word shorter without a change of the braid. You need it when you want a simpler word.

```cobol
CALL "rm_knots_handle_reduce" USING BY REFERENCE BR BY REFERENCE OUT
    BY REFERENCE DET RETURNING ST
```

**Inputs:** `b`: a braid word (2 to 16 strands, 0 to 64 letters).

**Result:** `out`: a new braid word with the same number of strands. `out` is a record of the copybook `RMKBRAID`.

**It fails when:** The work needs more than 4096 letters. The result has more than 64 letters.

### is_trivial_braid

**In plain words:** Tells you if a braid does nothing, so that it is the same as no crossings at all. You need it to test a long word.

```cobol
CALL "rm_knots_is_trivial_braid" USING BY REFERENCE BR BY REFERENCE VALUE
    BY REFERENCE DET RETURNING ST
```

**Inputs:** `b`: a braid word (2 to 16 strands, 0 to 64 letters).

**Result:** `value`: `1` when the braid is the identity, `0` when it is not. `value` is `BINARY-LONG`.

**It fails when:** The work needs more than 4096 letters.

### braids_equal

**In plain words:** Tells you if two braid words give the same braid, even when they look different. You need it to compare two words.

```cobol
CALL "rm_knots_braids_equal" USING BY REFERENCE BR-A BY REFERENCE BR
    BY REFERENCE VALUE BY REFERENCE DET RETURNING ST
```

**Inputs:** `a` and `b`: two braid words with the same number of strands (2 to 16). Each has 0 to 64 letters.

**Result:** `value`: `1` when both words give the same braid. `value` is `BINARY-LONG`.

**It fails when:** The two words have different numbers of strands. The work needs more than 4096 letters.

### sigma_compare

**In plain words:** Tells you which of two braids is smaller in the Dehornoy order. You need it to sort braids.

```cobol
CALL "rm_knots_sigma_compare" USING BY REFERENCE BR-A BY REFERENCE BR
    BY REFERENCE VALUE BY REFERENCE DET RETURNING ST
```

**Inputs:** `a` and `b`: two braid words with the same number of strands (2 to 16). Each has 0 to 64 letters.

**Result:** `value`: -1 when `a` is smaller, 0 when they are equal, 1 when `a` is larger. `value` is `BINARY-LONG`.

**It fails when:** The two words have different numbers of strands. The work needs more than 4096 letters.

### burau_matrix

**In plain words:** Gives you the Burau matrix of a braid: a table of polynomials that describes the braid. You need it for algebra work on braids.

```cobol
CALL "rm_knots_burau_matrix" USING BY REFERENCE BR BY REFERENCE WORKSPACE
    BY VALUE CAPACITY BY REFERENCE OUT BY REFERENCE WRITTEN
    BY REFERENCE DET RETURNING ST
```

**Inputs:** `b`: a braid word (2 to 16 strands, 0 to 64 letters). `WORKSPACE`: 33280 words of type `BINARY-DOUBLE UNSIGNED`. `capacity`: the number of entries in `out`, at least strands times strands. `out`: a table of `RMKLAU` records.

**Result:** `written`: the count of entries written. The table goes in `out`, row by row. `out` is a table of `RMKLAU` records and `written` is `BINARY-C-LONG UNSIGNED`.

**It fails when:** `capacity` is too small. A coefficient or a polynomial is too large for its type.

## Polynomial invariants of a knot or link

### alexander_polynomial

**In plain words:** Gives you the Alexander polynomial, a formula that is the same for the same knot. You need it to tell two knots apart.

```cobol
CALL "rm_knots_alexander_polynomial" USING BY REFERENCE PD BY REFERENCE OUT
    BY REFERENCE DET RETURNING ST
```

**Inputs:** `pd`: a PD code of a knot (one loop), with 0 to 20 crossings.

**Result:** `out`: a Laurent polynomial in `t`. The unknot gives 1. `out` is a record of the copybook `RMKLAU`.

**It fails when:** The diagram is a link. It has more than 20 crossings. A number is too large for its type.

### conway_polynomial

**In plain words:** Gives you the Conway polynomial, the same knot formula in another letter. You need it when you want small whole numbers in front of the powers of `z`.

```cobol
CALL "rm_knots_conway_polynomial" USING BY REFERENCE PD BY REFERENCE OUT
    BY REFERENCE DET RETURNING ST
```

**Inputs:** `pd`: a PD code of a knot (one loop), with 0 to 20 crossings.

**Result:** `out`: a polynomial in `z`. The unknot gives 1. `out` is a record of the copybook `RMKLAU`.

**It fails when:** The diagram is a link. It has more than 20 crossings. A number is too large for its type, or the result has too many terms.

### knot_determinant

**In plain words:** Gives you one whole number of a knot. You need it as a quick test: different numbers mean different knots.

```cobol
CALL "rm_knots_knot_determinant" USING BY REFERENCE PD BY REFERENCE VALUE
    BY REFERENCE DET RETURNING ST
```

**Inputs:** `pd`: a PD code of a knot (one loop), with 0 to 20 crossings.

**Result:** `value`: a whole number. The unknot gives 1. `value` is `BINARY-DOUBLE UNSIGNED`.

**It fails when:** The diagram is a link. It has more than 20 crossings. The number is too large for its type.

### arf_invariant

**In plain words:** Tells you the Arf invariant of a knot: 0 or 1. You need it to tell apart some knots that other numbers do not separate.

```cobol
CALL "rm_knots_arf_invariant" USING BY REFERENCE PD BY REFERENCE VALUE
    BY REFERENCE DET RETURNING ST
```

**Inputs:** `pd`: a PD code of a knot (one loop), with 0 to 20 crossings.

**Result:** `value`: 0 or 1. `value` is `BINARY-LONG`.

**It fails when:** The diagram is a link. It has more than 20 crossings. A number is too large for its type.

### kauffman_bracket

**In plain words:** Gives you the Kauffman bracket, a raw formula that you make from the diagram. You need it as the first step of the Jones polynomial.

```cobol
CALL "rm_knots_kauffman_bracket" USING BY REFERENCE PD BY REFERENCE OUT
    BY REFERENCE DET RETURNING ST
```

**Inputs:** `pd`: a PD code with 0 to 24 crossings. It can be a link.

**Result:** `out`: a Laurent polynomial in `A`. The unknot gives 1. `out` is a record of the copybook `RMKLAU`.

**It fails when:** The diagram has more than 24 crossings. A number is too large, or the result has too many terms.

### jones_polynomial

**In plain words:** Gives you the Jones polynomial, a well known knot formula. You need it to tell a knot from its mirror image, and to tell many knots apart.

```cobol
CALL "rm_knots_jones_polynomial" USING BY REFERENCE PD BY REFERENCE OUT
    BY REFERENCE DET RETURNING ST
```

**Inputs:** `pd`: a PD code with 0 to 24 crossings. It can be a link.

**Result:** `out`: a Laurent polynomial in `s`, where `s` squared is `t`. For a knot all powers are even. `out` is a record of the copybook `RMKLAU`.

**It fails when:** The diagram has more than 24 crossings. A number is too large, or the result has too many terms.

### homfly_polynomial

**In plain words:** Gives you the HOMFLY-PT polynomial, a formula with two letters. It holds more than the Jones and Alexander formulas. You need it for a fine test of two knots.

```cobol
CALL "rm_knots_homfly_polynomial" USING BY REFERENCE PD BY REFERENCE OUT
    BY REFERENCE DET RETURNING ST
```

**Inputs:** `pd`: a PD code with 0 to 20 crossings. It can be a link.

**Result:** `out`: a polynomial in `v` and `z` with exact whole coefficients. The powers of `v` run from -32 to 31, and the powers of `z` from -12 to 19. `out` is a record of the copybook `RMKPOLY2`.

**It fails when:** The diagram has more than 20 crossings. A coefficient is too large. A power is outside the range.

### braid_index_lower_bound

**In plain words:** Tells you the least number of strands that a braid needs to make this knot. The true number is this number or more. You need it to judge how complex a knot is.

```cobol
CALL "rm_knots_braid_index_lower_bound" USING BY REFERENCE PD
    BY REFERENCE VALUE BY REFERENCE DET RETURNING ST
```

**Inputs:** `pd`: a PD code with 0 to 20 crossings.

**Result:** `value`: a whole number, at least 1. The unknot gives 1. `value` is `BINARY-C-LONG UNSIGNED`.

**It fails when:** The diagram has more than 20 crossings. The HOMFLY-PT polynomial does not fit its type.

## Tests and changes on a diagram

### is_alternating

**In plain words:** Tells you if the string goes over, under, over, under all along each loop. You need it because alternating knots have simpler rules.

```cobol
CALL "rm_knots_is_alternating" USING BY REFERENCE PD BY REFERENCE VALUE
    BY REFERENCE DET RETURNING ST
```

**Inputs:** `pd`: a PD code (0 to 64 crossings).

**Result:** `value`: 1 or 0. The empty diagram gives `1`. `value` is `BINARY-LONG`.

**It fails when:** It does not fail.

### kink_count

**In plain words:** Tells you how many small twists a diagram has. You need it to see if you can make the diagram simpler.

```cobol
CALL "rm_knots_kink_count" USING BY REFERENCE PD BY REFERENCE VALUE
    BY REFERENCE DET RETURNING ST
```

**Inputs:** `pd`: a PD code (0 to 64 crossings).

**Result:** `value`: a whole number. `value` is `BINARY-C-LONG UNSIGNED`.

**It fails when:** It does not fail.

### remove_kinks

**In plain words:** Removes all small twists from a diagram. You need it as a first step, because a diagram with fewer crossings runs faster in the other functions.

```cobol
CALL "rm_knots_remove_kinks" USING BY REFERENCE PD BY REFERENCE OUT
    BY REFERENCE CIRCLES BY REFERENCE DET RETURNING ST
```

**Inputs:** `pd`: a PD code (0 to 64 crossings).

**Result:** `out`: the new diagram. `circles`: the count of plain circles that came loose and that `out` does not show. `out` is of type `rm_pd` and `circles` is `BINARY-C-LONG UNSIGNED`.

**It fails when:** A smoothing in the work does not give a valid diagram.

### mirror

**In plain words:** Gives you the mirror image of a diagram. You need it to test if a knot is the same as its mirror image.

```cobol
CALL "rm_knots_mirror" USING BY REFERENCE PD BY REFERENCE OUT
    BY REFERENCE DET RETURNING ST
```

**Inputs:** `pd`: a PD code (0 to 64 crossings).

**Result:** `out`: a new PD code with each crossing changed from over to under. The labels stay. `out` is a record of the copybook `RMKPD`.

**It fails when:** It does not fail.

### is_plus_adequate

**In plain words:** Tells you if a diagram passes the plus adequacy test. A diagram that passes it shows its crossing count in the Jones polynomial. You need it to know how good a diagram is.

```cobol
CALL "rm_knots_is_plus_adequate" USING BY REFERENCE PD BY REFERENCE VALUE
    BY REFERENCE DET RETURNING ST
```

**Inputs:** `pd`: a PD code (0 to 64 crossings).

**Result:** `value`: 1 or 0. `value` is `BINARY-LONG`.

**It fails when:** It does not fail.

### is_minus_adequate

**In plain words:** Tells you if a diagram passes the minus adequacy test. It is the same test with the other smoothing. You need it together with `is_plus_adequate`.

```cobol
CALL "rm_knots_is_minus_adequate" USING BY REFERENCE PD BY REFERENCE VALUE
    BY REFERENCE DET RETURNING ST
```

**Inputs:** `pd`: a PD code (0 to 64 crossings).

**Result:** `value`: 1 or 0. `value` is `BINARY-LONG`.

**It fails when:** It does not fail.

### all_a_state_circles

**In plain words:** Tells you how many circles you get when you smooth every crossing the A way. You need it for the adequacy tests and for the width of the bracket.

```cobol
CALL "rm_knots_all_a_state_circles" USING BY REFERENCE PD
    BY REFERENCE VALUE BY REFERENCE DET RETURNING ST
```

**Inputs:** `pd`: a PD code (0 to 64 crossings).

**Result:** `value`: a whole number. The empty diagram gives 1. `value` is `BINARY-C-LONG UNSIGNED`.

**It fails when:** It does not fail.

### all_b_state_circles

**In plain words:** Tells you how many circles you get when you smooth every crossing the B way. You need it together with `all_a_state_circles`.

```cobol
CALL "rm_knots_all_b_state_circles" USING BY REFERENCE PD
    BY REFERENCE VALUE BY REFERENCE DET RETURNING ST
```

**Inputs:** `pd`: a PD code (0 to 64 crossings).

**Result:** `value`: a whole number. The empty diagram gives 1. `value` is `BINARY-C-LONG UNSIGNED`.

**It fails when:** It does not fail.

## Fox colourings

### fox_coloring_count

**In plain words:** Tells you how many ways you can colour the edges with numbers modulo a prime so that the colour rule holds at each crossing. You need it to tell knots apart.

```cobol
CALL "rm_knots_fox_coloring_count" USING BY REFERENCE PD BY VALUE MODULUS
    BY REFERENCE LO BY REFERENCE HI BY REFERENCE DET RETURNING ST
```

**Inputs:** `pd`: a PD code (0 to 64 crossings). `p` (a `BINARY-LONG UNSIGNED` named `MODULUS`): a prime from 2 to 65535.

**Result:** `lo` and `hi`. A whole number. It includes the colourings that use one colour only. The unknot gives `p`. The count is `hi * 2**64 + lo`. Both are `BINARY-DOUBLE UNSIGNED`. When `hi` is 0, the count is `lo`.

**It fails when:** `p` is not a prime below 65536. The count does not fit its type.

### fox_coloring_count_mod

**In plain words:** Tells you the same count for any modulus, not only a prime. You need it when you work modulo 4, 6 or 9.

```cobol
CALL "rm_knots_fox_coloring_count_mod" USING BY REFERENCE PD
    BY VALUE MODULUS BY REFERENCE LO BY REFERENCE HI BY REFERENCE DET
    RETURNING ST
```

**Inputs:** `pd`: a PD code (0 to 64 crossings). `n` (`BINARY-LONG UNSIGNED` named `MODULUS`): a whole number from 2 to 65535.

**Result:** `lo` and `hi`. A whole number. It includes the colourings that use one colour only. The unknot gives `n`. The count is `hi * 2**64 + lo`. Both are `BINARY-DOUBLE UNSIGNED`. When `hi` is 0, the count is `lo`.

**It fails when:** `n` is outside the range 2 to 65535. The count does not fit its type.

### is_fox_colorable

**In plain words:** Tells you if a diagram has a colouring with at least two different colours modulo `n`. You need it for a quick yes or no.

```cobol
CALL "rm_knots_is_fox_colorable" USING BY REFERENCE PD BY VALUE MODULUS
    BY REFERENCE VALUE BY REFERENCE DET RETURNING ST
```

**Inputs:** `pd`: a PD code (0 to 64 crossings). `n` (`BINARY-LONG UNSIGNED` named `MODULUS`): a whole number from 2 to 65535.

**Result:** `value`: 1 or 0. `value` is `BINARY-LONG`.

**It fails when:** `n` is outside the range 2 to 65535.

### is_tricolorable

**In plain words:** Tells you if a diagram can be coloured with three colours and at least two different colours. You need it to prove that a knot is not the unknot.

```cobol
CALL "rm_knots_is_tricolorable" USING BY REFERENCE PD BY REFERENCE VALUE
    BY REFERENCE DET RETURNING ST
```

**Inputs:** `pd`: a PD code (0 to 64 crossings).

**Result:** `value`: 1 or 0. `value` is `BINARY-LONG`.

**It fails when:** It does not fail.

## Release notes

### 0.1.1

First COBOL package.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-knots/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-knots/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
