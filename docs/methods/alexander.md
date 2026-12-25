# Methods of src/alexander.rs

Each section says what the function calculates, what the code does step by step, the valid range
and the errors. The sources are in `docs/bibliography/functions.toml`. No source named here was read.

## alexander_polynomial

**What.** The Alexander polynomial `Delta(t)` of a knot diagram, as a `LaurentPoly` with integer
coefficients. It is symmetric and `Delta(1) = 1`. The unknot (no crossing) gives 1.

**Equation.** With `n` crossings and `n` arcs, the Alexander matrix `M(t)` has one row for each
crossing. Row `x` has these entries in the columns of the arcs named by `PdCode::roles`:

```text
over_in:                          + (1 - t)
positive crossing: under_in: + t,  under_out: - 1
negative crossing: under_in: - 1,  under_out: + t
```

Entries add when two roles use the same arc. `D(t)` is the determinant of the minor without the last
row and the last column (a matrix of size `m = n - 1`; `D = 1` when `n = 1`). `Delta(t)` is `D(t)`
multiplied by `+t^k` or `-t^k` as step 6 says.

**Steps of the code.**

1. Reject a diagram with more than one component, or with more than 20 crossings (`Error::InvalidInput`,
   argument `pd`). Return 1 when there is no crossing.
2. Number the arcs. An arc starts at each edge that is the `under_out` of a crossing and follows
   `PdCode::next_edge` up to, not including, the next such edge.
3. Each entry of `M(t)` has degree at most 1, so `D(t)` has degree at most `m`. The code does not keep
   a matrix of polynomials. For each integer `t = 0, 1, ..., m` it computes the determinant of the
   numeric minor modulo the prime `p = 2^61 - 1` by Gaussian elimination (a row swap on a zero pivot
   changes the sign; the inverse of a pivot is `pivot^(p-2)` modulo `p`).
4. It forms the Newton divided differences of these `m + 1` values on the nodes `0..=m` modulo `p`
   (a division by the order is a multiplication by its inverse), and expands the Newton form into the
   coefficients of `t^0 .. t^m` modulo `p`.
5. It lifts each coefficient to the integer in the range `(-p/2, p/2)`. The sum of the absolute values
   of the coefficients of `D` is at most `4^m`, and `4^19 < p/2`, so the lift is exact.
6. Normalize: let `first` and `last` be the lowest and highest non-zero exponents and `s` the sum of the
   coefficients. If `s` is not `+1` or `-1`, or `last - first` is odd, the code returns
   `Error::NoValue`. Otherwise it multiplies by `s`, so that the value at `t = 1` is `+1`, and shifts
   the lowest exponent to `-(last - first)/2`.

**Range and errors.** Knots of 0 to 20 crossings. `Error::InvalidInput` (`pd`) for a link or more than
20 crossings. `Error::NoValue` when checked arithmetic overflows or the minor cannot be normalized.

**Source.** The formula is the Alexander matrix of the spec. The citations of the spec are not read
(`read: none`), so this function stays in the gap list. This section is not a derivation.

## conway_polynomial

**What.** The Conway polynomial `nabla(z)` with `Delta(t) = nabla(t^(1/2) - t^(-1/2))`, as a
`LaurentPoly` in `z` with exponents from 0.

**Equation.** Write the symmetric `Delta(t) = c_0 + sum over k >= 1 of c_k (t^k + t^-k)`. With
`u = z^2 + 2`, `t^k + t^-k = s_k(u)` where `s_0 = 2`, `s_1 = u`, `s_k = u s_(k-1) - s_(k-2)`. Then
`nabla(z) = c_0 + sum over k >= 1 of c_k s_k(z^2 + 2)`.

**Steps of the code.** Compute `Delta` with `alexander_polynomial` (same input rules and errors).
Start with `result = c_0` (the coefficient of `t^0`), `previous = 2`, `current = u`. For each `k` from 1 to
the highest exponent of `Delta`: add `c_k * current` to the result, then replace `(previous, current)` by
`(current, u * current - previous)`. Every step is checked; an overflow is `Error::NoValue`.

**Range and errors.** As `alexander_polynomial`, and `Error::NoValue` when the result does not fit the
fixed storage of `LaurentPoly`.

**Source.** The code reads only `c_k` for `k >= 0`, so it relies on the symmetry `Delta(t) = Delta(1/t)`.
This section does not prove the symmetry. The citations are not read, so the function stays in the gap
list.

## knot_determinant

**Definition.** The determinant of a knot is `|Delta(-1)|`, where `Delta` is the normalized Alexander
polynomial that `alexander_polynomial` gives. This section takes that expression as the definition.

**What the code does.** It calls `alexander_polynomial`, evaluates the result at `t = -1` with
`LaurentPoly::evaluate`, takes the absolute value and converts it to `u64`. The unknot gives 1.

**Range and errors.** Knots of 0 to 20 crossings. The errors of `alexander_polynomial`, and
`Error::NoValue` when the evaluation overflows or the value does not fit `u64`.

## arf_invariant

**What.** The Arf invariant of a knot, 0 or 1.

**What the code does.** It calls `conway_polynomial`, takes the coefficient of `z^2` and returns it
reduced modulo 2 with `rem_euclid(2)`. The unknot gives 0.

**Range and errors.** The range and the errors of `conway_polynomial`.

**Source.** That the Arf invariant is the `z^2` coefficient of the Conway polynomial modulo 2 is a
published result (Levine 1966 and Robertello 1965 in the spec). Neither work was read, so the function
stays in the gap list.
