# ricemath-knots

Knot and braid invariants in Rust, from diagrams that the caller gives: PD codes (checked for
planarity, with the orientation and the crossing signs found from the labels) and closures of braid
words. The component count, the writhe and linking numbers; the Kauffman bracket and the Jones
polynomial; the Alexander and Conway polynomials and the determinant of a knot; the HOMFLY-PT
polynomial; Fox colourings; the mirror image, Seifert circles and the alternating test; the braid word
problem and the Dehornoy order by handle reduction. Every result is exact (integers and integer
polynomials with checked arithmetic). `no_std`, no allocation, no unsafe code, no dependency. The
crate holds no knot table.

## Status: started, nothing published

The repository is seeded: the diagram and braid types, the exact result types, the component count,
the writhe, the linking number, the braid closure, the exponent sum, the oracle fixtures of every
planned function and the gate. The SkyBuild factory writes the other functions row by row
(`PLAN.md`). Nothing is on crates.io; the crate has `publish = false`.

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

The release row fills this table (function, what it gives, stated range, measured agreement).

## Licence

MIT OR Apache-2.0. See `NOTICE` for the third-party material used to design and check it.
