# ricemath-knots

Knot and braid invariants in Rust, from diagrams that the caller gives: PD codes (checked for
planarity, with the orientation and the crossing signs found from the labels) and closures of braid
words. The component count, the writhe and linking numbers; the Kauffman bracket and the Jones
polynomial; the Alexander and Conway polynomials and the determinant of a knot; the HOMFLY-PT
polynomial; Fox colourings; the mirror image, Seifert circles and the alternating test; the braid word
problem and the Dehornoy order by handle reduction. Every result is exact (integers and integer
polynomials with checked arithmetic). `no_std`, no allocation, no unsafe code, no dependency. The
crate holds no knot table.

## Status: 0.1.0 ready, not published

All 20 functions of release 0.1 are written (see "Functions"). Nothing is on crates.io; the crate has
`publish = false` until the owner publishes (`docs/release-checklist-0.1.md`).

Every value is checked for equality against an exact Python oracle and a second independent method
(state sum and Temperley-Lieb algebra, skein recursion and Hecke algebra, Bareiss elimination and the
Burau matrix, two handle strategies and the Artin action), and against sympy where it has the
computation.

```rust
use ricemath_knots::{BraidWord, braid_closure, component_count, linking_number, writhe};

let trefoil = braid_closure(&BraidWord::new(2, &[1, 1, 1]).unwrap()).unwrap();
assert_eq!(trefoil.crossings(), &[[4, 2, 5, 1], [2, 6, 3, 5], [6, 4, 1, 3]]);
assert_eq!(writhe(&trefoil), 3);
let hopf = braid_closure(&BraidWord::new(2, &[1, 1]).unwrap()).unwrap();
assert_eq!((component_count(&hopf), linking_number(&hopf, 0, 1)), (2, Ok(1)));
```

## Conventions

A PD crossing is `[a, b, c, d]`: the edge labels counterclockwise from the incoming under edge `a`;
`c` is the outgoing under edge. Labels grow along the orientation of each component. A crossing is
positive when its over strand goes from `d` to `b`. The braid letter `i` is a positive crossing.

## Functions

The counts are from `docs/validation-report.json`. "Equal rows" counts the fixture rows whose value
equals the exact oracle; "error rows" counts the rows that gave the expected error. The ranges are the
`range_note` entries of `spec/*.yaml`.

| Function | What it gives | Stated range | Equal rows | Error rows |
|---|---|---|---|---|
| `component_count` | the number of components | every valid `PdCode` (at most 64 crossings) | 66 | 6 |
| `writhe` | the sum of the crossing signs | every valid `PdCode` (at most 64 crossings) | 66 | 6 |
| `linking_number` | the linking number of two components | every valid `PdCode`; `i` and `j` below the component count, `j != i` | 124 | 84 |
| `braid_closure` | the closure of a braid word as a PD code | every `BraidWord` (at most 16 strands, 64 letters) whose letters touch every strand position | 61 | 8 |
| `exponent_sum` | the exponent sum of a braid word | every `BraidWord` (at most 16 strands, 64 letters) | 64 | 5 |
| `kauffman_bracket` | the Kauffman bracket in `A` | at most 24 crossings | 63 | 8 |
| `jones_polynomial` | the Jones polynomial in `t^(1/2)` | at most 24 crossings | 63 | 8 |
| `alexander_polynomial` | the Alexander polynomial | knots of at most 20 crossings | 37 | 35 |
| `conway_polynomial` | the Conway polynomial | knots of at most 20 crossings | 37 | 35 |
| `knot_determinant` | the determinant of a knot | knots of at most 20 crossings | 37 | 35 |
| `homfly_polynomial` | the HOMFLY-PT polynomial `P(v, z)` | at most 20 crossings | 63 | 9 |
| `handle_reduce` | the reduced word by handle reduction | every `BraidWord`; `NoValue` above 4096 letters of work or a result above 64 letters | 59 | 2 |
| `is_trivial_braid` | the braid word problem | every `BraidWord`; `NoValue` above 4096 letters of work | 60 | 1 |
| `braids_equal` | equality of two braids | every `BraidWord`; `NoValue` above 4096 letters of work | 37 | 22 |
| `sigma_compare` | the Dehornoy order | every `BraidWord`; `NoValue` above 4096 letters of work | 37 | 22 |
| `fox_coloring_count` | the number of Fox `p`-colourings | every valid `PdCode`; `p` a prime below `2^16`; `NoValue` above `u128` | 394 | 12 |
| `is_tricolorable` | tricolourability | every valid `PdCode` | 65 | 6 |
| `mirror` | the mirror image | every valid `PdCode` | 66 | 6 |
| `seifert_circle_count` | the number of Seifert circles | every valid `PdCode` | 66 | 6 |
| `is_alternating` | whether the diagram is alternating | every valid `PdCode` | 66 | 6 |

The error rows of a function include rows where the input type refuses the input before the call.
`alexander_polynomial` (37 rows) and `fox_coloring_count` (388 rows) also equal the sympy value.

## Licence

MIT OR Apache-2.0. See `NOTICE` for the third-party material used to design and check it.
