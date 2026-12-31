# Worked examples

These examples use exact counts and polynomial coefficients, so they have no physical units.

## Count the loops in a closed braid

Three positive crossings of two strands close to one loop. The component count tells you how many separate loops the drawing contains.

Rust:

```rust
use ricemath_knots::{BraidWord, braid_closure, component_count};
let braid = BraidWord::new(2, &[1, 1, 1])?;
let diagram = braid_closure(&braid)?;
println!("loops: {}", component_count(&diagram));
```

Python:

```python
import pyrmathknots as k
braid = k.BraidWord(2, (1, 1, 1))
diagram = k.braid_closure(braid)
print(f"loops: {k.component_count(diagram)}")
```

```text
loops: 1
```

The drawing is one connected loop.

## Measure how two loops link

This two-crossing Hopf link has two components and linking number 1. The linking number records how the components wind around each other.

Rust:

```rust
use ricemath_knots::{PdCode, linking_number};
let link = PdCode::new(&[[3, 2, 4, 1], [2, 3, 1, 4]])?;
println!("linking number: {}", linking_number(&link, 0, 1)?);
```

Python:

```python
import pyrmathknots as k
link = k.PdCode(((3, 2, 4, 1), (2, 3, 1, 4)))
print(f"linking number: {k.linking_number(link, 0, 1)}")
```

```text
linking number: 1
```

The positive value shows one unit of linking between the selected loops.

## Check a three-crossing knot

This trefoil diagram has three crossings. Its Alexander polynomial has coefficients 1, -1, 1, and its determinant is 3.

Rust:

```rust
use ricemath_knots::{PdCode, alexander_polynomial, knot_determinant};
let knot = PdCode::new(&[[4, 2, 5, 1], [2, 6, 3, 5], [6, 4, 1, 3]])?;
let polynomial = alexander_polynomial(&knot)?;
println!("Alexander coefficients: {:?}", polynomial.coefficients());
println!("determinant: {}", knot_determinant(&knot)?);
```

Python:

```python
import pyrmathknots as k
knot = k.PdCode(((4, 2, 5, 1), (2, 6, 3, 5), (6, 4, 1, 3)))
polynomial = k.alexander_polynomial(knot)
print(f"Alexander coefficients: {list(polynomial.coeffs)}")
print(f"determinant: {k.knot_determinant(knot)}")
```

```text
Alexander coefficients: [1, -1, 1]
determinant: 3
```

The nontrivial polynomial and determinant distinguish this knot from the plain loop.
