# Math::RiceMath::Knots, for Perl

**Languages:** [Rust](https://github.com/ricemath/ricemath-knots/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-knots/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-knots/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-knots/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-knots/blob/main/docs/c-api.md) | [R (under construction)](https://github.com/ricemath/ricemath-knots/blob/main/docs/pages/under-construction.md#r) | [Perl](https://github.com/ricemath/ricemath-knots/blob/main/docs/perl.md) | [Java (under construction)](https://github.com/ricemath/ricemath-knots/blob/main/docs/pages/under-construction.md#java) | [Ada (under construction)](https://github.com/ricemath/ricemath-knots/blob/main/docs/pages/under-construction.md#ada) | [Kotlin (under construction)](https://github.com/ricemath/ricemath-knots/blob/main/docs/pages/under-construction.md#kotlin) | [Fortran (under construction)](https://github.com/ricemath/ricemath-knots/blob/main/docs/pages/under-construction.md#fortran) | [MATLAB and Octave](https://github.com/ricemath/ricemath-knots/blob/main/docs/matlab.md) | [C# and .NET (under construction)](https://github.com/ricemath/ricemath-knots/blob/main/docs/pages/under-construction.md#csharp) | [Excel](https://github.com/ricemath/ricemath-knots/blob/main/docs/excel.md) | [PHP (under construction)](https://github.com/ricemath/ricemath-knots/blob/main/docs/pages/under-construction.md#php) | [Swift (under construction)](https://github.com/ricemath/ricemath-knots/blob/main/docs/pages/under-construction.md#swift) | [Visual Basic (under construction)](https://github.com/ricemath/ricemath-knots/blob/main/docs/pages/under-construction.md#vb)

Take a piece of string. Tie a knot in it. Join the two ends. You now have a closed loop with a knot in it.

You often need to answer a question about such a loop. Is it really knotted, or can you untie it without a cut? Are two loops the same knot?

This library answers such questions with exact whole numbers. You describe the loop as a list of crossings. The library returns numbers and formulas (called invariants) that stay the same for the same knot.

Mathematicians, students and software authors use it. A person who studies DNA loops or tangled ropes can use it too. For example: you give the list of crossings of a loop that looks like a trefoil (the simplest knot, with three crossings). The Jones polynomial tells you that the loop is not the plain loop.

This page is for the Perl module `Math::RiceMath::Knots`, version 0.1.1. It is written in pure Perl. It needs no compiler and no Rust library. Each result is exact.

- **Knot:** a closed loop of string in space. It does not cross itself in space.
- **Link:** several closed loops that may be tangled together. A knot is a link with one loop.
- **Component:** one loop of a link.
- **Unknot:** the plain loop with no knot.
- **Diagram:** a flat drawing of a knot or link. At each place where the string crosses itself, one part goes over and one part goes under.
- **Crossing:** a place in a diagram where one part of the string passes over another part.
- **Edge:** a piece of string between two undercrossings. Each edge has a number (a label).
- **PD code:** a list of crossings. Each crossing is four edge labels. PD means "planar diagram".
- **Orientation:** a direction of travel along each loop.
- **Writhe:** the sum of the signs of all crossings. A crossing has the sign +1 or -1, by the way the two parts turn.
- **Braid:** several strands that go up and cross each other. They never turn back.
- **Braid word:** a list of numbers that tells which neighbouring strands cross, and in which way.
- **Closure of a braid:** the loop that you get when you join the top ends of a braid to its bottom ends.
- **Mirror image:** the diagram with every crossing changed from over to under.
- **Kink:** a small twist in a loop. It makes one extra crossing that you can remove.
- **Smoothing:** the cut and reconnect of a crossing so that the two parts do not cross.
- **Seifert circle:** a circle that you get when you smooth every crossing of an oriented diagram.
- **Invariant:** a number or formula that does not change when you move the string without a cut.
- **Polynomial:** a sum of powers of a letter, for example 2t - 3 + t^2. The library gives the whole number in front of each power.
- **Laurent polynomial:** a polynomial that may also have negative powers, for example t^-1 + 1.
- **Alexander, Conway, Jones and HOMFLY-PT polynomials, Kauffman bracket:** known invariants. Each one is a polynomial that you compute from a diagram.
- **Determinant of a knot:** a whole number that you get from the Alexander polynomial.
- **Arf invariant:** 0 or 1. It is a property of a knot.
- **Fox colouring:** a way to give each edge a number modulo n, so that a rule holds at each crossing. The rule is: twice the over edge equals the sum of the two under edges, modulo n.
- **Modulo n:** you count in a circle of n numbers, from 0 to n-1.
- **Prime:** a whole number above 1 that only 1 and itself divide.
- **Tricolourable:** a diagram that has a Fox colouring modulo 3 with at least two different numbers.
- **Adequate diagram:** a diagram that passes a simple test on its smoothings. The functions below give the test.
- **Handle reduction:** a step-by-step method that makes a braid word shorter. It does not change the braid.
- **Burau matrix:** a table of Laurent polynomials that a braid word gives.
- **Dehornoy order:** a way to say that one braid is smaller than another.
- **Crossing limit:** the largest number of crossings that a function accepts. It protects you from a very long run.

## Install

The module is in this repository only. It is not in CPAN. Build from a checkout:

```sh
git clone https://github.com/ricemath/ricemath-knots
cd ricemath-knots
perl -I perl/lib perl/examples/example.pl
```

For your own script, point Perl at the module folder of the checkout:

```sh
PERL5LIB="$PWD/perl/lib" perl your_script.pl
```

- **Perl version:** Perl 5.20 or later.
- **Dependencies:** Perl core modules only. The tests also need `Test2::V0`.
- **Platforms:** Any platform that runs Perl 5.20. The tests run on Linux.
- **Import line:** `use Math::RiceMath::Knots qw(writhe BraidWord braid_closure);` Nothing is exported by default. List the names that you need.

## Quick start

This script gets results. It builds the closure of a braid with three crossings (a trefoil knot), then prints its Jones polynomial, determinant, Fox colouring count and alternation. At the end it shows an error.

This script closes the two-strand braid word `[1,1,1]`, then calls polynomial,
Alexander, colouring and diagram operations. Its fixed output is taken from a
run of [perl/examples/example.pl](../perl/examples/example.pl).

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

This script shows an error alone. It asks for the linking number of loop 0 and loop 1, but the diagram has only one loop.

```perl
use strict;
use warnings;
use Math::RiceMath::Knots qw(BraidWord braid_closure linking_number);

my $word = BraidWord->new( 2, [ 1, 1, 1 ] );
my $pd   = braid_closure($word);
my $ok   = eval { linking_number( $pd, 0, 1 ); 1 };
my $error = $@;
if ( !$ok ) {
    die $error if !ref($error) || !$error->isa('Math::RiceMath::Knots::Error::InvalidInput');
    print 'kind: ', $error->kind, "\n";
    print 'name: ', $error->name, "\n";
    print 'reason: ', $error->reason, "\n";
    print 'message: ', $error->message, "\n";
}
```

```text
kind: InvalidInput
name: j
reason: must differ from i and be below component count
message: invalid input j: must differ from i and be below component count
```

## Functions

Each function has its own section. All arguments are positional. `pd` is a `PdCode` object. `a`, `b` are `BraidWord` objects. The table is the index.

| Function and arguments | Details | Use |
|---|---|---|
| `component_count(pd)` | [Details](#component_count) | Tells you how many separate loops the diagram has. |
| `writhe(pd)` | [Details](#writhe) | Tells you the sum of the signs of all crossings. |
| `linking_number(pd, i, j)` | [Details](#linking_number) | Tells you how many times two loops of a link wind around each other. |
| `seifert_circle_count(pd)` | [Details](#seifert_circle_count) | Tells you how many circles you get when you smooth every crossing along the direction of the string. |
| `braid_closure(b)` | [Details](#braid_closure) | Turns a braid into the diagram of its closed loop. |
| `exponent_sum(b)` | [Details](#exponent_sum) | Tells you the number of positive letters minus the number of negative letters of a braid word. |
| `handle_reduce(b)` | [Details](#handle_reduce) | Makes a braid word shorter without a change of the braid. |
| `is_trivial_braid(b)` | [Details](#is_trivial_braid) | Tells you if a braid does nothing, so that it is the same as no crossings at all. |
| `braids_equal(a, b)` | [Details](#braids_equal) | Tells you if two braid words give the same braid, even when they look different. |
| `sigma_compare(a, b)` | [Details](#sigma_compare) | Tells you which of two braids is smaller in the Dehornoy order. |
| `burau_matrix(b, out)` | [Details](#burau_matrix) | Gives you the Burau matrix of a braid: a table of polynomials that describes the braid. |
| `alexander_polynomial(pd)` | [Details](#alexander_polynomial) | Gives you the Alexander polynomial, a formula that is the same for the same knot. |
| `conway_polynomial(pd)` | [Details](#conway_polynomial) | Gives you the Conway polynomial, the same knot formula in another letter. |
| `knot_determinant(pd)` | [Details](#knot_determinant) | Gives you one whole number of a knot. |
| `arf_invariant(pd)` | [Details](#arf_invariant) | Tells you the Arf invariant of a knot: 0 or 1. |
| `kauffman_bracket(pd)` | [Details](#kauffman_bracket) | Gives you the Kauffman bracket, a raw formula that you make from the diagram. |
| `jones_polynomial(pd)` | [Details](#jones_polynomial) | Gives you the Jones polynomial, a well known knot formula. |
| `homfly_polynomial(pd)` | [Details](#homfly_polynomial) | Gives you the HOMFLY-PT polynomial, a formula with two letters. |
| `braid_index_lower_bound(pd)` | [Details](#braid_index_lower_bound) | Tells you the least number of strands that a braid needs to make this knot. |
| `is_alternating(pd)` | [Details](#is_alternating) | Tells you if the string goes over, under, over, under all along each loop. |
| `kink_count(pd)` | [Details](#kink_count) | Tells you how many small twists a diagram has. |
| `remove_kinks(pd)` | [Details](#remove_kinks) | Removes all small twists from a diagram. |
| `mirror(pd)` | [Details](#mirror) | Gives you the mirror image of a diagram. |
| `is_plus_adequate(pd)` | [Details](#is_plus_adequate) | Tells you if a diagram passes the plus adequacy test. |
| `is_minus_adequate(pd)` | [Details](#is_minus_adequate) | Tells you if a diagram passes the minus adequacy test. |
| `all_a_state_circles(pd)` | [Details](#all_a_state_circles) | Tells you how many circles you get when you smooth every crossing the A way. |
| `all_b_state_circles(pd)` | [Details](#all_b_state_circles) | Tells you how many circles you get when you smooth every crossing the B way. |
| `fox_coloring_count(pd, p)` | [Details](#fox_coloring_count) | Tells you how many ways you can colour the edges with numbers modulo a prime so that the colour rule holds at each crossing. |
| `fox_coloring_count_mod(pd, n)` | [Details](#fox_coloring_count_mod) | Tells you the same count for any modulus, not only a prime. |
| `is_fox_colorable(pd, n)` | [Details](#is_fox_colorable) | Tells you if a diagram has a colouring with at least two different colours modulo `n`. |
| `is_tricolorable(pd)` | [Details](#is_tricolorable) | Tells you if a diagram can be coloured with three colours and at least two different colours. |
| `BraidWord()` | [Objects](#input-and-result-objects) | Class name of braid words |
| `PdCode()` | [Objects](#input-and-result-objects) | Class name of PD codes |
| `Roles()` | [Objects](#input-and-result-objects) | Class name of crossing roles |
| `LaurentPoly()` | [Objects](#input-and-result-objects) | Class name of Laurent polynomials |
| `Poly2()` | [Objects](#input-and-result-objects) | Class name of polynomials in two variables |

### `component_count`

**In plain words:** Tells you how many separate loops the diagram has. You need it to know if you have a knot (one loop) or a link (more loops).

- **Call:**

```perl
my $result = component_count($pd);
```

Module: `Math::RiceMath::Knots`.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `pd` | `PdCode` object | none (dimensionless) | The diagram, as a PD code (a checked list of crossings). | 0 to 64 crossings |

- **Result:** integer. A whole number: the count of loops. The empty diagram gives 1 (the unknot).
- **Errors:** None. The function does not throw.

- **Example:**

```perl
use Math::RiceMath::Knots qw(BraidWord braid_closure component_count);
my $w = BraidWord->new( 2, [ 1, 1, 1 ] );
my $pd = braid_closure($w);
print component_count($pd), "\n";
```

```text
1
```

- **Method:** It follows each loop from edge to edge and counts the loops.

### `writhe`

**In plain words:** Tells you the sum of the signs of all crossings. It shows how much the diagram twists. You need it to turn a bracket into a Jones polynomial.

- **Call:**

```perl
my $result = writhe($pd);
```

Module: `Math::RiceMath::Knots`.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `pd` | `PdCode` object | none (dimensionless) | The diagram, as a PD code (a checked list of crossings). | 0 to 64 crossings |

- **Result:** integer. A whole number (positive, zero or negative).
- **Errors:** None. The function does not throw.

- **Example:**

```perl
use Math::RiceMath::Knots qw(BraidWord braid_closure writhe);
my $w = BraidWord->new( 2, [ 1, 1, 1 ] );
my $pd = braid_closure($w);
print writhe($pd), "\n";
```

```text
3
```

- **Method:** It adds the sign of each crossing.

### `linking_number`

**In plain words:** Tells you how many times two loops of a link wind around each other. You need it when a link has two or more loops.

- **Call:**

```perl
my $result = linking_number($pd, $i, $j);
```

Module: `Math::RiceMath::Knots`.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `pd` | `PdCode` object | none (dimensionless) | The diagram, as a PD code (a checked list of crossings). | 0 to 64 crossings |
| `i` | integer | none (dimensionless) | Number of the first loop. | 0 up to the loop count minus 1; not equal to `j` |
| `j` | integer | none (dimensionless) | Number of the second loop. | 0 up to the loop count minus 1; not equal to `i` |

- **Result:** integer. A whole number: half the sum of the signs of the crossings between the two loops.
- **Errors:** The function throws an error object. Catch it with `eval`, as the Errors section shows.
  - `Math::RiceMath::Knots::Error::InvalidInput`. Cause: `i` or `j` is not below the loop count, or `j` equals `i`. Correct: Give two different loop numbers, counted from 0, below the loop count.

- **Example:**

```perl
use Math::RiceMath::Knots qw(BraidWord braid_closure linking_number);
my $w = BraidWord->new( 2, [ 1, 1 ] );
my $pd = braid_closure($w);
print linking_number( $pd, 0, 1 ), "\n";
```

```text
1
```

- **Method:** It adds the signs of the crossings that join loop `i` and loop `j`, and halves the sum.

### `seifert_circle_count`

**In plain words:** Tells you how many circles you get when you smooth every crossing along the direction of the string. You need it for questions about the genus and the braid index.

- **Call:**

```perl
my $result = seifert_circle_count($pd);
```

Module: `Math::RiceMath::Knots`.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `pd` | `PdCode` object | none (dimensionless) | The diagram, as a PD code (a checked list of crossings). | 0 to 64 crossings |

- **Result:** integer. A whole number: the count of circles. The empty diagram gives 1.
- **Errors:** None. The function does not throw.

- **Example:**

```perl
use Math::RiceMath::Knots qw(BraidWord braid_closure seifert_circle_count);
my $w = BraidWord->new( 2, [ 1, 1, 1 ] );
my $pd = braid_closure($w);
print seifert_circle_count($pd), "\n";
```

```text
2
```

- **Method:** It joins the edges that meet at each smoothed crossing and counts the groups.

### `braid_closure`

**In plain words:** Turns a braid into the diagram of its closed loop. You need it when you have a braid and want a knot invariant.

- **Call:**

```perl
my $result = braid_closure($b);
```

Module: `Math::RiceMath::Knots`.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `b` | `BraidWord` object | none (dimensionless) | The braid word. | 2 to 16 strands, 0 to 64 letters; each strand must take part in a letter |

- **Result:** `PdCode` object. A PD code of the closure.
- **Errors:** The function throws an error object. Catch it with `eval`, as the Errors section shows.
  - `Math::RiceMath::Knots::Error::InvalidInput`. Cause: A strand takes part in no letter. Correct: Use a braid word in which each strand has a letter next to it.

- **Example:**

```perl
use Math::RiceMath::Knots qw(BraidWord braid_closure);
my $w = BraidWord->new( 2, [ 1, 1, 1 ] );
my $pd = braid_closure($w);
printf "%d %d\n", $pd->crossing_count, $pd->component_count;
```

```text
3 1
```

- **Method:** It joins the top of each strand to its bottom and numbers the edges.

### `exponent_sum`

**In plain words:** Tells you the number of positive letters minus the number of negative letters of a braid word. You need it as a quick check of a braid.

- **Call:**

```perl
my $result = exponent_sum($b);
```

Module: `Math::RiceMath::Knots`.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `b` | `BraidWord` object | none (dimensionless) | The braid word. | 2 to 16 strands, 0 to 64 letters |

- **Result:** integer. A whole number from -64 to 64.
- **Errors:** None. The function does not throw.

- **Example:**

```perl
use Math::RiceMath::Knots qw(BraidWord exponent_sum);
my $w = BraidWord->new( 3, [ 1, -2, 1 ] );
print exponent_sum($w), "\n";
```

```text
1
```

- **Method:** It counts the letters by sign.

### `handle_reduce`

**In plain words:** Makes a braid word shorter without a change of the braid. You need it when you want a simpler word.

- **Call:**

```perl
my $result = handle_reduce($b);
```

Module: `Math::RiceMath::Knots`.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `b` | `BraidWord` object | none (dimensionless) | The braid word. | 2 to 16 strands, 0 to 64 letters |

- **Result:** `BraidWord` object. A new braid word with the same number of strands.
- **Errors:** The function throws an error object. Catch it with `eval`, as the Errors section shows.
  - `Math::RiceMath::Knots::Error::NoValue`. Cause: The work needs more than 4096 letters, or the result has more than 64 letters. Correct: Use a shorter braid word.

- **Example:**

```perl
use Math::RiceMath::Knots qw(BraidWord handle_reduce);
my $w = BraidWord->new( 2, [ 1, -1, 1 ] );
my $r = handle_reduce($w);
print join( q{,}, @{ $r->letters } ), "\n";
```

```text
1
```

- **Method:** It uses Dehornoy handle reduction: it removes handles one at a time.

### `is_trivial_braid`

**In plain words:** Tells you if a braid does nothing, so that it is the same as no crossings at all. You need it to test a long word.

- **Call:**

```perl
my $result = is_trivial_braid($b);
```

Module: `Math::RiceMath::Knots`.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `b` | `BraidWord` object | none (dimensionless) | The braid word. | 2 to 16 strands, 0 to 64 letters |

- **Result:** Perl truth value. `true` when the braid is the identity, `false` when it is not.
- **Errors:** The function throws an error object. Catch it with `eval`, as the Errors section shows.
  - `Math::RiceMath::Knots::Error::NoValue`. Cause: The work needs more than 4096 letters. Correct: Use a shorter braid word.

- **Example:**

```perl
use Math::RiceMath::Knots qw(BraidWord is_trivial_braid);
my $w = BraidWord->new( 2, [ 1, -1 ] );
print is_trivial_braid($w) ? "yes" : "no", "\n";
```

```text
yes
```

- **Method:** It reduces the word by handle reduction and tests whether no letters stay.

### `braids_equal`

**In plain words:** Tells you if two braid words give the same braid, even when they look different. You need it to compare two words.

- **Call:**

```perl
my $result = braids_equal($a, $b);
```

Module: `Math::RiceMath::Knots`.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `a` | `BraidWord` object | none (dimensionless) | The first braid word. | 2 to 16 strands, 0 to 64 letters |
| `b` | `BraidWord` object | none (dimensionless) | The second braid word. | same strand count as `a` |

- **Result:** Perl truth value. `true` when both words give the same braid.
- **Errors:** The function throws an error object. Catch it with `eval`, as the Errors section shows.
  - `Math::RiceMath::Knots::Error::InvalidInput`. Cause: The two words have different strand counts. Correct: Give two words with the same strand count.
  - `Math::RiceMath::Knots::Error::NoValue`. Cause: The work needs more than 4096 letters. Correct: Use a shorter braid word.

- **Example:**

```perl
use Math::RiceMath::Knots qw(BraidWord braids_equal);
my $w = BraidWord->new( 2, [ 1, 1, -1 ] );
my $v = BraidWord->new( 2, [ 1 ] );
print braids_equal( $w, $v ) ? "yes" : "no", "\n";
```

```text
yes
```

- **Method:** It reduces the word of `a` inverse followed by `b`, and tests whether the result is the identity.

### `sigma_compare`

**In plain words:** Tells you which of two braids is smaller in the Dehornoy order. You need it to sort braids.

- **Call:**

```perl
my $result = sigma_compare($a, $b);
```

Module: `Math::RiceMath::Knots`.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `a` | `BraidWord` object | none (dimensionless) | The first braid word. | 2 to 16 strands, 0 to 64 letters |
| `b` | `BraidWord` object | none (dimensionless) | The second braid word. | same strand count as `a` |

- **Result:** integer: -1, 0 or 1. `Less`, `Equal` or `Greater`.
- **Errors:** The function throws an error object. Catch it with `eval`, as the Errors section shows.
  - `Math::RiceMath::Knots::Error::InvalidInput`. Cause: The two words have different strand counts. Correct: Give two words with the same strand count.
  - `Math::RiceMath::Knots::Error::NoValue`. Cause: The work needs more than 4096 letters. Correct: Use a shorter braid word.

- **Example:**

```perl
use Math::RiceMath::Knots qw(BraidWord sigma_compare);
my $w = BraidWord->new( 2, [ 1 ] );
my $v = BraidWord->new( 2, [ 1, 1 ] );
print sigma_compare( $w, $v ), "\n";
```

```text
-1
```

- **Method:** It reduces `a` inverse followed by `b` and reads the sign of the first letter of the result.

### `burau_matrix`

**In plain words:** Gives you the Burau matrix of a braid: a table of polynomials that describes the braid. You need it for algebra work on braids.

- **Call:**

```perl
my @out = (undef) x 4;
my $count = burau_matrix( $b, \@out );
```

Module: `Math::RiceMath::Knots`.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `b` | `BraidWord` object | none (dimensionless) | The braid word. | 2 to 16 strands, 0 to 64 letters |
| `out` | array reference | none (dimensionless) | The table that the function fills, row by row. | at least strands times strands entries |

- **Result:** integer. The count of entries written. The table goes in `out`, row by row.
- **Errors:** The function throws an error object. Catch it with `eval`, as the Errors section shows.
  - `Math::RiceMath::Knots::Error::InvalidInput`. Cause: `out` has fewer than strands times strands entries. Correct: Give a longer `out`.
  - `Math::RiceMath::Knots::Error::NoValue`. Cause: A coefficient or a polynomial is too large for its type. Correct: Use a shorter braid word. `out` can be partly written.

- **Example:**

```perl
use Math::RiceMath::Knots qw(BraidWord burau_matrix);
my $w = BraidWord->new( 2, [ 1 ] );
my @out = (undef) x 4;
my $count = burau_matrix( $w, \@out );
print "$count\n";
for my $p (@out) {
    printf "%d %s\n", $p->low_exponent // 0, join q{,}, @{ $p->coefficients };
}
```

```text
4
0 1,-1
1 1
0 1
0 
```

- **Method:** It multiplies one small matrix for each letter.

### `alexander_polynomial`

**In plain words:** Gives you the Alexander polynomial, a formula that is the same for the same knot. You need it to tell two knots apart.

- **Call:**

```perl
my $result = alexander_polynomial($pd);
```

Module: `Math::RiceMath::Knots`.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `pd` | `PdCode` object | none (dimensionless) | The diagram, as a PD code (a checked list of crossings). | 0 to 20 crossings; one loop only |

- **Result:** `LaurentPoly` object. A Laurent polynomial in `t`. The unknot gives 1.
- **Errors:** The function throws an error object. Catch it with `eval`, as the Errors section shows.
  - `Math::RiceMath::Knots::Error::InvalidInput`. Cause: The diagram is a link (more than one loop). Correct: Give a diagram of a knot, with one loop.
  - `Math::RiceMath::Knots::Error::InvalidInput`. Cause: The diagram has more than 20 crossings. Correct: Give a diagram with at most 20 crossings.
  - `Math::RiceMath::Knots::Error::NoValue`. Cause: A number is too large for its type. Correct: Use a smaller diagram.

- **Example:**

```perl
use Math::RiceMath::Knots qw(BraidWord alexander_polynomial braid_closure);
my $w = BraidWord->new( 2, [ 1, 1, 1 ] );
my $pd = braid_closure($w);
my $p = alexander_polynomial($pd);
printf "low=%d coeffs=%s\n", $p->low_exponent, join q{,}, @{ $p->coefficients };
```

```text
low=-1 coeffs=1,-1,1
```

- **Method:** It builds the Alexander matrix, removes one row and one column, and takes the determinant exactly.

### `conway_polynomial`

**In plain words:** Gives you the Conway polynomial, the same knot formula in another letter. You need it when you want small whole numbers in front of the powers of `z`.

- **Call:**

```perl
my $result = conway_polynomial($pd);
```

Module: `Math::RiceMath::Knots`.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `pd` | `PdCode` object | none (dimensionless) | The diagram, as a PD code (a checked list of crossings). | 0 to 20 crossings; one loop only |

- **Result:** `LaurentPoly` object. A polynomial in `z`. The unknot gives 1.
- **Errors:** The function throws an error object. Catch it with `eval`, as the Errors section shows.
  - `Math::RiceMath::Knots::Error::InvalidInput`. Cause: The diagram is a link (more than one loop). Correct: Give a diagram of a knot, with one loop.
  - `Math::RiceMath::Knots::Error::InvalidInput`. Cause: The diagram has more than 20 crossings. Correct: Give a diagram with at most 20 crossings.
  - `Math::RiceMath::Knots::Error::NoValue`. Cause: A number is too large for its type, or the result has too many terms. Correct: Use a smaller diagram. The exact result cannot be stored.

- **Example:**

```perl
use Math::RiceMath::Knots qw(BraidWord braid_closure conway_polynomial);
my $w = BraidWord->new( 2, [ 1, 1, 1 ] );
my $pd = braid_closure($w);
my $p = conway_polynomial($pd);
printf "low=%d coeffs=%s\n", $p->low_exponent, join q{,}, @{ $p->coefficients };
```

```text
low=0 coeffs=1,0,1
```

- **Method:** It computes the Alexander polynomial and writes it in `z`.

### `knot_determinant`

**In plain words:** Gives you one whole number of a knot. You need it as a quick test: different numbers mean different knots.

- **Call:**

```perl
my $result = knot_determinant($pd);
```

Module: `Math::RiceMath::Knots`.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `pd` | `PdCode` object | none (dimensionless) | The diagram, as a PD code (a checked list of crossings). | 0 to 20 crossings; one loop only |

- **Result:** string of decimal digits. A whole number. The unknot gives 1.
- **Errors:** The function throws an error object. Catch it with `eval`, as the Errors section shows.
  - `Math::RiceMath::Knots::Error::InvalidInput`. Cause: The diagram is a link (more than one loop). Correct: Give a diagram of a knot, with one loop.
  - `Math::RiceMath::Knots::Error::InvalidInput`. Cause: The diagram has more than 20 crossings. Correct: Give a diagram with at most 20 crossings.
  - `Math::RiceMath::Knots::Error::NoValue`. Cause: A number is too large for its type. Correct: Use a smaller diagram.

- **Example:**

```perl
use Math::RiceMath::Knots qw(BraidWord braid_closure knot_determinant);
my $w = BraidWord->new( 2, [ 1, 1, 1 ] );
my $pd = braid_closure($w);
print knot_determinant($pd), "\n";
```

```text
3
```

- **Method:** It takes the absolute value of the Alexander polynomial at -1.

### `arf_invariant`

**In plain words:** Tells you the Arf invariant of a knot: 0 or 1. You need it to tell apart some knots that other numbers do not separate.

- **Call:**

```perl
my $result = arf_invariant($pd);
```

Module: `Math::RiceMath::Knots`.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `pd` | `PdCode` object | none (dimensionless) | The diagram, as a PD code (a checked list of crossings). | 0 to 20 crossings; one loop only |

- **Result:** integer: 0 or 1. 0 or 1.
- **Errors:** The function throws an error object. Catch it with `eval`, as the Errors section shows.
  - `Math::RiceMath::Knots::Error::InvalidInput`. Cause: The diagram is a link (more than one loop). Correct: Give a diagram of a knot, with one loop.
  - `Math::RiceMath::Knots::Error::InvalidInput`. Cause: The diagram has more than 20 crossings. Correct: Give a diagram with at most 20 crossings.
  - `Math::RiceMath::Knots::Error::NoValue`. Cause: A number is too large for its type. Correct: Use a smaller diagram.

- **Example:**

```perl
use Math::RiceMath::Knots qw(BraidWord arf_invariant braid_closure);
my $w = BraidWord->new( 2, [ 1, 1, 1 ] );
my $pd = braid_closure($w);
print arf_invariant($pd), "\n";
```

```text
1
```

- **Method:** It reads the coefficient of `z` squared in the Conway polynomial, modulo 2.

### `kauffman_bracket`

**In plain words:** Gives you the Kauffman bracket, a raw formula that you make from the diagram. You need it as the first step of the Jones polynomial.

- **Call:**

```perl
my $result = kauffman_bracket($pd);
```

Module: `Math::RiceMath::Knots`.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `pd` | `PdCode` object | none (dimensionless) | The diagram, as a PD code (a checked list of crossings). | 0 to 24 crossings; a link is allowed |

- **Result:** `LaurentPoly` object. A Laurent polynomial in `A`. The unknot gives 1.
- **Errors:** The function throws an error object. Catch it with `eval`, as the Errors section shows.
  - `Math::RiceMath::Knots::Error::InvalidInput`. Cause: The diagram has more than 24 crossings. Correct: Give a diagram with at most 24 crossings.
  - `Math::RiceMath::Knots::Error::NoValue`. Cause: A number is too large for its type, or the result has too many terms. Correct: Use a smaller diagram. The exact result cannot be stored.

- **Example:**

```perl
use Math::RiceMath::Knots qw(BraidWord braid_closure kauffman_bracket);
my $w = BraidWord->new( 2, [ 1, 1, 1 ] );
my $pd = braid_closure($w);
my $p = kauffman_bracket($pd);
printf "low=%d coeffs=%s\n", $p->low_exponent, join q{,}, @{ $p->coefficients };
```

```text
low=-7 coeffs=1,0,0,0,-1,0,0,0,0,0,0,0,-1
```

- **Method:** It sums over all smoothings of all crossings. That is 2 to the power of the crossing count states.

### `jones_polynomial`

**In plain words:** Gives you the Jones polynomial, a well known knot formula. You need it to tell a knot from its mirror image, and to tell many knots apart.

- **Call:**

```perl
my $result = jones_polynomial($pd);
```

Module: `Math::RiceMath::Knots`.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `pd` | `PdCode` object | none (dimensionless) | The diagram, as a PD code (a checked list of crossings). | 0 to 24 crossings; a link is allowed |

- **Result:** `LaurentPoly` object. A Laurent polynomial in `s`, where `s` squared is `t`. For a knot all powers are even.
- **Errors:** The function throws an error object. Catch it with `eval`, as the Errors section shows.
  - `Math::RiceMath::Knots::Error::InvalidInput`. Cause: The diagram has more than 24 crossings. Correct: Give a diagram with at most 24 crossings.
  - `Math::RiceMath::Knots::Error::NoValue`. Cause: A number is too large for its type, or the result has too many terms. Correct: Use a smaller diagram. The exact result cannot be stored.

- **Example:**

```perl
use Math::RiceMath::Knots qw(BraidWord braid_closure jones_polynomial);
my $w = BraidWord->new( 2, [ 1, 1, 1 ] );
my $pd = braid_closure($w);
my $p = jones_polynomial($pd);
printf "low=%d coeffs=%s\n", $p->low_exponent, join q{,}, @{ $p->coefficients };
```

```text
low=2 coeffs=1,0,0,0,1,0,-1
```

- **Method:** It computes the bracket and multiplies it by a factor that uses the writhe.

### `homfly_polynomial`

**In plain words:** Gives you the HOMFLY-PT polynomial, a formula with two letters. It holds more than the Jones and Alexander formulas. You need it for a fine test of two knots.

- **Call:**

```perl
my $result = homfly_polynomial($pd);
```

Module: `Math::RiceMath::Knots`.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `pd` | `PdCode` object | none (dimensionless) | The diagram, as a PD code (a checked list of crossings). | 0 to 20 crossings; a link is allowed |

- **Result:** `Poly2` object. A polynomial in `v` and `z` with exact whole coefficients. The powers of `v` run from -32 to 31, and the powers of `z` from -12 to 19.
- **Errors:** The function throws an error object. Catch it with `eval`, as the Errors section shows.
  - `Math::RiceMath::Knots::Error::InvalidInput`. Cause: The diagram has more than 20 crossings. Correct: Give a diagram with at most 20 crossings.
  - `Math::RiceMath::Knots::Error::NoValue`. Cause: A coefficient is too large, or a power is outside the range of `v` (-32 to 31) or `z` (-12 to 19). Correct: Use a smaller diagram.

- **Example:**

```perl
use Math::RiceMath::Knots qw(BraidWord braid_closure homfly_polynomial);
my $w = BraidWord->new( 2, [ 1, 1, 1 ] );
my $pd = braid_closure($w);
my $p = homfly_polynomial($pd);
print join( q{,}, @{ $p->v_range } ), "\n";
print join( q{,}, @{ $p->z_range } ), "\n";
print $p->coefficient( 2, 0 ), q{ }, $p->coefficient( 4, 0 ), "\n";
```

```text
2,4
0,2
2 -1
```

- **Method:** It uses the skein rule: it changes a crossing and smooths it, step by step.

### `braid_index_lower_bound`

**In plain words:** Tells you the least number of strands that a braid needs to make this knot. The true number is this number or more. You need it to judge how complex a knot is.

- **Call:**

```perl
my $result = braid_index_lower_bound($pd);
```

Module: `Math::RiceMath::Knots`.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `pd` | `PdCode` object | none (dimensionless) | The diagram, as a PD code (a checked list of crossings). | 0 to 20 crossings |

- **Result:** integer. A whole number, at least 1. The unknot gives 1.
- **Errors:** The function throws an error object. Catch it with `eval`, as the Errors section shows.
  - `Math::RiceMath::Knots::Error::InvalidInput`. Cause: The diagram has more than 20 crossings. Correct: Give a diagram with at most 20 crossings.
  - `Math::RiceMath::Knots::Error::NoValue`. Cause: The HOMFLY-PT polynomial does not fit its type. Correct: Use a smaller diagram.

- **Example:**

```perl
use Math::RiceMath::Knots qw(BraidWord braid_closure braid_index_lower_bound);
my $w = BraidWord->new( 2, [ 1, 1, 1 ] );
my $pd = braid_closure($w);
print braid_index_lower_bound($pd), "\n";
```

```text
2
```

- **Method:** It takes the width of the `v` powers of the HOMFLY-PT polynomial, halves it and adds 1.

### `is_alternating`

**In plain words:** Tells you if the string goes over, under, over, under all along each loop. You need it because alternating knots have simpler rules.

- **Call:**

```perl
my $result = is_alternating($pd);
```

Module: `Math::RiceMath::Knots`.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `pd` | `PdCode` object | none (dimensionless) | The diagram, as a PD code (a checked list of crossings). | 0 to 64 crossings |

- **Result:** Perl truth value. `true` or `false`. The empty diagram gives `true`.
- **Errors:** None. The function does not throw.

- **Example:**

```perl
use Math::RiceMath::Knots qw(BraidWord braid_closure is_alternating);
my $w = BraidWord->new( 2, [ 1, 1, 1 ] );
my $pd = braid_closure($w);
print is_alternating($pd) ? "yes" : "no", "\n";
```

```text
yes
```

- **Method:** It follows each loop and checks that each crossing swaps over and under.

### `kink_count`

**In plain words:** Tells you how many small twists a diagram has. You need it to see if you can make the diagram simpler.

- **Call:**

```perl
my $result = kink_count($pd);
```

Module: `Math::RiceMath::Knots`.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `pd` | `PdCode` object | none (dimensionless) | The diagram, as a PD code (a checked list of crossings). | 0 to 64 crossings |

- **Result:** integer. A whole number.
- **Errors:** None. The function does not throw.

- **Example:**

```perl
use Math::RiceMath::Knots qw(BraidWord braid_closure kink_count);
my $w = BraidWord->new( 2, [ 1 ] );
my $pd = braid_closure($w);
print kink_count($pd), "\n";
```

```text
1
```

- **Method:** It looks for a crossing whose two edges join each other.

### `remove_kinks`

**In plain words:** Removes all small twists from a diagram. You need it as a first step, because a diagram with fewer crossings runs faster in the other functions.

- **Call:**

```perl
my ( $pd2, $extra_circles ) = remove_kinks($pd);
```

Module: `Math::RiceMath::Knots`.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `pd` | `PdCode` object | none (dimensionless) | The diagram, as a PD code (a checked list of crossings). | 0 to 64 crossings |

- **Result:** list of a `PdCode` object and an integer. A pair: the new diagram and the count of kinks that it removed.
- **Errors:** The function throws an error object. Catch it with `eval`, as the Errors section shows.
  - An error object. Cause: A smoothing in the work does not give a valid diagram. Correct: Check the diagram. Read the error text to find the cause.

- **Example:**

```perl
use Math::RiceMath::Knots qw(BraidWord braid_closure remove_kinks);
my $w = BraidWord->new( 2, [ 1 ] );
my $pd = braid_closure($w);
my ( $r, $circles ) = remove_kinks($pd);
printf "%d %d\n", $r->crossing_count, $circles;
```

```text
0 0
```

- **Method:** It smooths the crossing of each kink, one at a time, until none is left.

### `mirror`

**In plain words:** Gives you the mirror image of a diagram. You need it to test if a knot is the same as its mirror image.

- **Call:**

```perl
my $result = mirror($pd);
```

Module: `Math::RiceMath::Knots`.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `pd` | `PdCode` object | none (dimensionless) | The diagram, as a PD code (a checked list of crossings). | 0 to 64 crossings |

- **Result:** `PdCode` object. A new PD code with each crossing changed from over to under. The labels stay.
- **Errors:** None. The function does not throw.

- **Example:**

```perl
use Math::RiceMath::Knots qw(BraidWord braid_closure mirror writhe);
my $w = BraidWord->new( 2, [ 1, 1, 1 ] );
my $pd = braid_closure($w);
my $m = mirror($pd);
printf "%d %d\n", writhe($pd), writhe($m);
```

```text
3 -3
```

- **Method:** It swaps the over and under strand at each crossing.

### `is_plus_adequate`

**In plain words:** Tells you if a diagram passes the plus adequacy test. A diagram that passes it shows its crossing count in the Jones polynomial. You need it to know how good a diagram is.

- **Call:**

```perl
my $result = is_plus_adequate($pd);
```

Module: `Math::RiceMath::Knots`.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `pd` | `PdCode` object | none (dimensionless) | The diagram, as a PD code (a checked list of crossings). | 0 to 64 crossings |

- **Result:** Perl truth value. `true` or `false`.
- **Errors:** None. The function does not throw.

- **Example:**

```perl
use Math::RiceMath::Knots qw(BraidWord braid_closure is_plus_adequate);
my $w = BraidWord->new( 2, [ 1, 1, 1 ] );
my $pd = braid_closure($w);
print is_plus_adequate($pd) ? "yes" : "no", "\n";
```

```text
yes
```

- **Method:** It smooths each crossing the A way, and tests that the two arcs at each crossing lie on different circles.

### `is_minus_adequate`

**In plain words:** Tells you if a diagram passes the minus adequacy test. It is the same test with the other smoothing. You need it together with `is_plus_adequate`.

- **Call:**

```perl
my $result = is_minus_adequate($pd);
```

Module: `Math::RiceMath::Knots`.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `pd` | `PdCode` object | none (dimensionless) | The diagram, as a PD code (a checked list of crossings). | 0 to 64 crossings |

- **Result:** Perl truth value. `true` or `false`.
- **Errors:** None. The function does not throw.

- **Example:**

```perl
use Math::RiceMath::Knots qw(BraidWord braid_closure is_minus_adequate);
my $w = BraidWord->new( 2, [ 1, 1, 1 ] );
my $pd = braid_closure($w);
print is_minus_adequate($pd) ? "yes" : "no", "\n";
```

```text
yes
```

- **Method:** It smooths each crossing the B way, and tests that the two arcs at each crossing lie on different circles.

### `all_a_state_circles`

**In plain words:** Tells you how many circles you get when you smooth every crossing the A way. You need it for the adequacy tests and for the width of the bracket.

- **Call:**

```perl
my $result = all_a_state_circles($pd);
```

Module: `Math::RiceMath::Knots`.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `pd` | `PdCode` object | none (dimensionless) | The diagram, as a PD code (a checked list of crossings). | 0 to 64 crossings |

- **Result:** integer. A whole number. The empty diagram gives 1.
- **Errors:** None. The function does not throw.

- **Example:**

```perl
use Math::RiceMath::Knots qw(BraidWord all_a_state_circles braid_closure);
my $w = BraidWord->new( 2, [ 1, 1, 1 ] );
my $pd = braid_closure($w);
print all_a_state_circles($pd), "\n";
```

```text
2
```

- **Method:** It joins the edges of each smoothing and counts the groups.

### `all_b_state_circles`

**In plain words:** Tells you how many circles you get when you smooth every crossing the B way. You need it together with `all_a_state_circles`.

- **Call:**

```perl
my $result = all_b_state_circles($pd);
```

Module: `Math::RiceMath::Knots`.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `pd` | `PdCode` object | none (dimensionless) | The diagram, as a PD code (a checked list of crossings). | 0 to 64 crossings |

- **Result:** integer. A whole number. The empty diagram gives 1.
- **Errors:** None. The function does not throw.

- **Example:**

```perl
use Math::RiceMath::Knots qw(BraidWord all_b_state_circles braid_closure);
my $w = BraidWord->new( 2, [ 1, 1, 1 ] );
my $pd = braid_closure($w);
print all_b_state_circles($pd), "\n";
```

```text
3
```

- **Method:** It joins the edges of each smoothing and counts the groups.

### `fox_coloring_count`

**In plain words:** Tells you how many ways you can colour the edges with numbers modulo a prime so that the colour rule holds at each crossing. You need it to tell knots apart.

- **Call:**

```perl
my $result = fox_coloring_count($pd, $p);
```

Module: `Math::RiceMath::Knots`.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `pd` | `PdCode` object | none (dimensionless) | The diagram, as a PD code (a checked list of crossings). | 0 to 64 crossings |
| `p` | integer | none (dimensionless) | The number of colours. | a prime from 2 to 65535 |

- **Result:** integer, or `Math::BigInt` above 2^31. A whole number. It includes the colourings that use one colour only. The unknot gives `p`.
- **Errors:** The function throws an error object. Catch it with `eval`, as the Errors section shows.
  - `Math::RiceMath::Knots::Error::InvalidInput`. Cause: `p` is not a prime below 65536. Correct: Give a prime from 2 to 65535.
  - `Math::RiceMath::Knots::Error::NoValue`. Cause: The count does not fit 128 bits. Correct: Use a smaller diagram.

- **Example:**

```perl
use Math::RiceMath::Knots qw(BraidWord braid_closure fox_coloring_count);
my $w = BraidWord->new( 2, [ 1, 1, 1 ] );
my $pd = braid_closure($w);
print fox_coloring_count( $pd, 3 ), "\n";
```

```text
9
```

- **Method:** It solves the colour rule as a set of linear equations modulo `p`.

### `fox_coloring_count_mod`

**In plain words:** Tells you the same count for any modulus, not only a prime. You need it when you work modulo 4, 6 or 9.

- **Call:**

```perl
my $result = fox_coloring_count_mod($pd, $n);
```

Module: `Math::RiceMath::Knots`.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `pd` | `PdCode` object | none (dimensionless) | The diagram, as a PD code (a checked list of crossings). | 0 to 64 crossings |
| `n` | integer | none (dimensionless) | The number of colours. | a whole number from 2 to 65535 |

- **Result:** integer, or `Math::BigInt` above 2^31. A whole number. It includes the colourings that use one colour only. The unknot gives `n`.
- **Errors:** The function throws an error object. Catch it with `eval`, as the Errors section shows.
  - `Math::RiceMath::Knots::Error::InvalidInput`. Cause: `n` is outside the range 2 to 65535. Correct: Give `n` from 2 to 65535.
  - `Math::RiceMath::Knots::Error::NoValue`. Cause: The count does not fit 128 bits. Correct: Use a smaller diagram.

- **Example:**

```perl
use Math::RiceMath::Knots qw(BraidWord braid_closure fox_coloring_count_mod);
my $w = BraidWord->new( 2, [ 1, 1, 1 ] );
my $pd = braid_closure($w);
print fox_coloring_count_mod( $pd, 6 ), "\n";
```

```text
18
```

- **Method:** It reduces the equations for each prime power of `n` and combines the results.

### `is_fox_colorable`

**In plain words:** Tells you if a diagram has a colouring with at least two different colours modulo `n`. You need it for a quick yes or no.

- **Call:**

```perl
my $result = is_fox_colorable($pd, $n);
```

Module: `Math::RiceMath::Knots`.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `pd` | `PdCode` object | none (dimensionless) | The diagram, as a PD code (a checked list of crossings). | 0 to 64 crossings |
| `n` | integer | none (dimensionless) | The number of colours. | a whole number from 2 to 65535 |

- **Result:** Perl truth value. `true` or `false`.
- **Errors:** The function throws an error object. Catch it with `eval`, as the Errors section shows.
  - `Math::RiceMath::Knots::Error::InvalidInput`. Cause: `n` is outside the range 2 to 65535. Correct: Give `n` from 2 to 65535.

- **Example:**

```perl
use Math::RiceMath::Knots qw(BraidWord braid_closure is_fox_colorable);
my $w = BraidWord->new( 2, [ 1, 1, 1 ] );
my $pd = braid_closure($w);
print is_fox_colorable( $pd, 5 ) ? "yes" : "no", "\n";
```

```text
no
```

- **Method:** It compares the number of colourings with the number of one-colour ones.

### `is_tricolorable`

**In plain words:** Tells you if a diagram can be coloured with three colours and at least two different colours. You need it to prove that a knot is not the unknot.

- **Call:**

```perl
my $result = is_tricolorable($pd);
```

Module: `Math::RiceMath::Knots`.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `pd` | `PdCode` object | none (dimensionless) | The diagram, as a PD code (a checked list of crossings). | 0 to 64 crossings |

- **Result:** Perl truth value. `true` or `false`.
- **Errors:** None. The function does not throw.

- **Example:**

```perl
use Math::RiceMath::Knots qw(BraidWord braid_closure is_tricolorable);
my $w = BraidWord->new( 2, [ 1, 1, 1 ] );
my $pd = braid_closure($w);
print is_tricolorable($pd) ? "yes" : "no", "\n";
```

```text
yes
```

- **Method:** It checks for a colouring modulo 3 that is not constant.

## Input and result objects

`BraidWord->new(strands, letters)` checks 2 through 16 strands, at most 64
letters, and signed generators with `1 <= abs(letter) < strands`. The letters
argument is an array reference and defaults to empty. Methods are `strands`,
`letters` (array reference), `len`, `is_empty` and `inverse` (a new word).
An empty word is valid but cannot be closed by `braid_closure`.

`PdCode->new(crossings)` takes an array reference of four-label array references.
It checks at most 64 crossings, labels 1 through 2n each appearing twice,
planarity and orientation. Labels grow consecutively along each component.
Each crossing `[a,b,c,d]` lists edges counterclockwise from incoming under edge
`a`; `c` is outgoing under. `PdCode->unknot` represents one crossing-free circle.
Links containing additional crossing-free components cannot be represented.
`Roles->new(under_in => ..., under_out => ..., over_in => ..., over_out => ...,
positive => ...)` supplies explicit crossing roles to
`PdCode->from_oriented(roles_arrayref)`, which relabels them and checks the diagram.
Roles methods `tuple` and `switched` return the PD tuple and switched roles.

PdCode accessors include `crossings` (array reference), `crossing_count`,
`edge_count`, `component_count`, `component_of(edge)`, `next_edge(edge)`,
`roles(crossing)` and `sign(crossing)`. The last four return undef for an invalid
index. `switched(crossing)` returns a new diagram; `smoothed(crossing)` returns
`(diagram, extra_circles)` in list context. Treat stored input arrays and objects
as read-only so that constructor checks remain valid.

`LaurentPoly->new(low, coefficients_arrayref)` trims leading and trailing zeros.
The stored span is at most 128 coefficients with signed 32-bit exponents and
signed 64-bit coefficients. `low_exponent` and `high_exponent` return undef for
zero. `coefficients` returns an array reference; `coefficient(exponent)` gives
zero for absent terms. Other constructors are `zero`, `one`,
`monomial(coefficient, exponent)` and `from_coefficients(low, coefficients)`.
Methods `checked_add(other)`, `checked_sub(other)`, `checked_mul(other)`,
`checked_scale(c)` and `shifted(k)` return new polynomials. `is_zero` tests zero.
`evaluate(t)` uses checked signed 128-bit arithmetic; negative powers require
`t` equal to 1 or -1.

`Poly2->new` and `Poly2->zero` construct zero; `Poly2->one` constructs one.
The exponent windows are v in -32 through 31 and z in -12 through 19.
`add_term(coefficient, v_exp, z_exp)` mutates the receiver;
`coefficient(v_exp, z_exp)` reads a coefficient. `checked_add(other)` returns
a new polynomial. `is_zero` tests zero, and `v_range` and `z_range` return
inclusive two-element array references, or undef for zero.

The bracket and HOMFLY-PT polynomial of the unknot are 1. Jones uses
s = t^(1/2); HOMFLY-PT uses `v^-1 P(L+) - v P(L-) = z P(L0)`.
Crossing limits bound inputs, not runtime: state sums and skein recursion can
have exponential cost. Handle reduction is not a canonical normal form.

## Errors

Calls throw objects derived from `Math::RiceMath::Knots::Error`. Capture `$@` at once after `eval`. Use `ref` and `->isa` before you read it. The second quick start script shows the pattern.

- `Math::RiceMath::Knots::Error::InvalidInput`: you gave an input that breaks a rule. Methods: `kind` (the text `InvalidInput`), `name` (the argument name), `reason` and `message`. Correct the input.
- `Math::RiceMath::Knots::Error::NoValue`: the input is valid, but the exact result does not fit the checked limits. Methods: `kind` (the text `NoValue`), `reason` and `message`. `name` is undefined. Use a smaller input.

Both classes become their message in a string. A calculation can fail on an intermediate number even when the final result would fit. A Perl type error (for example a wrong object type) is not always an error object. Pass the documented types.

## Number types

- A count, a sum of signs and a loop number are Perl integers. Loop numbers and crossing numbers count from 0.
- A truth value is a normal Perl truth value. Test it for truth. Do not compare it with a text.
- A determinant is a string of decimal digits. A count of colourings above 2^31 is a `Math::BigInt` object. Do not turn it into a floating-point number.
- A `LaurentPoly` holds at most 128 coefficients, with signed 32-bit exponents and signed 64-bit coefficients.
- A `Poly2` holds `v` from -32 to 31 and `z` from -12 to 19.

## Accuracy

Every result is an exact whole number or an exact polynomial with whole coefficients. The module uses no floating-point numbers, so the largest error is 0. The tests compare the results of each function with exact tables made by separate Python programs. Some calculations take a long time: the Kauffman bracket and the HOMFLY-PT polynomial have a cost that grows exponentially with the crossing count.

## Release notes

Newest first. The full list is in [CHANGELOG.md](https://github.com/ricemath/ricemath-knots/blob/main/CHANGELOG.md).

- **0.1.1:** The first Perl version. It has the 31 functions of the Rust crate and the classes `BraidWord`, `PdCode`, `Roles`, `LaurentPoly` and `Poly2`. It is in this repository only, not in CPAN.

## Help

Ask a question or report a fault on the [issues page](https://github.com/ricemath/ricemath-knots/issues).

## Technical notes

The module is a pure-Perl port. It follows the same exact integer rules as the Rust crate. The [C interface](https://github.com/ricemath/ricemath-knots/blob/main/docs/c-api.md) and the [Python binding](https://github.com/ricemath/ricemath-knots/blob/main/docs/python.md) are separate ways to use the Rust code.

From the repository root:

```sh
prove -I perl/lib -r perl/t
nice -n 10 tools/gate.sh
```

The gate checks Perl syntax with `perl -c`, POD with `podchecker` when available,
Perl::Critic at severity 3 using `perl/.perlcriticrc`, and that
`perltidy --profile=perl/.perltidyrc -st` leaves each Perl file unchanged.
It then runs every test under `perl/t/` with prove when Test2::V0 is installed.
A lint exception must name its policy and reason:
`## no critic (Policy::Name) -- reason`. Do not use an unrestricted exception.

`perl/t/20-docs.t` checks that the Perl block below equals the script, runs it,
compares each output line with the marked text block and checks all exports are
in the API table. A mismatch reports its output line number.
`perl/t/21-dist.t` copies distribution files to a temporary directory outside the
checkout, runs `perl Makefile.PL`, `make distcheck` and `make dist`, and checks
the tarball contains every MANIFEST entry, including the example and both tests.
It skips with a reason if make is absent. Temporary build products are cleaned
up without writing any distribution product into the checkout. The test does
not upload anything to CPAN. No new runtime dependency is introduced.

`perl/t/20-docs.t` also runs each Perl example block of this page and compares its output with the text block after it.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-knots/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-knots/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
