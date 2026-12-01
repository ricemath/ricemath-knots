# Compute the Jones polynomial and Kauffman bracket of a knot or link

Compute the Jones polynomial `V(t)` and the Kauffman bracket `<D>` (in the variable `A`) of a knot or link diagram of at most 24 crossings by the Kauffman state sum, with exact integer coefficients.

## Compute both polynomials for the trefoil

```rust
use ricemath_knots::{Error, PdCode, jones_polynomial, kauffman_bracket};
let trefoil = PdCode::new(&[[4, 2, 5, 1], [2, 6, 3, 5], [6, 4, 1, 3]])?;
let bracket = kauffman_bracket(&trefoil)?;
let jones = jones_polynomial(&trefoil)?;
for (name, p) in [("bracket in A", &bracket), ("Jones in s", &jones)] {
    println!(
        "{name}: lowest exponent {:?}, coefficients {:?}",
        p.low_exponent(),
        p.coefficients()
    );
}
// V = t + t^3 - t^4, stored in s = t^(1/2).
assert_eq!(
    [
        jones.coefficient(2),
        jones.coefficient(6),
        jones.coefficient(8)
    ],
    [1, 1, -1]
);
assert_eq!(
    [
        bracket.coefficient(-7),
        bracket.coefficient(-3),
        bracket.coefficient(5)
    ],
    [1, -1, -1]
);
Ok::<(), Error>(())
```

The bracket of the unknot is 1. The Jones polynomial is `(-A^3)^(-w) <D>` with writhe `w`, then `A^k` becomes `t^(-k/4)`.

## Check the inputs

| Input | Unit | Valid range | Outside the range |
|---|---|---|---|
| `pd` | PD code, dimensionless | a valid `PdCode`, at most 24 crossings (`MAX_BRACKET_CROSSINGS`) | `Error::InvalidInput` (`pd`) |

## Handle errors

`Error::InvalidInput` means too many crossings. `Error::NoValue` means integer overflow or too little polynomial storage (`LaurentPoly` holds a span of at most 128 coefficients). Both functions return `Result`.

## Accuracy

Coefficients are exact `i64` values. [The validation report](../validation-report.json) records, for each of `kauffman_bracket` and `jones_polynomial`: 71 rows, 63 exact matches with Python integer definitions and 8 error rows. No row is checked against an outside knot library. See [the specification](../../spec/bracket.yaml). The method follows Kauffman, *State models and the Jones polynomial* (1987), and Jones (1985); these were not read for the implementation.

## Avoid these pitfalls

- Jones exponents are powers of `s = t^(1/2)`: coefficient `e` belongs to `t^(e/2)`. A knot has only even `e`.
- The bracket depends on the diagram; use the Jones polynomial to compare diagrams.
- Do not read powers of `A` as powers of `t`.
- The state sum visits `2^n` states, so cost is exponential in the crossing count.
- There is no `f32` or `f64` API.

## Related

- [Components, writhe and linking number](component-count-writhe-and-linking-number.md)
- [HOMFLY-PT polynomial](homfly-pt-polynomial.md)
- [Alexander, Conway and determinant](alexander-conway-polynomials-and-knot-determinant.md)
