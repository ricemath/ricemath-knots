# Count components, writhe and linking number from a PD code

Compute the number of components of a knot or link, its writhe (sum of crossing signs) and the linking number of two components from a planar diagram (PD) code, as exact dimensionless integers.

## Compute the values for the Hopf link

```rust
use ricemath_knots::{Error, PdCode, component_count, linking_number, writhe};
let hopf = PdCode::new(&[[3, 2, 4, 1], [2, 3, 1, 4]])?;
let components = component_count(&hopf);
let w = writhe(&hopf);
let lk = linking_number(&hopf, 0, 1)?;
println!("components {components}, writhe {w}, linking number {lk}");
assert_eq!((components, w, lk), (2, 2, 1));
Ok::<(), Error>(())
```

A crossing `[a, b, c, d]` lists edges counterclockwise from the incoming under edge `a`. The writhe is the sum of the signs. The linking number is half the signed sum over crossings between the two components.

## Check the inputs

| Input | Unit | Valid range | Outside the range |
|---|---|---|---|
| crossings (`PdCode::new`) | edge labels, dimensionless | at most 64 crossings; each label of `1..=2n` twice; planar; one orientation | `Error::InvalidInput` (`crossings`) |
| `i` | component index, from 0 | below the component count | `Error::InvalidInput` (`i`) |
| `j` | component index, from 0 | below the component count, not `i` | `Error::InvalidInput` (`j`) |

## Handle errors

`component_count` and `writhe` cannot fail on a valid `PdCode`. `PdCode::new` and `linking_number` return `Result`. `Error` is non-exhaustive: a `match` needs a wildcard arm. It implements `Display`.

## Accuracy

Results are exact integers. [The validation report](../validation-report.json) records these exact matches with Python integer definitions (route O):

| Function | Rows | Exact matches | Error rows |
|---|---|---|---|
| `component_count` | 72 | 66 | 6 |
| `writhe` | 72 | 66 | 6 |
| `linking_number` | 208 | 124 | 84 |

No row is checked against an outside knot library. See [the specification](../../spec/diagram.yaml).

## Avoid these pitfalls

- `PdCode::unknot()` (no crossings) has one component, not zero.
- A knot has one component, so it has no valid pair `i`, `j`.
- Writhe is not the crossing count: opposite signs cancel.
- A component of two edges with no under pass is refused; use `PdCode::from_oriented`.
- Links with crossing-free components are not represented.

## Related

- [Kauffman bracket and Jones polynomial](kauffman-bracket-and-jones-polynomial.md)
- [Braid word problem and Dehornoy order](braid-word-problem-and-dehornoy-order.md): `braid_closure` builds a diagram, `exponent_sum` gives its writhe.
