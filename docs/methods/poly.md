# Methods of src/poly.rs

The sources are in `docs/bibliography/functions.toml`. No source named here was read. `LaurentPoly` holds
a lowest exponent `low`, a length `len` and at most `LAURENT_TERMS = 128` `i64` coefficients; the stored
form has no zero coefficient at either end, and the zero polynomial has length 0. `Poly2` holds `i64`
coefficients of `v^a z^b` in the window `v` in `-32..=31`, `z` in `-12..=19`.

## LaurentPoly constructors and accessors

**Definition.** These functions read or make the stored form without arithmetic.

- `zero()`: length 0. `one()`: `monomial(1, 0)`.
- `monomial(c, e)`: `c t^e`; the zero polynomial when `c = 0`.
- `is_zero()`: `len == 0`.
- `low_exponent()` and `high_exponent()`: `low` and `low + len - 1`, `None` for the zero polynomial.
- `coefficients()`: the slice of the `len` stored coefficients (from `low` up).
- `coefficient(e)`: the coefficient of `t^e`, 0 outside the stored range.

No function of this group gives an error.

## LaurentPoly::from_coefficients

**Definition.** The polynomial `sum coefficients[i] t^(low + i)`.

**What the code does.** It removes leading and trailing zero coefficients and moves `low` by the number
of leading zeros removed. `Error::InvalidInput` (argument `coefficients`) when more than 128
coefficients stay or an exponent leaves the `i32` range. All zeros give the zero polynomial.

## LaurentPoly::checked_add

**Definition.** The sum of two polynomials, coefficient by coefficient at equal exponents.

**What the code does.** An empty operand returns the other. Else it takes the lower of the two `low`
values, adds the shifted coefficient arrays in a buffer of 256 places with `i64` checked addition, and
trims the result. `Error::NoValue` for an `i64` overflow or more than 128 terms in the trimmed result.

## LaurentPoly::checked_sub

**Definition.** `self - other`, coefficient by coefficient.

**What the code does.** The same as `checked_add` with the sign `-1` on `other`; if `self` is zero it is
`other.checked_scale(-1)`. Errors as `checked_add`.

## LaurentPoly::checked_scale

**Definition.** The product of the polynomial and an integer `c`.

**What the code does.** It multiplies each coefficient by `c` with checked `i64` multiplication and
trims. `c = 0` gives the zero polynomial. `Error::NoValue` for an overflow.

## LaurentPoly::checked_mul

**Definition.** The product of two polynomials, `t^a t^b = t^(a+b)` and distribution over the sum.

**What the code does.** A zero operand gives zero. Else the schoolbook product: for each pair of
coefficients it adds `a_i b_j` at place `i + j` of a buffer of 256 places, with checked `i64` operations.
The lowest exponent is the sum of the two. The result is trimmed. `Error::NoValue` for an overflow, a
place beyond 256, or more than 128 terms after the trim.

## LaurentPoly::shifted

**Definition.** `t^k` times the polynomial: `low` grows by `k`, the coefficients do not change.

**What the code does.** Rebuilds the polynomial with `low + k`. `Error::NoValue` when the new exponents do
not fit `i32`.

## LaurentPoly::evaluate

**Definition.** The value of the polynomial at the integer `t`, as an `i128`.

**What the code does.** The zero polynomial gives 0. When `low` is negative, `t` must be 1 or -1 (else
`Error::InvalidInput`, argument `t`), because then `t^low = t^|low|`. It evaluates the stored
coefficients by Horner's rule from the highest in `i128` (checked), then multiplies by `t^|low|` (a
checked loop). `Error::NoValue` for an overflow.

## Poly2 constructors and accessors

**Definition.** These functions read or make the stored array without arithmetic.

- `zero()`: all coefficients 0. `one()`: the coefficient of `v^0 z^0` is 1.
- `coefficient(v, z)`: the stored coefficient, 0 outside the window.
- `is_zero()`: every coefficient is 0.
- `v_range()`: the least and greatest `v` exponent with a non-zero coefficient; `None` for zero.
- `z_range()`: the same for `z`.

No function of this group gives an error.

## Poly2::add_term

**Definition.** Adds `coefficient v^v_exp z^z_exp` to the polynomial.

**What the code does.** A zero coefficient changes nothing. Else the slot of the exponent pair is found;
outside the window it is `Error::NoValue`. The sum uses checked `i64` addition (`Error::NoValue` on
overflow).

## Poly2::checked_add

**Definition.** The sum of two `Poly2`, coefficient by coefficient.

**What the code does.** Copies `self` and adds each coefficient of `other` with checked `i64` addition.
`Error::NoValue` for an overflow.
