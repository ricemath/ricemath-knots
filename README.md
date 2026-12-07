# ricemath-knots

Compute exact knot and braid invariants in Rust for engineering and scientific work: Jones, Alexander, Conway and HOMFLY-PT polynomials, the Kauffman bracket, Fox colourings and Dehornoy handle reduction.

## What you can compute

Browse the [guide index](docs/guide/index.md) for task pages and a “Which function do I need?” map.

- [Count components, writhe and linking numbers](docs/guide/component-count-writhe-and-linking-number.md) from planar diagram (PD) codes.
- [Compute the Kauffman bracket and Jones polynomial](docs/guide/kauffman-bracket-and-jones-polynomial.md) by a state sum.
- [Compute Alexander and Conway polynomials and the knot determinant](docs/guide/alexander-conway-polynomials-and-knot-determinant.md).
- [Compute the HOMFLY-PT polynomial](docs/guide/homfly-pt-polynomial.md) by descending skein recursion.
- [Solve the braid word problem and compare Dehornoy order](docs/guide/braid-word-problem-and-dehornoy-order.md) by handle reduction; form braid closures.
- [Count Fox colourings and test tricolourability](docs/guide/fox-colourings-and-tricolourability.md) by elimination over a finite field.
- [Mirror a diagram, count Seifert circles and test alternation](docs/guide/mirror-seifert-circles-and-alternating-diagrams.md).

## Install and compute a Jones polynomial

Version 0.1.0 is prepared for release but unpublished; `publish = false` remains set.
For a local checkout beside your project, add this Cargo dependency:

```toml
[dependencies]
ricemath-knots = { path = "../ricemath-knots-rust" }
```

After publication, the version dependency is `ricemath-knots = "0.1.0"`.
The quick start closes the Artin braid word `sigma_1^3` to a trefoil and computes its Jones polynomial.
Run this body in a function returning `Result<(), ricemath_knots::Error>`:

```rust
use ricemath_knots::{
    BraidWord, Error, braid_closure, component_count, jones_polynomial, writhe,
};
let word = BraidWord::new(2, &[1, 1, 1])?;
let knot = braid_closure(&word)?;
let jones = jones_polynomial(&knot)?;
assert_eq!(component_count(&knot), 1);
assert_eq!(writhe(&knot), 3);
assert!(!jones.is_zero());
Ok::<(), Error>(())
```

Read coefficients with `jones.coefficient(e)`: exponent `e` means `s^e`, where `s = t^(1/2)`.
The trefoil gives `s^2 + s^6 - s^8` in this convention.

## Find a function

Every free function re-exported by [src/lib.rs](src/lib.rs) appears here.
All quantities, coefficients, variables, counts and indices are dimensionless; there are no physical units.
`pd` is a validated `PdCode`; `a`, `b` and `word` are validated `BraidWord` values.
Fallible functions return `Result` with the value type shown below and `Error`.

| Function | Returns (dimensionless) | Main inputs (dimensionless) | Method or rule |
|---|---|---|---|
| `component_count` | `usize`, number of components | `pd` | Empty PD code represents one unknot. |
| `writhe` | `i32`, signed crossing sum | `pd` | Sum of oriented crossing signs. |
| `linking_number` | `i32`, linking number | `pd`, zero-based component indices `i`, `j` | Half the signed crossing sum between distinct components. |
| `braid_closure` | `PdCode`, oriented closure | `word` | Joins final strand positions to initial positions; every position must take part in a letter. |
| `exponent_sum` | `i32`, signed letter count | `word` | Sum of generator signs, equal to the writhe of a representable closure. |
| `kauffman_bracket` | `LaurentPoly` in `A` | `pd`, at most 24 crossings | Kauffman state sum; bracket of the unknot is 1; depends on the diagram. |
| `jones_polynomial` | `LaurentPoly` in `s = t^(1/2)` | `pd`, at most 24 crossings | Writhe-normalized bracket; unknot gives 1. |
| `all_a_state_circles` | `usize`, circles of the all-A state | `pd` | Smooths every crossing as `(a, b), (c, d)`; the unknot code has one circle. |
| `all_b_state_circles` | `usize`, circles of the all-B state | `pd` | Smooths every crossing the other way; the unknot code has one circle. |
| `is_plus_adequate` | `bool`, whether the diagram is plus-adequate | `pd` | No crossing of the all-A state joins a circle to itself. |
| `is_minus_adequate` | `bool`, whether the diagram is minus-adequate | `pd` | No crossing of the all-B state joins a circle to itself. |
| `alexander_polynomial` | `LaurentPoly` in `t` | One-component `pd`, at most 20 crossings | Alexander minor; symmetric, with value 1 at `t = 1`. |
| `conway_polynomial` | `LaurentPoly` in `z` | One-component `pd`, at most 20 crossings | Converts Alexander using `z = t^(1/2) - t^(-1/2)`. |
| `knot_determinant` | `u64`, knot determinant | One-component `pd`, at most 20 crossings | Absolute value of Alexander at `t = -1`. |
| `arf_invariant` | `u8`, Arf invariant 0 or 1 | One-component `pd`, at most 20 crossings | Conway coefficient of `z^2` modulo 2. |
| `homfly_polynomial` | `Poly2` in `v`, `z` | `pd`, at most 20 crossings | Descending skein recursion; `v^-1 P(L+) - v P(L-) = z P(L0)`. |
| `braid_index_lower_bound` | `usize`, lower bound of the braid index | `pd`, at most 20 crossings | From the `v` span of HOMFLY-PT; not the exact braid index in general. |
| `handle_reduce` | `BraidWord`, handle-reduced word | `word` | Dehornoy reduction; output must fit 64 letters; not a canonical normal form. |
| `is_trivial_braid` | `bool`, whether braid is the identity | `word` | Tests whether handle reduction gives the empty word. |
| `braids_equal` | `bool`, equality in the braid group | `a`, `b` with equal strand counts | Reduces `a^-1 b`. |
| `sigma_compare` | `core::cmp::Ordering`, Dehornoy order | `a`, `b` with equal strand counts | Smallest generator sign in reduced `a^-1 b` determines order. |
| `burau_matrix` | `usize`, entries written to `out` | `b`, `out` with at least `b.strands()^2` entries | Unreduced Burau matrix in `t`, row-major, as `LaurentPoly` entries. |
| `fox_coloring_count` | `u128`, number of Fox `p`-colourings | `pd`, prime `p < 2^16` | Gaussian elimination over `GF(p)`; includes monochromatic colourings. |
| `is_tricolorable` | `bool`, existence of a nonconstant Fox 3-colouring | `pd` | Checks nullity over `GF(3)` without forming the colouring count. |
| `fox_coloring_count_mod` | `u128`, number of Fox `n`-colourings | `pd`, modulus `2 <= n < 2^16` | Prime-power elimination and the Chinese remainder theorem; includes constant colourings. |
| `is_fox_colorable` | `bool`, existence of a nonconstant Fox `n`-colouring | `pd`, modulus `2 <= n < 2^16` | Compares kernel exponents without forming the count. |
| `mirror` | `PdCode`, mirror image | `pd` | Changes every crossing; preserves labels. |
| `seifert_circle_count` | `usize`, number of Seifert circles | `pd` | Counts circles after oriented smoothing at every crossing. |
| `is_alternating` | `bool`, whether the diagram alternates | `pd` | Tests under/over alternation of this diagram; true for the unknot code. |
| `kink_count` | `usize`, number of Reidemeister I kinks | `pd` | Counts crossings that are kinks in this diagram. |
| `remove_kinks` | `(PdCode, usize)`, diagram and dropped circles | `pd` | Smooths kinks one at a time until none is left. |

## Check inputs and handle errors

`PdCode::new` accepts at most 64 crossings. A crossing `[a, b, c, d]` lists edges counterclockwise
from the incoming under edge `a`; `c` is the outgoing under edge. Labels `1..=2n` occur twice,
grow consecutively along each component, and determine the orientation and signs. Construction
checks planarity and orientation. `PdCode::from_oriented` instead accepts explicit `Roles`.
`PdCode::unknot()` has no crossings. Links with crossing-free components are not represented.

`BraidWord::new` accepts 2 through 16 strands and at most 64 letters.
A letter is `+i` or `-i` with `1 <= i < strands`; `+i` is a positive Artin generator.
`braid_closure` requires every strand position to take part in a letter, so it rejects an empty word.

The non-exhaustive `Error` enum implements `Display` and `core::error::Error`:

- `Error::InvalidInput { name, reason }` identifies invalid PD codes or braid words, invalid component indices, unequal braid strand counts, nonprime or out-of-range `p`, links passed to knot-only functions, and diagrams above a function's crossing limit.
- `Error::NoValue { reason }` reports checked arithmetic overflow, polynomial storage limits or braid reduction capacity limits. Intermediate overflow can also cause it.

Polynomial coefficients are `i64`. `LaurentPoly` stores a span of at most 128 coefficients;
`Poly2` holds exponents `v` in `-32..=31` and `z` in `-12..=19`.
Handle reduction has a work capacity of 4096 letters; `handle_reduce` must also fit its output in 64 letters.
Bracket state sums and HOMFLY-PT skein recursion have exponential cost; the crossing limits are input limits, not timing guarantees.

There is no `f32` or `f64` API: results are exact integers or integer polynomials.
The crate has no dependencies, allocates nothing and forbids unsafe code.
Set `default-features = false` on the dependency for `no_std`; the default `std` feature is empty.

## Understand validation and exact equality

The [validation report](docs/validation-report.json) records 1,853 rows across 20 functions: 1,531 exact route O matches and 322 error rows.
Error rows include constructor rejections before a function call; these counts are cases checked, not an accuracy or coverage guarantee.
Route O uses Python integer definitions; 425 report rows also match route X (sympy): 37 Alexander polynomial rows and 388 Fox colouring rows.
As [PLAN.md](PLAN.md) and the [specifications](spec/) describe, route S uses independent methods such as Temperley-Lieb, Burau and Hecke algebra; route P checks closed forms and identities. Their counts are not recorded in this report.
No floating-point tolerance or speed measurement is claimed; no knot table is shipped.

## C library

The C library `capi/` exposes every function with the result of the Rust crate,
a generated header and a `no_std` static library; it is not published.
It uses `unsafe` only at the C boundary; the Rust crate has no unsafe code.
See [docs/c-api.md](docs/c-api.md).

## JavaScript and WebAssembly

The private, unpublished package in `wasm/` provides a WebAssembly module and a
JavaScript wrapper for Node and browsers. See [docs/wasm.md](docs/wasm.md) for the
build commands, calling rules and a Node example checked by the gate.

- [Excel add-in](docs/excel.md)

A pure Go port of every function is in `go/` (package `knots`, standard library only); see [docs/go.md](docs/go.md).

## Python

The PyPI package `pyrmknots` (`pip install pyrmknots`, source `python/pyrmknots`) calls the
C library through standard-library `ctypes`; its platform wheels hold that library. See [docs/python.md](docs/python.md)
for setup, the public API, threads and a gate-checked example. The package is unpublished: no
wheel is on PyPI yet.

A pure-Perl port in `perl/` needs no compiler; see [docs/perl.md](docs/perl.md).

- MATLAB/Octave functions call the C library through a MEX gateway; see [docs/matlab.md](docs/matlab.md).
- [Excel XLL](docs/excel-xll.md)
## Citations and licence

The [specifications](spec/) record the citations below as `read: none` with `locator: missing`
for every book and paper. These are recorded references, not claims that their text was consulted.
See [PROVENANCE.md](PROVENANCE.md) for source permissions and the implementation provenance.

- Rolfsen, *Knots and Links*; Lickorish, *An Introduction to Knot Theory*.
- Birman, *Braids, Links, and Mapping Class Groups*; Dehornoy, Dynnikov, Rolfsen and Wiest, *Ordering Braids*.
- Artin, *Theorie der Zoepfe* (1925), and *Theory of braids* (1947).
- Kauffman, *State models and the Jones polynomial* (1987).
- Jones, *A polynomial invariant for knots via von Neumann algebras* (1985), and *Hecke algebra representations of braid groups and link polynomials* (1987).
- Alexander, *Topological invariants of knots and links* (1928); Conway, *An enumeration of knots and links, and some of their algebraic properties* (1970).
- Burau, *Ueber Zopfgruppen und gleichsinnig verdrillte Verkettungen* (1936).
- Freyd, Yetter, Hoste, Lickorish, Millett and Ocneanu, *A new polynomial invariant of knots and links* (1985).
- Przytycki and Traczyk, *Invariants of links of Conway type* (1987).
- Fox, *A quick trip through knot theory* (1962); Przytycki, *3-coloring and other elementary invariants of knots* (1998).
- Seifert, *Ueber das Geschlecht von Knoten* (1935); Dehornoy, *A fast method for comparing braids* (1997).
- sympy 1.14.0 (BSD-3-Clause), generator value source only; `read: none`. The recorded locator is routes S and X of `tools/oracle/gen_fixtures.py`; documentation only.

Licence: **MIT OR Apache-2.0**, as declared in [Cargo.toml](Cargo.toml).
See [NOTICE](NOTICE) for third-party material.
