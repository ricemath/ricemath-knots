"""Close a braid and print the same exact invariants as the C example."""

import sys

import ricemath_knots as k


def polynomial(name: str, value: k.LaurentPoly) -> None:
    """Print a Laurent polynomial in the C example format."""
    coeffs = ",".join(map(str, value.coeffs))
    sys.stdout.write(f"{name}: low={value.low} coeffs={coeffs}\n")


def main() -> None:
    """Compute a closure, invariants, a braid relation and an input error."""
    knot = k.braid_closure(k.BraidWord(2, (1, 1, 1)))
    identity = k.BraidWord(3, (1, 2, 1, -2, -1, -2))
    sys.stdout.write("closure:")
    for crossing, sign in zip(knot.crossings, knot.signs, strict=True):
        labels = ",".join(map(str, crossing))
        sys.stdout.write(f" [{labels};{sign}]")
    sys.stdout.write(f"\nwrithe: {k.writhe(knot)}\n")
    polynomial("Jones (s=t^(1/2))", k.jones_polynomial(knot))
    polynomial("Alexander (t)", k.alexander_polynomial(knot))
    sys.stdout.write(f"determinant: {k.knot_determinant(knot)}\n")
    count = k.fox_coloring_count(knot, 3)
    sys.stdout.write(f"Fox p=3: lo={count & ((1 << 64) - 1)} hi={count >> 64}\n")
    sys.stdout.write(f"trivial braid: {int(k.is_trivial_braid(identity))}\n")
    try:
        k.linking_number(knot, 0, 1)
    except k.InvalidInputError as error:
        sys.stdout.write(
            f"linking: code={error.status} kind={error.kind} name={error.kind_name} "
            f"position={error.position} field={error.name}\n"
        )


if __name__ == "__main__":
    main()
