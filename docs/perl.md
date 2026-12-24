# Math::RiceMath::Knots, for Perl

**Languages:** [Rust](https://github.com/ricemath/ricemath-knots/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-knots/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-knots/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-knots/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-knots/blob/main/docs/c-api.md) | [R (under construction)](https://github.com/ricemath/ricemath-knots/blob/main/docs/pages/under-construction.md#r) | [Perl](https://github.com/ricemath/ricemath-knots/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-knots/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-knots/blob/main/docs/ada.md) | [Kotlin (under construction)](https://github.com/ricemath/ricemath-knots/blob/main/docs/pages/under-construction.md#kotlin) | [Fortran](https://github.com/ricemath/ricemath-knots/blob/main/fortran/README.md) | [COBOL](https://github.com/ricemath/ricemath-knots/blob/main/cobol/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-knots/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-knots/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-knots/blob/main/docs/excel.md) | [PHP (under construction)](https://github.com/ricemath/ricemath-knots/blob/main/docs/pages/under-construction.md#php) | [Swift (under construction)](https://github.com/ricemath/ricemath-knots/blob/main/docs/pages/under-construction.md#swift) | [Visual Basic (under construction)](https://github.com/ricemath/ricemath-knots/blob/main/docs/pages/under-construction.md#vb)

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

Install the module from CPAN with `cpanm`:

```sh
cpanm Math::RiceMath::Knots
```

Read the [Math::RiceMath::Knots documentation on MetaCPAN](https://metacpan.org/pod/Math::RiceMath::Knots).

You can also use the module from this repository, in the folder `perl/`:

```sh
git clone https://github.com/ricemath/ricemath-knots
cd ricemath-knots
perl -I perl/lib perl/examples/example.pl
```

For your own script, point Perl at the module folder. Use `-I`, or the variable `PERL5LIB`:

```sh
PERL5LIB="$PWD/perl/lib" perl your_script.pl
```

- **Perl version:** 5.20 or later.
- **Modules:** core modules only at run time. `Test2::V0` is needed only to run the tests.
- **Platforms:** the code is pure Perl. The gate of this repository runs it on Linux.
- **Import line:** `use Math::RiceMath::Knots qw(BraidWord braid_closure jones_polynomial);` Name the functions that you need. The module exports nothing by default.

## Quick start

This program gets results. It closes a braid, then computes four facts about the knot. It ends with a call that fails, and it catches the error:

```perl
package main;
use strict;
use warnings;
use Carp                  qw(croak);
use Math::RiceMath::Knots qw(BraidWord braid_closure jones_polynomial
    knot_determinant fox_coloring_count is_alternating linking_number);

my $word  = BraidWord->new( 2, [ 1, 1, 1 ] );
my $pd    = braid_closure($word);
my $jones = jones_polynomial($pd);
printf "Jones (s=t^(1/2)): low=%d coeffs=%s\n", $jones->low_exponent,
    join q{,}, @{ $jones->coefficients };
printf "determinant: %s\n", knot_determinant($pd);
printf "Fox p=3: %s\n",     fox_coloring_count( $pd, 3 );
printf "alternating: %d\n", is_alternating($pd);

my $ok    = eval { linking_number( $pd, 0, 1 ); 1 };
my $error = $@;
if ( !$ok ) {
    croak $error if !ref($error) || !$error->isa('Math::RiceMath::Knots::Error::InvalidInput');
    printf "error: %s name=%s\n", $error->kind, $error->name;
}

1;
```

<!-- expected output of perl/examples/example.pl -->
```text
Jones (s=t^(1/2)): low=2 coeffs=1,0,0,0,1,0,-1
determinant: 3
Fox p=3: 9
alternating: 1
error: InvalidInput name=j
```

This program shows an error. It asks for the linking number of loop 0 and loop 1 of a knot. A knot has one loop, so the call fails. The program catches the error with `eval` and reads its fields:

```perl
use strict;
use warnings;
use Math::RiceMath::Knots qw(BraidWord braid_closure linking_number);

my $pd = braid_closure( BraidWord->new( 2, [ 1, 1, 1 ] ) );
my $ok = eval { linking_number( $pd, 0, 1 ); 1 };
my $error = $@;
if ( !$ok ) {
    die $error if !ref $error || !$error->isa('Math::RiceMath::Knots::Error::InvalidInput');
    print 'kind: ', $error->kind, "\n";
    print 'name: ', $error->name, "\n";
    print 'reason: ', $error->reason, "\n";
    print "message: $error\n";
}
```

```text
kind: InvalidInput
name: j
reason: must differ from i and be below component count
message: invalid input j: must differ from i and be below component count
```

## Functions

Each function has a section below. The index lists them all. A function takes plain positional arguments. A diagram is a `PdCode` object. A braid word is a `BraidWord` object. A raw array is only an argument of a constructor.

| Function and arguments | Section | Use |
|---|---|---|
| `BraidWord()` | [types](#input-and-result-objects) | Gives the class name `Math::RiceMath::Knots::Braid`. Use it as in `BraidWord->new(...)`. |
| `PdCode()` | [types](#input-and-result-objects) | Gives the class name `Math::RiceMath::Knots::Pd::PdCode`. Use it as in `PdCode->new(...)`. |
| `Roles()` | [types](#input-and-result-objects) | Gives the class name `Math::RiceMath::Knots::Pd::Roles`. Use it as in `Roles->new(...)`. |
| `LaurentPoly()` | [types](#input-and-result-objects) | Gives the class name `Math::RiceMath::Knots::Poly::LaurentPoly`. Use it as in `LaurentPoly->new(...)`. |
| `Poly2()` | [types](#input-and-result-objects) | Gives the class name `Math::RiceMath::Knots::Poly::Poly2`. Use it as in `Poly2->new(...)`. |
| `component_count(pd)` | [component_count](#component_count) | Tells you how many separate loops the diagram has. |
| `writhe(pd)` | [writhe](#writhe) | Tells you the sum of the signs of all crossings. |
| `linking_number(pd, i, j)` | [linking_number](#linking_number) | Tells you how many times two loops of a link wind around each other. |
| `seifert_circle_count(pd)` | [seifert_circle_count](#seifert_circle_count) | Tells you how many circles you get when you smooth every crossing along the direction of the string. |
| `braid_closure(b)` | [braid_closure](#braid_closure) | Turns a braid into the diagram of its closed loop. |
| `exponent_sum(b)` | [exponent_sum](#exponent_sum) | Tells you the number of positive letters minus the number of negative letters of a braid word. |
| `handle_reduce(b)` | [handle_reduce](#handle_reduce) | Makes a braid word shorter without a change of the braid. |
| `is_trivial_braid(b)` | [is_trivial_braid](#is_trivial_braid) | Tells you if a braid does nothing, so that it is the same as no crossings at all. |
| `braids_equal(a, b)` | [braids_equal](#braids_equal) | Tells you if two braid words give the same braid, even when they look different. |
| `sigma_compare(a, b)` | [sigma_compare](#sigma_compare) | Tells you which of two braids is smaller in the Dehornoy order. |
| `burau_matrix(b, out)` | [burau_matrix](#burau_matrix) | Gives you the Burau matrix of a braid: a table of polynomials that describes the braid. |
| `alexander_polynomial(pd)` | [alexander_polynomial](#alexander_polynomial) | Gives you the Alexander polynomial, a formula that is the same for the same knot. |
| `conway_polynomial(pd)` | [conway_polynomial](#conway_polynomial) | Gives you the Conway polynomial, the same knot formula in another letter. |
| `knot_determinant(pd)` | [knot_determinant](#knot_determinant) | Gives you one whole number of a knot. |
| `arf_invariant(pd)` | [arf_invariant](#arf_invariant) | Tells you the Arf invariant of a knot: 0 or 1. |
| `kauffman_bracket(pd)` | [kauffman_bracket](#kauffman_bracket) | Gives you the Kauffman bracket, a raw formula that you make from the diagram. |
| `jones_polynomial(pd)` | [jones_polynomial](#jones_polynomial) | Gives you the Jones polynomial, a well known knot formula. |
| `homfly_polynomial(pd)` | [homfly_polynomial](#homfly_polynomial) | Gives you the HOMFLY-PT polynomial, a formula with two letters. |
| `braid_index_lower_bound(pd)` | [braid_index_lower_bound](#braid_index_lower_bound) | Tells you the least number of strands that a braid needs to make this knot. |
| `is_alternating(pd)` | [is_alternating](#is_alternating) | Tells you if the string goes over, under, over, under all along each loop. |
| `kink_count(pd)` | [kink_count](#kink_count) | Tells you how many small twists a diagram has. |
| `remove_kinks(pd)` | [remove_kinks](#remove_kinks) | Removes all small twists from a diagram. |
| `mirror(pd)` | [mirror](#mirror) | Gives you the mirror image of a diagram. |
| `is_plus_adequate(pd)` | [is_plus_adequate](#is_plus_adequate) | Tells you if a diagram passes the plus adequacy test. |
| `is_minus_adequate(pd)` | [is_minus_adequate](#is_minus_adequate) | Tells you if a diagram passes the minus adequacy test. |
| `all_a_state_circles(pd)` | [all_a_state_circles](#all_a_state_circles) | Tells you how many circles you get when you smooth every crossing the A way. |
| `all_b_state_circles(pd)` | [all_b_state_circles](#all_b_state_circles) | Tells you how many circles you get when you smooth every crossing the B way. |
| `fox_coloring_count(pd, p)` | [fox_coloring_count](#fox_coloring_count) | Tells you how many ways you can colour the edges with numbers modulo a prime so that the colour rule holds at each crossing. |
| `fox_coloring_count_mod(pd, n)` | [fox_coloring_count_mod](#fox_coloring_count_mod) | Tells you the same count for any modulus, not only a prime. |
| `is_fox_colorable(pd, n)` | [is_fox_colorable](#is_fox_colorable) | Tells you if a diagram has a colouring with at least two different colours modulo `n`. |
| `is_tricolorable(pd)` | [is_tricolorable](#is_tricolorable) | Tells you if a diagram can be coloured with three colours and at least two different colours. |
| `PdCode::new` | [PdCode::new](#pdcodenew) | Builds a PD code from a list of crossings. |
| `PdCode::from_oriented` | [PdCode::from_oriented](#pdcodefrom_oriented) | Builds a PD code when you already know the direction of each strand. |
| `PdCode::switched` | [PdCode::switched](#pdcodeswitched) | Changes one crossing from over to under. |
| `PdCode::smoothed` | [PdCode::smoothed](#pdcodesmoothed) | Removes one crossing by a cut and a reconnect along the direction of the string. |
| `BraidWord::new` | [BraidWord::new](#braidwordnew) | Builds a braid word. |

Rules for all functions:

- Component numbers and crossing numbers count from 0. Edge labels count from 1.
- All values are plain numbers with no unit.
- Each example is a complete script. The output is the real output of that script.
- Most examples use the trefoil (the simplest knot, three crossings). It is the closure of the braid word `1 1 1` on two strands.
- For the cost of the bracket and HOMFLY-PT functions, see [Accuracy](#accuracy).

### `component_count`

**In plain words:** Tells you how many separate loops the diagram has. You need it to know if you have a knot (one loop) or a link (more loops).

**Call:** `component_count($pd)`, from `Math::RiceMath::Knots`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `pd` | PdCode object | none (a diagram) | The diagram. | 0 to 64 crossings |

**Result:** Integer. Count of loops. No unit. The empty diagram gives 1.

**Errors:** None. The function does not throw.

**Example:**

```perl
use strict;
use warnings;
use Math::RiceMath::Knots qw(BraidWord braid_closure component_count);

my $pd = braid_closure( BraidWord->new( 2, [ 1, 1 ] ) );
print component_count($pd), "\n";
```

```text
2
```

**Method:** It follows each loop from edge to edge and counts the loops.

### `writhe`

**In plain words:** Tells you the sum of the signs of all crossings. It shows how much the diagram twists. You need it to turn a bracket into a Jones polynomial.

**Call:** `writhe($pd)`, from `Math::RiceMath::Knots`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `pd` | PdCode object | none (a diagram) | The diagram. | 0 to 64 crossings |

**Result:** Integer. Sum of the crossing signs. No unit. It can be negative.

**Errors:** None. The function does not throw.

**Example:**

```perl
use strict;
use warnings;
use Math::RiceMath::Knots qw(BraidWord braid_closure writhe);

my $pd = braid_closure( BraidWord->new( 2, [ 1, 1, 1 ] ) );
print writhe($pd), "\n";
```

```text
3
```

**Method:** It adds the sign of each crossing.

### `linking_number`

**In plain words:** Tells you how many times two loops of a link wind around each other. You need it when a link has two or more loops.

**Call:** `linking_number($pd, $i, $j)`, from `Math::RiceMath::Knots`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `pd` | PdCode object | none (a diagram) | The diagram. | 0 to 64 crossings |
| `i` | integer | none (index from 0) | The number of the first loop. | below the loop count |
| `j` | integer | none (index from 0) | The number of the second loop. | below the loop count; not equal to `i` |

**Result:** Integer. Half the sum of the signs of the crossings between loop `i` and loop `j`. No unit.

**Errors:**

- `Math::RiceMath::Knots::Error::InvalidInput`. Cause: `i` is not below the loop count (error name `i`), or `j` is not below the loop count or equals `i` (error name `j`). To correct: Give two different loop numbers, each below the loop count.

**Example:**

```perl
use strict;
use warnings;
use Math::RiceMath::Knots qw(BraidWord braid_closure linking_number);

my $pd = braid_closure( BraidWord->new( 2, [ 1, 1 ] ) );
print linking_number( $pd, 0, 1 ), "\n";
```

```text
1
```

**Method:** It adds the signs of the crossings that join loop `i` and loop `j`, and halves the sum.

### `seifert_circle_count`

**In plain words:** Tells you how many circles you get when you smooth every crossing along the direction of the string. You need it for questions about the genus and the braid index.

**Call:** `seifert_circle_count($pd)`, from `Math::RiceMath::Knots`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `pd` | PdCode object | none (a diagram) | The diagram. | 0 to 64 crossings |

**Result:** Integer. Count of circles. No unit. The empty diagram gives 1.

**Errors:** None. The function does not throw.

**Example:**

```perl
use strict;
use warnings;
use Math::RiceMath::Knots qw(BraidWord seifert_circle_count braid_closure);

my $pd = braid_closure( BraidWord->new( 2, [ 1, 1, 1 ] ) );
print seifert_circle_count($pd), "\n";
```

```text
2
```

**Method:** It joins the edges that meet at each smoothed crossing and counts the groups.

### `braid_closure`

**In plain words:** Turns a braid into the diagram of its closed loop. You need it when you have a braid and want a knot invariant.

**Call:** `braid_closure($b)`, from `Math::RiceMath::Knots`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `b` | BraidWord object | none (a braid) | The braid word. | 2 to 16 strands, 0 to 64 letters |

**Result:** PdCode object. The checked diagram of the closure.

**Errors:**

- `Math::RiceMath::Knots::Error::InvalidInput`. Cause: A strand takes part in no letter (error name `b`). An empty word has this fault. To correct: Use every strand in at least one letter, or build the word with fewer strands.

**Example:**

```perl
use strict;
use warnings;
use Math::RiceMath::Knots qw(BraidWord braid_closure);

my $pd = braid_closure( BraidWord->new( 2, [ 1, 1, 1 ] ) );
print $pd->crossing_count, q{ }, $pd->component_count, "\n";
```

```text
3 1
```

**Method:** It joins the top of each strand to its bottom and numbers the edges.

### `exponent_sum`

**In plain words:** Tells you the number of positive letters minus the number of negative letters of a braid word. You need it as a quick check of a braid.

**Call:** `exponent_sum($b)`, from `Math::RiceMath::Knots`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `b` | BraidWord object | none (a braid) | The braid word. | 2 to 16 strands, 0 to 64 letters |

**Result:** Integer. Positive letters minus negative letters. No unit. From -64 to 64.

**Errors:** None. The function does not throw.

**Example:**

```perl
use strict;
use warnings;
use Math::RiceMath::Knots qw(BraidWord exponent_sum);

my $w = BraidWord->new( 3, [ 1, -1, 2 ] );
print exponent_sum($w), "\n";
```

```text
1
```

**Method:** It counts the letters by sign.

### `handle_reduce`

**In plain words:** Makes a braid word shorter without a change of the braid. You need it when you want a simpler word.

**Call:** `handle_reduce($b)`, from `Math::RiceMath::Knots`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `b` | BraidWord object | none (a braid) | The braid word. | 2 to 16 strands, 0 to 64 letters |

**Result:** BraidWord object. A new word for the same braid, with the same strand count. It has at most 64 letters.

**Errors:**

- `Math::RiceMath::Knots::Error::NoValue`. Cause: The work needs more than 4096 letters, or the result has more than 64 letters. To correct: Start with a shorter word.

**Example:**

```perl
use strict;
use warnings;
use Math::RiceMath::Knots qw(BraidWord handle_reduce);

my $w = BraidWord->new( 3, [ 1, -1, 2 ] );
my $r = handle_reduce($w);
print join( q{,}, @{ $r->letters } ), "\n";
```

```text
2
```

**Method:** It uses Dehornoy handle reduction: it removes handles one at a time.

### `is_trivial_braid`

**In plain words:** Tells you if a braid does nothing, so that it is the same as no crossings at all. You need it to test a long word.

**Call:** `is_trivial_braid($b)`, from `Math::RiceMath::Knots`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `b` | BraidWord object | none (a braid) | The braid word. | 2 to 16 strands, 0 to 64 letters |

**Result:** Boolean. True when the braid is the identity.

**Errors:**

- `Math::RiceMath::Knots::Error::NoValue`. Cause: The work needs more than 4096 letters. To correct: Start with a shorter word.

**Example:**

```perl
use strict;
use warnings;
use Math::RiceMath::Knots qw(BraidWord is_trivial_braid);

my $w = BraidWord->new( 2, [ 1, -1 ] );
print is_trivial_braid($w) ? "yes" : "no", "\n";
```

```text
yes
```

**Method:** It reduces the word by handle reduction and tests whether no letters stay.

### `braids_equal`

**In plain words:** Tells you if two braid words give the same braid, even when they look different. You need it to compare two words.

**Call:** `braids_equal($a, $b)`, from `Math::RiceMath::Knots`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `a` | BraidWord object | none (a braid) | The first braid word. | 2 to 16 strands, 0 to 64 letters |
| `b` | BraidWord object | none (a braid) | The braid word. | same strand count as `a` |

**Result:** Boolean. True when both words give the same braid.

**Errors:**

- `Math::RiceMath::Knots::Error::InvalidInput`. Cause: The words have different strand counts (error name `b`). To correct: Give two words with the same strand count.
- `Math::RiceMath::Knots::Error::NoValue`. Cause: The work needs more than 4096 letters. To correct: Start with shorter words.

**Example:**

```perl
use strict;
use warnings;
use Math::RiceMath::Knots qw(BraidWord braids_equal);

my $a = BraidWord->new( 3, [ 1, 2, 1 ] );
my $b = BraidWord->new( 3, [ 2, 1, 2 ] );
print braids_equal( $a, $b ) ? "yes" : "no", "\n";
```

```text
yes
```

**Method:** It reduces the word of `a` inverse followed by `b`, and tests whether the result is the identity.

### `sigma_compare`

**In plain words:** Tells you which of two braids is smaller in the Dehornoy order. You need it to sort braids.

**Call:** `sigma_compare($a, $b)`, from `Math::RiceMath::Knots`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `a` | BraidWord object | none (a braid) | The first braid word. | 2 to 16 strands, 0 to 64 letters |
| `b` | BraidWord object | none (a braid) | The braid word. | same strand count as `a` |

**Result:** Integer. -1 when `a` is smaller, 0 when equal, 1 when `a` is greater. No unit.

**Errors:**

- `Math::RiceMath::Knots::Error::InvalidInput`. Cause: The words have different strand counts (error name `b`). To correct: Give two words with the same strand count.
- `Math::RiceMath::Knots::Error::NoValue`. Cause: The work needs more than 4096 letters. To correct: Start with shorter words.

**Example:**

```perl
use strict;
use warnings;
use Math::RiceMath::Knots qw(BraidWord sigma_compare);

my $a = BraidWord->new( 3, [1] );
my $b = BraidWord->new( 3, [2] );
print sigma_compare( $a, $b ), "\n";
```

```text
1
```

**Method:** It reduces `a` inverse followed by `b` and reads the sign of the first letter of the result.

### `burau_matrix`

**In plain words:** Gives you the Burau matrix of a braid: a table of polynomials that describes the braid. You need it for algebra work on braids.

**Call:** `burau_matrix($b, \@out)`, from `Math::RiceMath::Knots`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `b` | BraidWord object | none (a braid) | The braid word. | 2 to 16 strands, 0 to 64 letters |
| `out` | array reference | none (a buffer) | The buffer for the table. | at least strands times strands entries |

**Result:** Integer. The count of entries written (strands times strands). The table goes in `out`, row by row. Extra entries of `out` stay as they were.

**Errors:**

- `Math::RiceMath::Knots::Error::InvalidInput`. Cause: `out` is too short (error name `out`). To correct: Give a buffer of at least strands times strands entries.
- `Math::RiceMath::Knots::Error::NoValue`. Cause: A coefficient or a polynomial is too large for its type. To correct: Use a shorter word.

**Example:**

```perl
use strict;
use warnings;
use Math::RiceMath::Knots qw(BraidWord burau_matrix);

my $w   = BraidWord->new( 2, [1] );
my @out = (undef) x 4;
my $n   = burau_matrix( $w, \@out );
print $n, q{ }, $out[0]->low_exponent, q{ }, join( q{,}, @{ $out[0]->coefficients } ), "\n";
```

```text
4 0 1,-1
```

**Method:** It multiplies one small matrix for each letter.

### `alexander_polynomial`

**In plain words:** Gives you the Alexander polynomial, a formula that is the same for the same knot. You need it to tell two knots apart.

**Call:** `alexander_polynomial($pd)`, from `Math::RiceMath::Knots`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `pd` | PdCode object | none (a diagram) | The diagram. | a knot (one loop), 0 to 20 crossings |

**Result:** LaurentPoly object in `t`. Symmetric. The value at `t = 1` is 1. The unknot gives 1.

**Errors:**

- `Math::RiceMath::Knots::Error::InvalidInput`. Cause: The diagram is a link, or it has more than 20 crossings (error name `pd`). To correct: Give a knot with at most 20 crossings.
- `Math::RiceMath::Knots::Error::NoValue`. Cause: A number is too large for its type, or the result cannot be put in normal form. To correct: Use a diagram with fewer crossings.

**Example:**

```perl
use strict;
use warnings;
use Math::RiceMath::Knots qw(BraidWord alexander_polynomial braid_closure);

my $pd = braid_closure( BraidWord->new( 2, [ 1, 1, 1 ] ) );
my $p = alexander_polynomial($pd);
print $p->low_exponent, q{ }, join( q{,}, @{ $p->coefficients } ), "\n";
```

```text
-1 1,-1,1
```

**Method:** It builds the Alexander matrix, removes one row and one column, and takes the determinant exactly.

### `conway_polynomial`

**In plain words:** Gives you the Conway polynomial, the same knot formula in another letter. You need it when you want small whole numbers in front of the powers of `z`.

**Call:** `conway_polynomial($pd)`, from `Math::RiceMath::Knots`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `pd` | PdCode object | none (a diagram) | The diagram. | a knot (one loop), 0 to 20 crossings |

**Result:** LaurentPoly object in `z`. The unknot gives 1.

**Errors:**

- `Math::RiceMath::Knots::Error::InvalidInput`. Cause: The diagram is a link, or it has more than 20 crossings (error name `pd`). To correct: Give a knot with at most 20 crossings.
- `Math::RiceMath::Knots::Error::NoValue`. Cause: A number is too large for its type, or the result has too many terms. To correct: Use a diagram with fewer crossings.

**Example:**

```perl
use strict;
use warnings;
use Math::RiceMath::Knots qw(BraidWord conway_polynomial braid_closure);

my $pd = braid_closure( BraidWord->new( 2, [ 1, 1, 1 ] ) );
my $p = conway_polynomial($pd);
print $p->low_exponent, q{ }, join( q{,}, @{ $p->coefficients } ), "\n";
```

```text
0 1,0,1
```

**Method:** It computes the Alexander polynomial and writes it in `z`.

### `knot_determinant`

**In plain words:** Gives you one whole number of a knot. You need it as a quick test: different numbers mean different knots.

**Call:** `knot_determinant($pd)`, from `Math::RiceMath::Knots`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `pd` | PdCode object | none (a diagram) | The diagram. | a knot (one loop), 0 to 20 crossings |

**Result:** String of decimal digits. A whole number, at least 1. The unknot gives 1. Do not convert it to a float.

**Errors:**

- `Math::RiceMath::Knots::Error::InvalidInput`. Cause: The diagram is a link, or it has more than 20 crossings (error name `pd`). To correct: Give a knot with at most 20 crossings.
- `Math::RiceMath::Knots::Error::NoValue`. Cause: The number is too large for its type. To correct: Use a diagram with fewer crossings.

**Example:**

```perl
use strict;
use warnings;
use Math::RiceMath::Knots qw(BraidWord knot_determinant braid_closure);

my $pd = braid_closure( BraidWord->new( 2, [ 1, 1, 1 ] ) );
print knot_determinant($pd), "\n";
```

```text
3
```

**Method:** It takes the absolute value of the Alexander polynomial at -1.

### `arf_invariant`

**In plain words:** Tells you the Arf invariant of a knot: 0 or 1. You need it to tell apart some knots that other numbers do not separate.

**Call:** `arf_invariant($pd)`, from `Math::RiceMath::Knots`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `pd` | PdCode object | none (a diagram) | The diagram. | a knot (one loop), 0 to 20 crossings |

**Result:** Integer. 0 or 1.

**Errors:**

- `Math::RiceMath::Knots::Error::InvalidInput`. Cause: The diagram is a link, or it has more than 20 crossings (error name `pd`). To correct: Give a knot with at most 20 crossings.
- `Math::RiceMath::Knots::Error::NoValue`. Cause: A number is too large for its type. To correct: Use a diagram with fewer crossings.

**Example:**

```perl
use strict;
use warnings;
use Math::RiceMath::Knots qw(BraidWord arf_invariant braid_closure);

my $pd = braid_closure( BraidWord->new( 2, [ 1, 1, 1 ] ) );
print arf_invariant($pd), "\n";
```

```text
1
```

**Method:** It reads the coefficient of `z` squared in the Conway polynomial, modulo 2.

### `kauffman_bracket`

**In plain words:** Gives you the Kauffman bracket, a raw formula that you make from the diagram. You need it as the first step of the Jones polynomial.

**Call:** `kauffman_bracket($pd)`, from `Math::RiceMath::Knots`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `pd` | PdCode object | none (a diagram) | The diagram. | 0 to 24 crossings; a link is allowed |

**Result:** LaurentPoly object in `A`. The unknot gives 1.

**Errors:**

- `Math::RiceMath::Knots::Error::InvalidInput`. Cause: The diagram has more than 24 crossings (error name `pd`). To correct: Give a diagram with at most 24 crossings.
- `Math::RiceMath::Knots::Error::NoValue`. Cause: A number is too large, or the result has too many terms. To correct: Use a diagram with fewer crossings.

**Example:**

```perl
use strict;
use warnings;
use Math::RiceMath::Knots qw(BraidWord braid_closure kauffman_bracket);

my $pd = braid_closure( BraidWord->new( 2, [ 1, 1, 1 ] ) );
my $p = kauffman_bracket($pd);
print $p->low_exponent, q{ }, join( q{,}, @{ $p->coefficients } ), "\n";
```

```text
-7 1,0,0,0,-1,0,0,0,0,0,0,0,-1
```

**Method:** It sums over all smoothings of all crossings. That is 2 to the power of the crossing count states.

### `jones_polynomial`

**In plain words:** Gives you the Jones polynomial, a well known knot formula. You need it to tell a knot from its mirror image, and to tell many knots apart.

**Call:** `jones_polynomial($pd)`, from `Math::RiceMath::Knots`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `pd` | PdCode object | none (a diagram) | The diagram. | 0 to 24 crossings; a link is allowed |

**Result:** LaurentPoly object in `s`, where `s` squared is `t`. For a knot all powers are even.

**Errors:**

- `Math::RiceMath::Knots::Error::InvalidInput`. Cause: The diagram has more than 24 crossings (error name `pd`). To correct: Give a diagram with at most 24 crossings.
- `Math::RiceMath::Knots::Error::NoValue`. Cause: A number is too large, or the result has too many terms. To correct: Use a diagram with fewer crossings.

**Example:**

```perl
use strict;
use warnings;
use Math::RiceMath::Knots qw(BraidWord braid_closure jones_polynomial);

my $pd = braid_closure( BraidWord->new( 2, [ 1, 1, 1 ] ) );
my $p = jones_polynomial($pd);
print $p->low_exponent, q{ }, join( q{,}, @{ $p->coefficients } ), "\n";
```

```text
2 1,0,0,0,1,0,-1
```

**Method:** It computes the bracket and multiplies it by a factor that uses the writhe.

### `homfly_polynomial`

**In plain words:** Gives you the HOMFLY-PT polynomial, a formula with two letters. It holds more than the Jones and Alexander formulas. You need it for a fine test of two knots.

**Call:** `homfly_polynomial($pd)`, from `Math::RiceMath::Knots`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `pd` | PdCode object | none (a diagram) | The diagram. | 0 to 20 crossings; a link is allowed |

**Result:** Poly2 object in `v` and `z`. The powers of `v` run from -32 to 31, and the powers of `z` from -12 to 19.

**Errors:**

- `Math::RiceMath::Knots::Error::InvalidInput`. Cause: The diagram has more than 20 crossings (error name `pd`). To correct: Give a diagram with at most 20 crossings.
- `Math::RiceMath::Knots::Error::NoValue`. Cause: A coefficient is too large, or a power is outside the range. To correct: Use a diagram with fewer crossings.

**Example:**

```perl
use strict;
use warnings;
use Math::RiceMath::Knots qw(BraidWord homfly_polynomial braid_closure);

my $pd = braid_closure( BraidWord->new( 2, [ 1, 1, 1 ] ) );
my $p = homfly_polynomial($pd);
print join( q{ }, $p->coefficient( -2, 0 ), $p->coefficient( -4, 0 ), $p->coefficient( -2, 2 ) ), "\n";
```

```text
0 0 0
```

**Method:** It uses the skein rule: it changes a crossing and smooths it, step by step.

### `braid_index_lower_bound`

**In plain words:** Tells you the least number of strands that a braid needs to make this knot. The true number is this number or more. You need it to judge how complex a knot is.

**Call:** `braid_index_lower_bound($pd)`, from `Math::RiceMath::Knots`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `pd` | PdCode object | none (a diagram) | The diagram. | 0 to 20 crossings; a link is allowed |

**Result:** Integer. A whole number, at least 1. The unknot gives 1. No unit (a count of strands).

**Errors:**

- `Math::RiceMath::Knots::Error::InvalidInput`. Cause: The diagram has more than 20 crossings (error name `pd`). To correct: Give a diagram with at most 20 crossings.
- `Math::RiceMath::Knots::Error::NoValue`. Cause: The HOMFLY-PT polynomial does not fit its type, or it has no `v` range. To correct: Use a diagram with fewer crossings.

**Example:**

```perl
use strict;
use warnings;
use Math::RiceMath::Knots qw(BraidWord braid_index_lower_bound braid_closure);

my $pd = braid_closure( BraidWord->new( 2, [ 1, 1, 1 ] ) );
print braid_index_lower_bound($pd), "\n";
```

```text
2
```

**Method:** It takes the width of the `v` powers of the HOMFLY-PT polynomial, halves it and adds 1.

### `is_alternating`

**In plain words:** Tells you if the string goes over, under, over, under all along each loop. You need it because alternating knots have simpler rules.

**Call:** `is_alternating($pd)`, from `Math::RiceMath::Knots`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `pd` | PdCode object | none (a diagram) | The diagram. | 0 to 64 crossings |

**Result:** Boolean. The empty diagram gives true.

**Errors:** None. The function does not throw.

**Example:**

```perl
use strict;
use warnings;
use Math::RiceMath::Knots qw(BraidWord is_alternating braid_closure);

my $pd = braid_closure( BraidWord->new( 2, [ 1, 1, 1 ] ) );
print is_alternating($pd) ? "yes" : "no", "\n";
```

```text
yes
```

**Method:** It follows each loop and checks that each crossing swaps over and under.

### `kink_count`

**In plain words:** Tells you how many small twists a diagram has. You need it to see if you can make the diagram simpler.

**Call:** `kink_count($pd)`, from `Math::RiceMath::Knots`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `pd` | PdCode object | none (a diagram) | The diagram. | 0 to 64 crossings |

**Result:** Integer. Count of kinks. No unit.

**Errors:** None. The function does not throw.

**Example:**

```perl
use strict;
use warnings;
use Math::RiceMath::Knots qw(PdCode kink_count);

my $pd = PdCode->new( [ [ 1, 1, 2, 2 ] ] );
print kink_count($pd), "\n";
```

```text
1
```

**Method:** It looks for a crossing whose two edges join each other.

### `remove_kinks`

**In plain words:** Removes all small twists from a diagram. You need it as a first step, because a diagram with fewer crossings runs faster in the other functions.

**Call:** `my ($new, $extra) = remove_kinks($pd)`, from `Math::RiceMath::Knots`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `pd` | PdCode object | none (a diagram) | The diagram. | 0 to 64 crossings |

**Result:** A list of two values: a PdCode object (the diagram without kinks) and an integer (the count of extra crossing-free circles that the removal leaves out of the diagram). Call it in list context.

**Errors:**

- `Math::RiceMath::Knots::Error::InvalidInput`. Cause: A smoothing in the work does not give a valid diagram. To correct: Build the diagram with its constructor first. A diagram that the constructor accepts does not give this error.

**Example:**

```perl
use strict;
use warnings;
use Math::RiceMath::Knots qw(PdCode remove_kinks);

my $pd = PdCode->new( [ [ 1, 1, 2, 2 ] ] );
my ( $out, $extra ) = remove_kinks($pd);
print $out->crossing_count, q{ }, $extra, "\n";
```

```text
0 0
```

**Method:** It smooths the crossing of each kink, one at a time, until none is left.

### `mirror`

**In plain words:** Gives you the mirror image of a diagram. You need it to test if a knot is the same as its mirror image.

**Call:** `mirror($pd)`, from `Math::RiceMath::Knots`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `pd` | PdCode object | none (a diagram) | The diagram. | 0 to 64 crossings |

**Result:** PdCode object. A new diagram with each crossing changed. The labels stay.

**Errors:** None. The function does not throw.

**Example:**

```perl
use strict;
use warnings;
use Math::RiceMath::Knots qw(BraidWord mirror braid_closure);

my $pd = braid_closure( BraidWord->new( 2, [ 1, 1, 1 ] ) );
my $m = mirror($pd);
print join( q{,}, @{ $pd->crossings->[0] } ), "\n";
print join( q{,}, @{ $m->crossings->[0] } ), "\n";
```

```text
4,2,5,1
1,4,2,5
```

**Method:** It swaps the over and under strand at each crossing.

### `is_plus_adequate`

**In plain words:** Tells you if a diagram passes the plus adequacy test. A diagram that passes it shows its crossing count in the Jones polynomial. You need it to know how good a diagram is.

**Call:** `is_plus_adequate($pd)`, from `Math::RiceMath::Knots`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `pd` | PdCode object | none (a diagram) | The diagram. | 0 to 64 crossings |

**Result:** Boolean.

**Errors:** None. The function does not throw.

**Example:**

```perl
use strict;
use warnings;
use Math::RiceMath::Knots qw(BraidWord braid_closure is_plus_adequate);

my $pd = braid_closure( BraidWord->new( 2, [ 1, 1, 1 ] ) );
print is_plus_adequate($pd) ? "yes" : "no", "\n";
```

```text
yes
```

**Method:** It smooths each crossing the A way, and tests that the two arcs at each crossing lie on different circles.

### `is_minus_adequate`

**In plain words:** Tells you if a diagram passes the minus adequacy test. It is the same test with the other smoothing. You need it together with `is_plus_adequate`.

**Call:** `is_minus_adequate($pd)`, from `Math::RiceMath::Knots`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `pd` | PdCode object | none (a diagram) | The diagram. | 0 to 64 crossings |

**Result:** Boolean.

**Errors:** None. The function does not throw.

**Example:**

```perl
use strict;
use warnings;
use Math::RiceMath::Knots qw(BraidWord braid_closure is_minus_adequate);

my $pd = braid_closure( BraidWord->new( 2, [ 1, 1, 1 ] ) );
print is_minus_adequate($pd) ? "yes" : "no", "\n";
```

```text
yes
```

**Method:** It smooths each crossing the B way, and tests that the two arcs at each crossing lie on different circles.

### `all_a_state_circles`

**In plain words:** Tells you how many circles you get when you smooth every crossing the A way. You need it for the adequacy tests and for the width of the bracket.

**Call:** `all_a_state_circles($pd)`, from `Math::RiceMath::Knots`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `pd` | PdCode object | none (a diagram) | The diagram. | 0 to 64 crossings |

**Result:** Integer. Count of circles. No unit. The empty diagram gives 1.

**Errors:** None. The function does not throw.

**Example:**

```perl
use strict;
use warnings;
use Math::RiceMath::Knots qw(BraidWord braid_closure all_a_state_circles);

my $pd = braid_closure( BraidWord->new( 2, [ 1, 1, 1 ] ) );
print all_a_state_circles($pd), "\n";
```

```text
2
```

**Method:** It joins the edges of each smoothing and counts the groups.

### `all_b_state_circles`

**In plain words:** Tells you how many circles you get when you smooth every crossing the B way. You need it together with `all_a_state_circles`.

**Call:** `all_b_state_circles($pd)`, from `Math::RiceMath::Knots`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `pd` | PdCode object | none (a diagram) | The diagram. | 0 to 64 crossings |

**Result:** Integer. Count of circles. No unit. The empty diagram gives 1.

**Errors:** None. The function does not throw.

**Example:**

```perl
use strict;
use warnings;
use Math::RiceMath::Knots qw(BraidWord braid_closure all_b_state_circles);

my $pd = braid_closure( BraidWord->new( 2, [ 1, 1, 1 ] ) );
print all_b_state_circles($pd), "\n";
```

```text
3
```

**Method:** It joins the edges of each smoothing and counts the groups.

### `fox_coloring_count`

**In plain words:** Tells you how many ways you can colour the edges with numbers modulo a prime so that the colour rule holds at each crossing. You need it to tell knots apart.

**Call:** `fox_coloring_count($pd, $p)`, from `Math::RiceMath::Knots`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `pd` | PdCode object | none (a diagram) | The diagram. | 0 to 64 crossings |
| `p` | integer | none (a whole number) | The prime modulus. | a prime from 2 to 65535 |

**Result:** Integer, or a Math::BigInt object above 2^31. The count of colourings, with the one-colour ones. The unknot gives `p`.

**Errors:**

- `Math::RiceMath::Knots::Error::InvalidInput`. Cause: `p` is not a prime below 65536 (error name `p`). To correct: Give a prime from 2 to 65535.
- `Math::RiceMath::Knots::Error::NoValue`. Cause: The count does not fit 128 bits. To correct: Use a diagram with fewer crossings.

**Example:**

```perl
use strict;
use warnings;
use Math::RiceMath::Knots qw(BraidWord braid_closure fox_coloring_count);

my $pd = braid_closure( BraidWord->new( 2, [ 1, 1, 1 ] ) );
print fox_coloring_count( $pd, 3 ), "\n";
```

```text
9
```

**Method:** It solves the colour rule as a set of linear equations modulo `p`.

### `fox_coloring_count_mod`

**In plain words:** Tells you the same count for any modulus, not only a prime. You need it when you work modulo 4, 6 or 9.

**Call:** `fox_coloring_count_mod($pd, $n)`, from `Math::RiceMath::Knots`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `pd` | PdCode object | none (a diagram) | The diagram. | 0 to 64 crossings |
| `n` | integer | none (a whole number) | The modulus. | 2 to 65535; not only a prime |

**Result:** Integer, or a Math::BigInt object above 2^31. The count of colourings, with the one-colour ones. The unknot gives `n`.

**Errors:**

- `Math::RiceMath::Knots::Error::InvalidInput`. Cause: `n` is outside 2 to 65535 (error name `n`). To correct: Give `n` from 2 to 65535.
- `Math::RiceMath::Knots::Error::NoValue`. Cause: The count does not fit 128 bits. To correct: Use a diagram with fewer crossings.

**Example:**

```perl
use strict;
use warnings;
use Math::RiceMath::Knots qw(BraidWord braid_closure fox_coloring_count_mod);

my $pd = braid_closure( BraidWord->new( 2, [ 1, 1, 1 ] ) );
print fox_coloring_count_mod( $pd, 4 ), "\n";
```

```text
4
```

**Method:** It reduces the equations for each prime power of `n` and combines the results.

### `is_fox_colorable`

**In plain words:** Tells you if a diagram has a colouring with at least two different colours modulo `n`. You need it for a quick yes or no.

**Call:** `is_fox_colorable($pd, $n)`, from `Math::RiceMath::Knots`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `pd` | PdCode object | none (a diagram) | The diagram. | 0 to 64 crossings |
| `n` | integer | none (a whole number) | The modulus. | 2 to 65535 |

**Result:** Boolean. True when a colouring with two or more colours exists.

**Errors:**

- `Math::RiceMath::Knots::Error::InvalidInput`. Cause: `n` is outside 2 to 65535 (error name `n`). To correct: Give `n` from 2 to 65535.

**Example:**

```perl
use strict;
use warnings;
use Math::RiceMath::Knots qw(BraidWord braid_closure is_fox_colorable);

my $pd = braid_closure( BraidWord->new( 2, [ 1, 1, 1 ] ) );
print is_fox_colorable( $pd, 5 ) ? "yes" : "no", "\n";
```

```text
no
```

**Method:** It compares the number of colourings with the number of one-colour ones.

### `is_tricolorable`

**In plain words:** Tells you if a diagram can be coloured with three colours and at least two different colours. You need it to prove that a knot is not the unknot.

**Call:** `is_tricolorable($pd)`, from `Math::RiceMath::Knots`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `pd` | PdCode object | none (a diagram) | The diagram. | 0 to 64 crossings |

**Result:** Boolean.

**Errors:** None. The function does not throw.

**Example:**

```perl
use strict;
use warnings;
use Math::RiceMath::Knots qw(BraidWord braid_closure is_tricolorable);

my $pd = braid_closure( BraidWord->new( 2, [ 1, 1, 1 ] ) );
print is_tricolorable($pd) ? "yes" : "no", "\n";
```

```text
yes
```

**Method:** It checks for a colouring modulo 3 that is not constant.

### `PdCode::new`

**In plain words:** Builds a PD code from a list of crossings. You need it as the first step for most functions above.

**Call:** `PdCode->new($crossings)`, from `Math::RiceMath::Knots`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `crossings` | array reference | none (edge labels) | Four-label array references, one for each crossing. | 0 to 64 crossings; each label from 1 to 2n appears twice |

**Result:** PdCode object. The checked diagram.

**Errors:**

- `Math::RiceMath::Knots::Error::InvalidInput`. Cause: More than 64 crossings, a label that is not used twice, a diagram that is not flat, or labels that give no direction for a loop (error name `crossings`). To correct: Correct the labels.

**Example:**

```perl
use strict;
use warnings;
use Math::RiceMath::Knots qw(PdCode);

my $pd = PdCode->new( [ [ 3, 2, 4, 1 ], [ 2, 3, 1, 4 ] ] );
print $pd->crossing_count, "\n";
```

```text
2
```

**Method:** It checks the rules and finds the direction and sign of each crossing from the labels.

### `PdCode::from_oriented`

**In plain words:** Builds a PD code when you already know the direction of each strand. You need it when your data has the role of each strand.

**Call:** `PdCode->from_oriented($roles)`, from `Math::RiceMath::Knots`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `roles` | array reference of `Roles` objects | none | One object for each crossing. Make it with `Roles->new(under_in => ..., under_out => ..., over_in => ..., over_out => ..., positive => ...)`. | 0 to 64 crossings; each label not 0 |

**Result:** PdCode object. The checked diagram, with new labels.

**Errors:**

- `Math::RiceMath::Knots::Error::InvalidInput`. Cause: The roles break a rule of the PD code, or they do not agree with each other (error name `roles`). To correct: Correct the roles.

**Example:**

```perl
use strict;
use warnings;
use Math::RiceMath::Knots qw(BraidWord PdCode braid_closure);

my $pd = braid_closure( BraidWord->new( 2, [ 1, 1 ] ) );
my $new = PdCode->from_oriented( [ $pd->roles(0), $pd->roles(1) ] );
print $new->crossing_count, "\n";
```

```text
2
```

**Method:** It checks the roles and renumbers the edges.

### `PdCode::switched`

**In plain words:** Changes one crossing from over to under. You need it to see what happens when one crossing changes.

**Call:** `$pd->switched($crossing)`, from `Math::RiceMath::Knots`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `crossing` | integer | none (index from 0) | The crossing to change. | below the crossing count |

**Result:** PdCode object. A new diagram.

**Errors:**

- `Math::RiceMath::Knots::Error::InvalidInput`. Cause: `crossing` is not below the crossing count (error name `crossing`). To correct: Give an index below `crossing_count`.

**Example:**

```perl
use strict;
use warnings;
use Math::RiceMath::Knots qw(BraidWord braid_closure writhe);

my $pd = braid_closure( BraidWord->new( 2, [ 1, 1, 1 ] ) );
my $s = $pd->switched(0);
print writhe($pd), q{ }, writhe($s), "\n";
```

```text
3 1
```

**Method:** It swaps the over and under strand at that crossing.

### `PdCode::smoothed`

**In plain words:** Removes one crossing by a cut and a reconnect along the direction of the string. You need it to simplify a diagram step by step.

**Call:** `my ($new, $extra) = $pd->smoothed($crossing)`, from `Math::RiceMath::Knots`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `crossing` | integer | none (index from 0) | The crossing to remove. | below the crossing count |

**Result:** A list of two values: a PdCode object (the new diagram) and an integer (the count of extra crossing-free circles). Call it in list context.

**Errors:**

- `Math::RiceMath::Knots::Error::InvalidInput`. Cause: `crossing` is not below the crossing count, or the result is not a valid diagram (error name `crossing` or `roles`). To correct: Give an index below `crossing_count`.

**Example:**

```perl
use strict;
use warnings;
use Math::RiceMath::Knots qw(BraidWord braid_closure);

my $pd = braid_closure( BraidWord->new( 2, [ 1, 1, 1 ] ) );
my ( $s, $extra ) = $pd->smoothed(0);
print $s->crossing_count, q{ }, $extra, "\n";
```

```text
2 0
```

**Method:** It joins the strands at the crossing so that they do not cross.

### `BraidWord::new`

**In plain words:** Builds a braid word. You need it as the first step for the functions on braids.

**Call:** `BraidWord->new($strands, $letters)`, from `Math::RiceMath::Knots`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `strands` | integer | none (a count) | The number of strands. | 2 to 16 |
| `letters` | array reference of integers | none | The letters. Letter `k` makes strand `k` and strand `k+1` cross. The sign gives the way. The default is an empty list. | 0 to 64 letters; size from 1 to `strands` minus 1 |

**Result:** BraidWord object. The checked word.

**Errors:**

- `Math::RiceMath::Knots::Error::InvalidInput`. Cause: `strands` is outside 2 to 16 (name `strands`), there are more than 64 letters, or a letter is 0 or too large (name `letters`). To correct: Correct the strands or the letters.

**Example:**

```perl
use strict;
use warnings;
use Math::RiceMath::Knots qw(BraidWord);

my $w = BraidWord->new( 3, [ 1, -2, 1 ] );
print $w->strands, q{ }, join( q{,}, @{ $w->letters } ), "\n";
```

```text
3 1,-2,1
```

**Method:** It checks each rule and stores the word.

### Input and result objects

- `BraidWord->new(strands, letters)`: 2 to 16 strands, at most 64 letters, each letter with `1 <= abs(letter) < strands`. Methods: `strands`, `letters` (an array reference), `len`, `is_empty` and `inverse` (a new word). An empty word is valid, but `braid_closure` cannot close it.
- `PdCode->new(crossings)`: an array reference of four-label array references. Each crossing `[a, b, c, d]` lists the edges counterclockwise, from the incoming under edge `a`. The edge `c` is the outgoing under edge. `PdCode->unknot` is one circle with no crossing. A link with an extra circle that has no crossing cannot be represented.
- `PdCode` methods: `crossings` (array reference), `crossing_count`, `edge_count`, `component_count`, `component_of(edge)`, `next_edge(edge)`, `roles(crossing)` and `sign(crossing)`. The last three give `undef` for an index that is not valid. `switched(crossing)` and `smoothed(crossing)` are described above. Treat the stored arrays as read-only.
- `Roles->new(under_in => ..., under_out => ..., over_in => ..., over_out => ..., positive => ...)`: the role of each strand at one crossing. Methods `tuple` and `switched`.
- `LaurentPoly`: constructors `new(low, coefficients)`, `zero`, `one`, `monomial(coefficient, exponent)` and `from_coefficients(low, coefficients)`. Methods `low_exponent` and `high_exponent` (`undef` for zero), `coefficients` (array reference), `coefficient(exponent)` (0 for a power that is absent), `is_zero`, `checked_add`, `checked_sub`, `checked_mul`, `checked_scale(c)`, `shifted(k)` and `evaluate(t)`. A negative power needs `t` equal to 1 or -1.
- `Poly2`: constructors `new`, `zero` and `one`. Methods `add_term(coefficient, v_exp, z_exp)` (it changes the object), `coefficient(v_exp, z_exp)`, `checked_add(other)`, `is_zero`, `v_range` and `z_range` (each gives an array reference `[low, high]`, or `undef` for zero).

## Errors

A call that fails throws an object. Its class comes from `Math::RiceMath::Knots::Error`. Read `$@` at once after `eval`. Test it with `ref` and `isa` before you use it:

- `Math::RiceMath::Knots::Error::InvalidInput`: methods `kind` (the text `InvalidInput`), `name` (the argument), `reason` and `message`. An argument breaks a rule. Correct the argument. Examples: a bad constructor argument, a loop number that is too large, a bad modulus, braid words with different strand counts, a link given to a function that needs a knot, and a crossing limit that is passed.
- `Math::RiceMath::Knots::Error::NoValue`: methods `kind` (the text `NoValue`), `reason` and `message`. `name` is `undef`. A number does not fit its type, a polynomial is too large, or the braid work is too large. Use a smaller input.

Both classes give their message when you print them. An overflow on the way can fail a call even when the final result would fit. A wrong type of argument (for example a raw array instead of a `PdCode`) is a Perl fault. It is not always one of these objects.

```perl
my $ok = eval { linking_number( $pd, 0, 1 ); 1 };
my $error = $@;
if ( !$ok ) {
    die $error if !ref $error || !$error->isa('Math::RiceMath::Knots::Error::InvalidInput');
    print $error->name, q{: }, $error->reason, "\n";
}
```

## Number types

- Counts, writhe, linking number and exponent sum are Perl integers.
- A knot determinant is a string of decimal digits. Do not convert it to a float.
- Fox colouring counts are integers. A count above 2^31 is a `Math::BigInt` object.
- A true or false result is a Perl truth value. Test it for truth. Do not compare it with a text.
- A `LaurentPoly` holds at most 128 coefficients. Coefficients are signed 64-bit integers. Powers are signed 32-bit integers.
- A `Poly2` has the powers of `v` from -32 to 31, and the powers of `z` from -12 to 19.
- Do not convert an exact value to a floating-point number.

## Accuracy

Every result is exact. The module uses whole numbers only, so the largest error is 0.

The tests compare each result of each function with reference values for many diagrams. Separate programs made the reference values. They share no code with this module. The values are the same in every case. The tests also compare the errors.

The Kauffman bracket and HOMFLY-PT calculations have a cost that grows very fast with the crossing count. The crossing limits do not bound the run time. Handle reduction does not give a canonical normal form.

## Release notes

Newest first. This list holds what a Perl user can see. The full list is in [CHANGELOG.md](https://github.com/ricemath/ricemath-knots/blob/main/CHANGELOG.md).

- **Unreleased:** no change in the Perl module.
- **0.1.1:** the first version of the Perl module, with all 31 functions and the classes `BraidWord`, `PdCode`, `Roles`, `LaurentPoly` and `Poly2`. Version 0.1.2 is on CPAN: install it with `cpanm Math::RiceMath::Knots`.
- **0.1.0:** the first set of functions, in the Rust crate (crates.io, 2026-12-08): diagram functions, braid functions, bracket and Jones, Alexander, Conway and HOMFLY-PT, Fox colourings, handle reduction and diagram moves.

## Help

Ask a question or report a fault on the [issues page](https://github.com/ricemath/ricemath-knots/issues).

## Technical notes

This part is for maintainers.

- The module is a pure-Perl port. It follows the same exact integer rules as the Rust crate. The [C interface](https://github.com/ricemath/ricemath-knots/blob/main/docs/c-api.md) and the [Python binding](https://github.com/ricemath/ricemath-knots/blob/main/docs/python.md) are separate routes that call the Rust code.
- The distribution is `perl/` with `Makefile.PL` and a MANIFEST. The licence is MIT OR Apache-2.0. No knot table data is in it.
- Run the tests from the repository root with `prove -I perl/lib -r perl/t`. Run them on the checkout, before MakeMaker builds: the MANIFEST test rejects extra files in `perl/`. `Test2::V0`, `Perl::Critic` and `Perl::Tidy` are development tools.
- The gate checks the syntax with `perl -c`, the POD with `podchecker`, `Perl::Critic` at severity 3 with `perl/.perlcriticrc`, and that `perltidy --profile=perl/.perltidyrc -st` leaves each file unchanged. A lint exception names its policy and reason: `## no critic (Policy::Name) -- reason`.
- `perl/t/20-docs.t` checks that the first Perl block of this page equals `perl/examples/example.pl`, runs it and compares its output with the marked text block. It also checks that each export is in the index. `perl/t/22-pages.t` runs every other example of this page and compares its output with the text block after it.
- `perl/t/21-dist.t` copies the distribution files to a temporary folder outside the checkout, runs `perl Makefile.PL`, `make distcheck` and `make dist`, and checks that the tarball holds each MANIFEST entry. It skips when `make` is absent. It uploads nothing.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-knots/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-knots/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
