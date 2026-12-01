# Count Fox colourings and test tricolourability

Count Fox p-colourings (Fox colorings) of a knot or link, or test for a nonconstant 3-colouring (tricolourability), by Gaussian elimination over the finite field GF(p), with exact dimensionless results.

## Count colourings of a closed braid

Run this body in a function returning `Result<(), ricemath_knots::Error>`.

```rust
use ricemath_knots::{
    BraidWord, Error, PdCode, braid_closure, fox_coloring_count, is_tricolorable,
};
let word = BraidWord::new(2, &[1, 1, 1])?;
let knot = braid_closure(&word)?;
let p = 3;
let count = fox_coloring_count(&knot, p)?;
println!("Fox {p}-colourings, including constant ones: {count}");
assert!(count > u128::from(p));
assert!(is_tricolorable(&knot));
let unknot = PdCode::unknot();
assert_eq!(fox_coloring_count(&unknot, p)?, u128::from(p));
assert!(!is_tricolorable(&unknot));
assert!(matches!(
    fox_coloring_count(&knot, 4),
    Err(Error::InvalidInput { name: "p", .. })
));
Ok::<(), Error>(())
```

At each crossing, twice the over-arc colour equals the sum of the under-arc colours modulo `p`. The count is `p^(arcs - rank)` over `GF(p)`. It includes the constant colourings. `is_tricolorable` checks that the nullity over `GF(3)` is at least 2 without forming that power.

## Check the inputs

| Input | Unit | Valid range | Outside the range |
|---|---|---|---|
| `pd` | PD code, dimensionless | any validated diagram, at most 64 crossings | constructor returns `Error::InvalidInput` |
| `p` | prime modulus, dimensionless | prime, `2 <= p < 2^16` | `Error::InvalidInput` (`p`) |

## Handle errors

`fox_coloring_count` returns `Result<u128, Error>`. `Error::NoValue` means the count exceeds `u128`. Composite moduli are rejected. `is_tricolorable` returns `bool` and cannot overflow. `Error` is non-exhaustive; include a wildcard arm when matching it.

## Accuracy

Counts are exact integers. [The validation report](../validation-report.json) records:

| Function | Rows | Exact route O matches | Error rows | Route X matches |
|---|---|---|---|---|
| `fox_coloring_count` | 406 | 394 | 12 | 388 |
| `is_tricolorable` | 71 | 65 | 6 | 0 |

Route O uses Python integer definitions. Route X checks rank over `GF(p)` with sympy. Error rows include constructor rejections. These are checked cases, not an accuracy or coverage guarantee. See [the specification](../../spec/colorings.yaml).

Fox, *A quick trip through knot theory* (1962), and Przytycki, *3-coloring and other elementary invariants of knots* (1998), are recorded references with `read: none` and `locator: missing`.

## Avoid these pitfalls

- The unknot has `p` colourings, all constant; it is not tricolourable.
- Counting all colourings differs from testing for a nonconstant colouring.
- The input may be a link; the knot determinant functions accept only knots.
- A large colouring count can overflow even when the tricolourability test succeeds.

## Related

- [Alexander, Conway and knot determinant](alexander-conway-polynomials-and-knot-determinant.md)
- [Components, writhe and linking number](component-count-writhe-and-linking-number.md)
- [Guide index](index.md)
