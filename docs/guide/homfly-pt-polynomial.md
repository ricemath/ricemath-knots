# Compute the HOMFLY-PT polynomial of a knot or link

Compute the HOMFLY-PT polynomial `P(v, z)`, a two-variable invariant of knots and links, by descending skein recursion on a diagram of at most 20 crossings, with exact integer coefficients.

## Compute P(v, z) for the trefoil

```rust
use ricemath_knots::{Error, PdCode, homfly_polynomial};
let trefoil = PdCode::new(&[[4, 2, 5, 1], [2, 6, 3, 5], [6, 4, 1, 3]])?;
let p = homfly_polynomial(&trefoil)?;
println!(
    "v exponents {:?}, z exponents {:?}",
    p.v_range(),
    p.z_range()
);
// P = 2 v^2 - v^4 + v^2 z^2; arguments are (v exponent, z exponent).
let terms = [
    p.coefficient(2, 0),
    p.coefficient(4, 0),
    p.coefficient(2, 2),
];
println!("coefficients {terms:?}");
assert_eq!(terms, [2, -1, 1]);
Ok::<(), Error>(())
```

The convention is `v^-1 P(L+) - v P(L-) = z P(L0)` with `P(unknot) = 1`.

## Check the inputs

| Input | Unit | Valid range | Outside the range |
|---|---|---|---|
| `pd` | PD code, dimensionless | a knot or link, at most 20 crossings (`MAX_HOMFLY_CROSSINGS`) | `Error::InvalidInput` (`pd`) |
| result exponent of `v` | integer | `-32..=31` | `Error::NoValue` |
| result exponent of `z` | integer | `-12..=19` | `Error::NoValue` |

## Handle errors

`Error::InvalidInput` means too many crossings. `Error::NoValue` means a coefficient overflowed `i64` or an exponent left the storage window. `homfly_polynomial` returns `Result`.

## Accuracy

Coefficients are exact. [The validation report](../validation-report.json) records 72 rows for `homfly_polynomial`: 63 exact matches with Python integer definitions and 9 error rows. No row is checked against an outside knot library. See [the specification](../../spec/homfly.yaml). The polynomial is named after Freyd, Yetter, Hoste, Lickorish, Millett and Ocneanu (1985) and Przytycki and Traczyk (1987), which were not read for the implementation.

## Avoid these pitfalls

- Other sources use other variables. Check the skein relation above before you compare values.
- Do not exchange `v` and `z`.
- Link polynomials can have negative powers of `z`.
- `coefficient` returns 0 outside the storage window.
- The recursion has at most `2^n` leaves, so cost is exponential in the crossing count.

## Related

- [Kauffman bracket and Jones polynomial](kauffman-bracket-and-jones-polynomial.md): `v = t`, `z = t^(1/2) - t^(-1/2)` gives the Jones polynomial.
- [Alexander, Conway and determinant](alexander-conway-polynomials-and-knot-determinant.md): `v = 1` gives the Conway polynomial.
