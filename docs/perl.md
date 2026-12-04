# Perl port

## Status

`perl/` contains Math::RiceMath::Knots version 0.1.0. It is not on CPAN and
has not been published. The distribution is licensed MIT OR Apache-2.0.
Perl 5.20 or newer is required. Runtime dependencies are Perl core modules only;
Test2::V0 is required for tests. No knot table data is included.

## Why this route

This is a pure-Perl port: no compiler, Rust library, shared library or FFI is
needed to compute an invariant. It implements the same exact integer conventions
as the Rust crate. The [C interface](c-api.md) and [Python binding](python.md)
are separate routes for callers who want the Rust implementation.

## Setup

From the repository root, run the example directly from the checkout:

```sh
perl -I perl/lib perl/examples/example.pl
```

For another script, point Perl at the checkout's module directory, either with
`-I` or with `PERL5LIB`:

```sh
PERL5LIB="$PWD/perl/lib" perl your_script.pl
```

Run the complete test suite from the repository root with
`prove -I perl/lib -r perl/t`. The tests need the repository's fixtures and
documents. Run them against the source checkout before MakeMaker builds: the
MANIFEST test intentionally rejects extra files inside `perl/`.
Test2::V0, Perl::Critic and Perl::Tidy are development tools, not runtime requirements.

## API

Import only the names you need with `use Math::RiceMath::Knots qw(...);`.
Nothing is exported by default. The five capitalized functions below take no
arguments and return class names for constructors, for example
`BraidWord->new(2, [1, -1])` and `PdCode->new([[1, 1, 2, 2]])`.

All arguments are positional. All quantities are dimensionless and exact.
`pd` is a constructed `PdCode` object; `a` and `b` are constructed `BraidWord`
objects. Raw arrays are constructor arguments, not replacements for those objects.
Boolean results are Perl truth values; test truth rather than a string encoding.
Large exact values can be Math::BigInt objects or decimal strings; avoid coercion
to floating point. Colouring counts above 2^31 are Math::BigInt objects.

| Function and arguments | Result and limits |
|---|---|
| `BraidWord()` | Class `Math::RiceMath::Knots::Braid` |
| `PdCode()` | Class `Math::RiceMath::Knots::Pd::PdCode` |
| `Roles()` | Class `Math::RiceMath::Knots::Pd::Roles` |
| `LaurentPoly()` | Class `Math::RiceMath::Knots::Poly::LaurentPoly` |
| `Poly2()` | Class `Math::RiceMath::Knots::Poly::Poly2` |
| `component_count(pd)` | Integer component count; empty code represents one unknot |
| `writhe(pd)` | Integer signed crossing sum |
| `linking_number(pd, i, j)` | Integer linking number; distinct zero-based component indices |
| `braid_closure(b)` | PdCode; every strand position must occur in a letter |
| `exponent_sum(b)` | Integer sum of generator signs |
| `kauffman_bracket(pd)` | LaurentPoly in A; at most 24 crossings |
| `jones_polynomial(pd)` | LaurentPoly in s = t^(1/2); at most 24 crossings |
| `all_a_state_circles(pd)` | Integer all-A smoothing circle count |
| `all_b_state_circles(pd)` | Integer all-B smoothing circle count |
| `is_plus_adequate(pd)` | Boolean, all-A adequacy |
| `is_minus_adequate(pd)` | Boolean, all-B adequacy |
| `alexander_polynomial(pd)` | Symmetric LaurentPoly in t, value 1 at t = 1; knot, at most 20 crossings |
| `conway_polynomial(pd)` | LaurentPoly in z; knot, at most 20 crossings |
| `knot_determinant(pd)` | Nonnegative decimal digit string; knot, at most 20 crossings |
| `arf_invariant(pd)` | 0 or 1; knot, at most 20 crossings |
| `homfly_polynomial(pd)` | Poly2 in v,z; at most 20 crossings |
| `braid_index_lower_bound(pd)` | Integer HOMFLY-PT braid index lower bound; at most 20 crossings |
| `handle_reduce(b)` | BraidWord, at most 64 output letters; work capacity 4096 letters |
| `is_trivial_braid(b)` | Boolean, whether b is the identity; work capacity 4096 letters |
| `braids_equal(a, b)` | Boolean equality; equal strand counts; work capacity 4096 letters |
| `sigma_compare(a, b)` | -1, 0 or 1 for Dehornoy order; equal strand counts; work capacity 4096 letters |
| `burau_matrix(b, out)` | Integer entries written; out is an array reference with at least strands squared entries, filled with row-major LaurentPoly values; extra entries remain untouched |
| `fox_coloring_count(pd, p)` | Exact count including monochromatic colourings, at most u128; prime 2 <= p < 65536 |
| `is_tricolorable(pd)` | Boolean, whether a nonconstant Fox 3-colouring exists |
| `fox_coloring_count_mod(pd, n)` | Exact count including monochromatic colourings, at most u128; 2 <= n < 65536, composite allowed |
| `is_fox_colorable(pd, n)` | Boolean, whether a nonconstant Fox n-colouring exists; 2 <= n < 65536 |
| `mirror(pd)` | PdCode with every crossing switched, labels preserved |
| `seifert_circle_count(pd)` | Integer oriented smoothing circle count |
| `is_alternating(pd)` | Boolean, whether this diagram alternates; true for empty code |
| `kink_count(pd)` | Integer Reidemeister I kink count |
| `remove_kinks(pd)` | List `(PdCode, extra_circles)` after removing kinks; use list context |

### Input and result objects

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

Calls throw objects derived from `Math::RiceMath::Knots::Error`.
Capture `$@` immediately after `eval`; use `ref` and `->isa` before inspecting it.
The example below catches an invalid component index and rethrows other failures.

- `Math::RiceMath::Knots::Error::InvalidInput`: methods `kind` (InvalidInput),
  `name` (argument name), `reason` and `message`. Examples include invalid
  constructors, component indices, modulus, unequal strand counts, a link passed
  to a knot-only function, and a crossing limit exceeded.
- `Math::RiceMath::Knots::Error::NoValue`: methods `kind` (NoValue), `reason`
  and `message`; `name` is undefined. Reports checked integer overflow,
  polynomial window limits or braid work/output capacity limits.

Both classes stringify to their message. Intermediate overflow can also fail a
calculation whose final result would fit. Constructor coefficient-range errors
use InvalidInput; checked arithmetic uses NoValue. Pass documented object types
and argument shapes: arbitrary Perl type errors are not necessarily Error objects.

## Lint and tests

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

## Example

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
