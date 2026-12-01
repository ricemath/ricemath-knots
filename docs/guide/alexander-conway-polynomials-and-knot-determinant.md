# Compute the Alexander polynomial, Conway polynomial and knot determinant

Compute the Alexander polynomial `Delta(t)`, the Conway polynomial `nabla(z)` and the determinant `|Delta(-1)|` of a knot (one component, at most 20 crossings) from a PD code, in exact integers.

## Compute the three invariants of the trefoil

```rust
use ricemath_knots::{
    Error, PdCode, alexander_polynomial, conway_polynomial, knot_determinant,
};
let trefoil = PdCode::new(&[[4, 2, 5, 1], [2, 6, 3, 5], [6, 4, 1, 3]])?;
let delta = alexander_polynomial(&trefoil)?;
let nabla = conway_polynomial(&trefoil)?;
let det = knot_determinant(&trefoil)?;
println!(
    "Alexander from t^{:?}: {:?}",
    delta.low_exponent(),
    delta.coefficients()
);
println!(
    "Conway from z^{:?}: {:?}",
    nabla.low_exponent(),
    nabla.coefficients()
);
println!("determinant {det}");
// Delta = t^-1 - 1 + t and nabla = 1 + z^2.
assert_eq!(delta.coefficients(), &[1, -1, 1]);
assert_eq!(nabla.coefficients(), &[1, 0, 1]);
assert_eq!(det, 3);
Ok::<(), Error>(())
```

`Delta` is normalized to be symmetric with `Delta(1) = 1`. The Conway variable is `z = t^(1/2) - t^(-1/2)`. The method takes a minor of the Alexander matrix.

## Check the inputs

| Input | Unit | Valid range | Outside the range |
|---|---|---|---|
| `pd`, components | count | exactly 1 (a knot) | `Error::InvalidInput` (`pd`) |
| `pd`, crossings | count | at most 20 (`MAX_ALEXANDER_CROSSINGS`) | `Error::InvalidInput` (`pd`) |

## Handle errors

`Error::InvalidInput` means a link or too many crossings. `Error::NoValue` means checked arithmetic overflowed, the minor could not be normalized or an elimination division was not exact. All three functions return `Result`.

## Accuracy

Results are exact. [The validation report](../validation-report.json) records, for each of `alexander_polynomial`, `conway_polynomial` and `knot_determinant`: 72 rows, 37 exact matches with Python integer definitions and 35 error rows. For `alexander_polynomial`, 37 rows also match sympy; the other two have no sympy rows. See [the specification](../../spec/alexander.yaml). The names refer to Alexander (1928) and Conway (1970), which were not read for the implementation.

## Avoid these pitfalls

- Links are rejected. Use the [HOMFLY-PT polynomial](homfly-pt-polynomial.md) for links.
- The unknot code gives 1 and determinant 1.
- `t` and `z` are different variables: do not read Conway coefficients as Alexander coefficients.
- Coefficient 0 of `coefficients()` belongs to `low_exponent()`, which is negative for the trefoil `Delta`.

## Related

- [Kauffman bracket and Jones polynomial](kauffman-bracket-and-jones-polynomial.md)
- [Components, writhe and linking number](component-count-writhe-and-linking-number.md)
