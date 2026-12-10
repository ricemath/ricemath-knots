# ricemath-knots

This crate calculates exact knot and braid invariants in Rust.
It is for engineering and scientific work with knot diagrams and braid words.
It gives the Jones, Alexander, Conway and HOMFLY-PT polynomials, the Kauffman bracket, Fox colourings and Dehornoy handle reduction.
The input is a planar diagram (PD) code or an Artin braid word, and every result is an exact integer or integer polynomial.

- `no_std`: the default `std` feature is empty.
- No allocation, no dependencies and no unsafe code (`#![forbid(unsafe_code)]`).
- No `f32` or `f64` API: all arithmetic is checked integer arithmetic, so an overflow is an error, never a wrong value.
- No knot table data: every value comes from a diagram that you give.

## Install

```sh
cargo add ricemath-knots
```

Or add this line to the `[dependencies]` table of your Cargo.toml:

```toml
ricemath-knots = "0.1"
```

For `no_std`, set `default-features = false` on the dependency.

## Example

This example closes the Artin braid word `sigma_1^3` to a trefoil and calculates its Jones polynomial.
Put the body in a function that returns `Result<(), ricemath_knots::Error>`:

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

Read a coefficient with `jones.coefficient(e)`. The exponent `e` is the power of `s`, where `s = t^(1/2)`.
In this convention, the trefoil gives `s^2 + s^6 - s^8`.

## What you can calculate

The [guide index](docs/guide/index.md) has task pages and a “Which function do I need?” map.

- [Count components, writhe and linking numbers](docs/guide/component-count-writhe-and-linking-number.md) from PD codes.
- [Calculate the Kauffman bracket and Jones polynomial](docs/guide/kauffman-bracket-and-jones-polynomial.md) by a state sum.
- [Calculate Alexander and Conway polynomials and the knot determinant](docs/guide/alexander-conway-polynomials-and-knot-determinant.md).
- [Calculate the HOMFLY-PT polynomial](docs/guide/homfly-pt-polynomial.md) by descending skein recursion.
- [Solve the braid word problem and compare Dehornoy order](docs/guide/braid-word-problem-and-dehornoy-order.md) by handle reduction, and make braid closures.
- [Count Fox colourings and test tricolourability](docs/guide/fox-colourings-and-tricolourability.md) by elimination over a finite field.
- [Mirror a diagram, count Seifert circles and test alternation](docs/guide/mirror-seifert-circles-and-alternating-diagrams.md).

## Functions

This table shows every free function that [src/lib.rs](src/lib.rs) re-exports.
All quantities, coefficients, variables, counts and indices are dimensionless. There are no physical units.
`pd` is a validated `PdCode`. `a`, `b` and `word` are validated `BraidWord` values.
A fallible function returns `Result` with the value type below and `Error`.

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

## Inputs, errors and number types

`PdCode::new` accepts at most 64 crossings.
A crossing `[a, b, c, d]` lists edges counterclockwise from the incoming under edge `a`. The outgoing under edge is `c`.
Each label in `1..=2n` occurs two times. Labels grow consecutively along each component, and they set the orientation and the signs.
The constructor checks planarity and orientation. `PdCode::from_oriented` accepts explicit `Roles` instead.
`PdCode::unknot()` has no crossings. The crate does not represent links with crossing-free components.

`BraidWord::new` accepts 2 to 16 strands and at most 64 letters.
A letter is `+i` or `-i` with `1 <= i < strands`. The letter `+i` is a positive Artin generator.
`braid_closure` requires that every strand position takes part in a letter. Thus it rejects an empty word.

The `Error` enum is non-exhaustive. It implements `Display` and `core::error::Error`:

- `Error::InvalidInput { name, reason }` identifies an invalid PD code or braid word, an invalid component index, unequal braid strand counts, a nonprime or out-of-range `p`, a link given to a knot-only function, or a diagram above the crossing limit of a function.
- `Error::NoValue { reason }` reports checked arithmetic overflow, a polynomial storage limit or a braid reduction capacity limit. Intermediate overflow can also cause it.

Polynomial coefficients are `i64`. A `LaurentPoly` stores a span of at most 128 coefficients.
A `Poly2` holds exponents of `v` in `-32..=31` and of `z` in `-12..=19`.
Handle reduction has a work capacity of 4096 letters. `handle_reduce` must also fit its output in 64 letters.
Bracket state sums and HOMFLY-PT skein recursion have exponential cost. The crossing limits are input limits, not timing guarantees.

## Validation and exact equality

The [validation report](docs/validation-report.json) records 1,853 rows across 20 functions: 1,531 exact route O matches and 322 error rows.
Error rows include constructor rejections before a function call. These counts are cases checked, not an accuracy or coverage guarantee.
Route O uses Python integer definitions. 425 report rows also match route X (sympy): 37 Alexander polynomial rows and 388 Fox colouring rows.
Route S uses independent methods, for example Temperley-Lieb, Burau and Hecke algebra. Route P checks closed forms and identities.
[PLAN.md](PLAN.md) and the [specifications](spec/) describe routes S and P. This report does not record their counts.
The crate claims no floating-point tolerance and no speed. Results are compared for exact equality.

## Other languages

### JavaScript and WebAssembly

The repository of this crate also contains a WebAssembly module and a JavaScript wrapper for Node and browsers, in `wasm/`.
The npm package is `@ricemath/knots`. Install it with this command:

```sh
npm install @ricemath/knots
```

Status: complete, not yet published. See [docs/wasm.md](docs/wasm.md).

### Python

The repository of this crate also contains a binding over the C library for Python: the package `pyrmathknots` in `python/pyrmathknots`, with a `ctypes` layer.
The package is unpublished on PyPI.
Status: complete, not yet published. See [docs/python.md](docs/python.md).

### C

The repository of this crate also contains the C library `capi/` for C, with a generated header and a `no_std` static library.
Status: complete, not yet published. See [docs/c-api.md](docs/c-api.md).

### Go

The repository of this crate also contains a complete port for Go in `go/` (package `knots`, standard library only).
Status: complete, not yet published.
Install: `go get ricemath.com/knots@latest`. Documentation: https://pkg.go.dev/ricemath.com/knots.
See [docs/go.md](docs/go.md).

### Perl

The repository of this crate also contains a complete port for Perl in `perl/`. It is pure Perl and needs no compiler.
Status: complete, not yet published. See [docs/perl.md](docs/perl.md).

### Excel (Office add-in)

The repository of this crate also contains an Office.js add-in for Excel over the WebAssembly wrapper, in `excel/`.
Status: complete, not yet published. See [docs/excel.md](docs/excel.md).

- [Excel add-in](docs/excel.md)

### Excel (XLL add-in)

The repository of this crate also contains an XLL add-in over the C library for 64-bit Excel for Windows desktop, in `excel-xll/`.
Status: complete, not yet published. See [docs/excel-xll.md](docs/excel-xll.md).

### MATLAB and Octave

The repository of this crate also contains a binding over the C library for MATLAB and Octave, through one MEX gateway.
Status: complete, not yet published. See [docs/matlab.md](docs/matlab.md).

## Citations and licence

The [specifications](spec/) record each book and paper below as `read: none` with `locator: missing`.
These are recorded references. They do not claim that the text was consulted.
[PROVENANCE.md](PROVENANCE.md) gives the source permissions and the implementation provenance.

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
