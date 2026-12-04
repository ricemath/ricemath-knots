//! The Alexander polynomial, the Conway polynomial, the determinant and Arf invariant of a knot.
//!
//! Status: implemented. Row `ALEXANDER-AND-CONWAY` writes this module and its test file
//! `tests/alexander.rs`, and sets `status: implemented` in `spec/alexander.yaml`.
//!
//! Functions to write (keep the signatures exactly; the spec file holds the formula, the
//! citations and the routes):
//!
//! ```text
//! pub const MAX_ALEXANDER_CROSSINGS: usize = 20;
//! pub fn alexander_polynomial(pd: &PdCode) -> Result<LaurentPoly, Error>
//! pub fn conway_polynomial(pd: &PdCode) -> Result<LaurentPoly, Error>
//! pub fn knot_determinant(pd: &PdCode) -> Result<u64, Error>
//! pub fn arf_invariant(pd: &PdCode) -> Result<u8, Error>
//! ```
//!
//! Input rules (all three, in this order): `pd.component_count() == 1` (a knot), else
//! `Error::InvalidInput` (`pd`); `pd.crossing_count() <= MAX_ALEXANDER_CROSSINGS`, else
//! `Error::InvalidInput` (`pd`). The unknot code gives 1 (determinant 1).
//!
//! Arcs: an arc starts at each edge that is the `under_out` of a crossing and runs along
//! `PdCode::next_edge` up to (not including) the next such edge. A knot with `n >= 1`
//! crossings has `n` arcs; number them in the order of their first label.
//!
//! The Alexander matrix (`n x n` over `Z[t]`): row `x` for crossing `x` (`PdCode::roles`):
//!
//! ```text
//! column of the arc of over_in:   + (1 - t)
//! positive crossing: column of the arc of under_in: + t,  of under_out: - 1
//! negative crossing: column of the arc of under_in: - 1,  of under_out: + t
//! (entries add when two of these arcs are the same)
//! ```
//!
//! Remove the last row and the last column; `D(t)` is the determinant of the `(m x m)` minor,
//! `m = n - 1` (1 when `n = 1`). Each entry has degree at most 1 in `t`, so `D` is a
//! polynomial of degree at most `m`. Compute it by evaluation and interpolation (no matrix of
//! polynomials, so the stack stays small):
//!
//! ```text
//! for t_k = 0, 1, ..., m: y_k = det of the integer matrix M(t_k) (fraction-free Bareiss in
//!   i128, a row swap when the pivot is 0 changes the sign; the exact division by the previous
//!   pivot); the m x m matrix of i128 is at most 19 x 19 (5.8 KB)
//! Newton divided differences on the nodes 0..=m: every division is exact in integers (the
//!   divided differences of an integer polynomial on integer nodes are integers)
//! expand the Newton form into the coefficients of t^0 .. t^m
//! ```
//!
//! Use checked arithmetic (an overflow is `Error::NoValue`). Normalize `D(t)`: multiply by
//! `+-t^k` so that the lowest exponent is minus the highest one and the value at `t = 1` is
//! `+1`. Example: the trefoil gives `t^-1 - 1 + t`.
//!
//! `conway_polynomial`: with the symmetric `D = c_0 + sum_k c_k (t^k + t^-k)` and
//! `u = z^2 + 2`, `t^k + t^-k = s_k(u)` where `s_0 = 2`, `s_1 = u`,
//! `s_k = u s_(k-1) - s_(k-2)`; the result is `c_0 + sum_k c_k s_k(z^2 + 2)`, a polynomial in
//! `z` from `z^0` up (so that `D(t) = nabla(t^(1/2) - t^(-1/2))`).
//!
//! `knot_determinant`: `|D(-1)|` (`LaurentPoly::evaluate`), as `u64`.

use crate::error::{invalid, no_value, overflow};
use crate::{Error, LaurentPoly, PdCode};

/// The maximum number of crossings accepted by the knot invariants in this module.
pub const MAX_ALEXANDER_CROSSINGS: usize = 20;
const MINOR: usize = MAX_ALEXANDER_CROSSINGS - 1;
type Matrix = [[i128; MINOR]; MINOR];

fn entry<T: Copy>(values: &[T], index: usize) -> Result<T, Error> {
    values.get(index).copied().ok_or_else(overflow)
}

fn exact_div(numerator: i128, denominator: i128) -> Result<i128, Error> {
    if numerator.checked_rem(denominator) != Some(0) {
        return Err(no_value("the determinant division is not exact"));
    }
    numerator.checked_div(denominator).ok_or_else(overflow)
}

fn determinant(mut matrix: Matrix, size: usize) -> Result<i128, Error> {
    if size == 0 {
        return Ok(1);
    }
    let (mut previous, mut sign) = (1_i128, 1_i128);
    for k in 0..size - 1 {
        let Some(pivot_row) = (k..size).find(|&i| {
            matrix
                .get(i)
                .and_then(|r| r.get(k))
                .is_some_and(|v| *v != 0)
        }) else {
            return Ok(0);
        };
        if pivot_row != k {
            matrix.swap(k, pivot_row);
            sign = sign.checked_neg().ok_or_else(overflow)?;
        }
        let top = entry(&matrix, k)?;
        let pivot = entry(&top, k)?;
        for row in matrix.iter_mut().take(size).skip(k + 1) {
            let left = entry(row, k)?;
            for (j, cell) in row.iter_mut().enumerate().take(size).skip(k + 1) {
                let a = cell.checked_mul(pivot).ok_or_else(overflow)?;
                let b = left.checked_mul(entry(&top, j)?).ok_or_else(overflow)?;
                *cell = exact_div(a.checked_sub(b).ok_or_else(overflow)?, previous)?;
            }
            *row.get_mut(k).ok_or_else(overflow)? = 0;
        }
        previous = pivot;
    }
    entry(&entry(&matrix, size - 1)?, size - 1)?
        .checked_mul(sign)
        .ok_or_else(overflow)
}

fn arcs(pd: &PdCode) -> Result<[usize; 41], Error> {
    let mut starts = [false; 41];
    for x in 0..pd.crossing_count() {
        let role = pd.roles(x).ok_or_else(overflow)?;
        *starts
            .get_mut(usize::from(role.under_out))
            .ok_or_else(overflow)? = true;
    }
    let mut result = [0; 41];
    let mut arc = 0;
    for start in 1..=2 * pd.crossing_count() {
        if !entry(&starts, start)? {
            continue;
        }
        let mut edge = u8::try_from(start).map_err(|_| overflow())?;
        loop {
            *result.get_mut(usize::from(edge)).ok_or_else(overflow)? = arc;
            edge = pd.next_edge(edge).ok_or_else(overflow)?;
            if entry(&starts, usize::from(edge))? {
                break;
            }
        }
        arc += 1;
    }
    Ok(result)
}

fn sample(pd: &PdCode, arcs: &[usize; 41], t: i128) -> Result<i128, Error> {
    let size = pd.crossing_count() - 1;
    let mut matrix = [[0_i128; MINOR]; MINOR];
    for (x, row) in matrix.iter_mut().enumerate().take(size) {
        let r = pd.roles(x).ok_or_else(overflow)?;
        let under = if r.positive { (t, -1) } else { (-1, t) };
        for (edge, value) in [
            (r.over_in, 1_i128.checked_sub(t).ok_or_else(overflow)?),
            (r.under_in, under.0),
            (r.under_out, under.1),
        ] {
            let column = entry(arcs, usize::from(edge))?;
            if column < size {
                let cell = row.get_mut(column).ok_or_else(overflow)?;
                *cell = cell.checked_add(value).ok_or_else(overflow)?;
            }
        }
    }
    determinant(matrix, size)
}

/// The symmetric Alexander polynomial `Delta(t)`, normalized by `Delta(1) = 1`.
/// Accepts one-component diagrams with at most [`MAX_ALEXANDER_CROSSINGS`] crossings.
///
/// # Usage
///
/// Use this for the exact knot polynomial in `t`.
/// Pass a validated `PdCode` with one component and 0..=20 crossings;
/// the crossing-free code represents the unknot. Links are not accepted.
/// Use `conway_polynomial` for coefficients in `z`.
///
/// # Errors
///
/// [`Error::InvalidInput`] (`pd`) for a link or more than 20 crossings.
/// [`Error::NoValue`] if checked arithmetic overflows, the Alexander minor
/// cannot be normalized, or an elimination division is not exact.
///
/// # Examples
///
/// ```
/// use ricemath_knots::{PdCode, alexander_polynomial};
/// fn main() -> Result<(), ricemath_knots::Error> {
///     assert_eq!(alexander_polynomial(&PdCode::unknot())?, ricemath_knots::LaurentPoly::one());
///     Ok(())
/// }
/// ```
///
/// # See also
///
/// [`conway_polynomial`] uses `z`; [`knot_determinant`] returns only `|Delta(-1)|`.
pub fn alexander_polynomial(pd: &PdCode) -> Result<LaurentPoly, Error> {
    if pd.component_count() != 1 {
        return Err(invalid("pd", "the diagram must be a knot"));
    }
    if pd.crossing_count() > MAX_ALEXANDER_CROSSINGS {
        return Err(invalid(
            "pd",
            "too many crossings for the Alexander polynomial",
        ));
    }
    if pd.crossing_count() == 0 {
        return Ok(LaurentPoly::one());
    }
    let size = pd.crossing_count() - 1;
    let arcs = arcs(pd)?;
    let mut differences = [0_i128; MAX_ALEXANDER_CROSSINGS];
    for (k, value) in differences.iter_mut().enumerate().take(size + 1) {
        *value = sample(pd, &arcs, i128::try_from(k).map_err(|_| overflow())?)?;
    }
    for order in 1..=size {
        for j in (order..=size).rev() {
            let numerator = entry(&differences, j)?
                .checked_sub(entry(&differences, j - 1)?)
                .ok_or_else(overflow)?;
            *differences.get_mut(j).ok_or_else(overflow)? =
                exact_div(numerator, i128::try_from(order).map_err(|_| overflow())?)?;
        }
    }
    let mut coefficients = [0_i128; MAX_ALEXANDER_CROSSINGS];
    *coefficients.get_mut(0).ok_or_else(overflow)? = entry(&differences, size)?;
    for k in (0..size).rev() {
        let mut previous = 0_i128;
        for cell in &mut coefficients {
            let old = *cell;
            let product = old
                .checked_mul(i128::try_from(k).map_err(|_| overflow())?)
                .ok_or_else(overflow)?;
            *cell = previous.checked_sub(product).ok_or_else(overflow)?;
            previous = old;
        }
        let cell = coefficients.get_mut(0).ok_or_else(overflow)?;
        *cell = cell
            .checked_add(entry(&differences, k)?)
            .ok_or_else(overflow)?;
    }
    normalize(&coefficients)
}

fn normalize(coefficients: &[i128]) -> Result<LaurentPoly, Error> {
    let first = coefficients
        .iter()
        .position(|c| *c != 0)
        .ok_or_else(overflow)?;
    let last = coefficients
        .iter()
        .rposition(|c| *c != 0)
        .ok_or_else(overflow)?;
    let sum = coefficients
        .iter()
        .try_fold(0_i128, |a, c| a.checked_add(*c))
        .ok_or_else(overflow)?;
    if !matches!(sum, -1 | 1) || (last - first) % 2 != 0 {
        return Err(no_value("the Alexander minor cannot be normalized"));
    }
    let mut out = [0_i64; MAX_ALEXANDER_CROSSINGS];
    for (cell, value) in out
        .iter_mut()
        .zip(coefficients.iter().skip(first).take(last - first + 1))
    {
        *cell =
            i64::try_from(value.checked_mul(sum).ok_or_else(overflow)?).map_err(|_| overflow())?;
    }
    let low = -i32::try_from((last - first) / 2).map_err(|_| overflow())?;
    LaurentPoly::from_coefficients(low, &out)
}

/// The Conway polynomial `nabla(z)`, where `Delta(t) = nabla(t^(1/2) - t^(-1/2))`.
/// Accepts knots with at most [`MAX_ALEXANDER_CROSSINGS`] crossings.
///
/// # Usage
///
/// Use this for the exact knot polynomial in `z = t^(1/2) - t^(-1/2)`.
/// Pass a validated `PdCode` with one component and 0..=20 crossings;
/// the crossing-free code represents the unknot. Links are not accepted.
/// Use `alexander_polynomial` for coefficients in `t`.
///
/// # Errors
///
/// [`Error::InvalidInput`] (`pd`) for a link or more than 20 crossings.
/// [`Error::NoValue`] if checked arithmetic overflows, the Alexander minor
/// cannot be normalized, or an elimination division is not exact.
/// Also returns `NoValue` if the polynomial exceeds its fixed storage.
///
/// # Examples
///
/// ```
/// use ricemath_knots::{PdCode, conway_polynomial};
/// fn main() -> Result<(), ricemath_knots::Error> {
///     assert_eq!(conway_polynomial(&PdCode::unknot())?, ricemath_knots::LaurentPoly::one());
///     Ok(())
/// }
/// ```
///
/// # See also
///
/// [`alexander_polynomial`] uses `t`; [`knot_determinant`] returns an integer invariant.
pub fn conway_polynomial(pd: &PdCode) -> Result<LaurentPoly, Error> {
    let delta = alexander_polynomial(pd)?;
    let u = LaurentPoly::from_coefficients(0, &[2, 0, 1])?;
    let mut previous = LaurentPoly::monomial(2, 0);
    let mut current = u;
    let mut result = LaurentPoly::monomial(delta.coefficient(0), 0);
    for k in 1..=delta.high_exponent().unwrap_or(0) {
        result = result.checked_add(&current.checked_scale(delta.coefficient(k))?)?;
        let next = u.checked_mul(&current)?.checked_sub(&previous)?;
        previous = current;
        current = next;
    }
    Ok(result)
}

/// The knot determinant `|Delta(-1)|` as an exact unsigned integer.
/// Accepts knots with at most [`MAX_ALEXANDER_CROSSINGS`] crossings.
///
/// # Usage
///
/// Use this for an exact integer knot invariant.
/// Pass a validated `PdCode` with one component and 0..=20 crossings;
/// the crossing-free code represents the unknot. Links are not accepted.
/// Use `alexander_polynomial` when you need its coefficients.
///
/// # Errors
///
/// [`Error::InvalidInput`] (`pd`) for a link or more than 20 crossings.
/// [`Error::NoValue`] if checked arithmetic overflows, the Alexander minor
/// cannot be normalized, or an elimination division is not exact.
/// Also returns `NoValue` if evaluation overflows or the determinant does not fit `u64`.
///
/// # Examples
///
/// ```
/// use ricemath_knots::{PdCode, knot_determinant};
/// fn main() -> Result<(), ricemath_knots::Error> {
///     assert_eq!(knot_determinant(&PdCode::unknot())?, 1);
///     Ok(())
/// }
/// ```
///
/// # See also
///
/// [`alexander_polynomial`] returns the full polynomial;
/// [`crate::fox_coloring_count`] counts colourings modulo a prime.
pub fn knot_determinant(pd: &PdCode) -> Result<u64, Error> {
    let value = alexander_polynomial(pd)?.evaluate(-1)?;
    u64::try_from(value.checked_abs().ok_or_else(overflow)?).map_err(|_| overflow())
}

/// The Arf invariant of a knot, the Conway coefficient of `z^2` modulo 2.
/// Accepts knots with at most [`MAX_ALEXANDER_CROSSINGS`] crossings.
///
/// # Usage
///
/// Use this for the Arf invariant of a knot diagram, including the unknot.
///
/// # Errors
///
/// Returns the same errors as [`conway_polynomial`].
///
/// # Examples
///
/// ```
/// use ricemath_knots::PdCode;
/// use ricemath_knots::alexander::arf_invariant;
/// assert_eq!(arf_invariant(&PdCode::unknot()), Ok(0));
/// ```
///
/// # See also
///
/// [`conway_polynomial`] gives the full polynomial; [`knot_determinant`] gives its value at `-1`.
pub fn arf_invariant(pd: &PdCode) -> Result<u8, Error> {
    let coefficient = conway_polynomial(pd)?.coefficient(2).rem_euclid(2);
    u8::try_from(coefficient).map_err(|_| overflow())
}

#[cfg(test)]
mod mutant_tests {
    use super::{MINOR, determinant, normalize};
    use crate::LaurentPoly;

    #[test]
    fn identity_minor_preserves_pivots() {
        let mut matrix = [[0_i128; MINOR]; MINOR];
        for (i, row) in matrix.iter_mut().enumerate() {
            *row.get_mut(i).unwrap() = 1;
        }
        assert_eq!(determinant(matrix, MINOR).unwrap(), 1);
    }

    #[test]
    fn normalization_discards_monomial_factors() {
        let expected = LaurentPoly::from_coefficients(-1, &[1, -1, 1]).unwrap();
        assert_eq!(normalize(&[0, 0, -1, 1, -1, 0]).unwrap(), expected);
        assert_eq!(normalize(&[0, 0, 1]).unwrap(), LaurentPoly::one());
        assert!(normalize(&[1, 1, 1]).is_err());
        assert!(normalize(&[2, -1]).is_err());
    }

    #[test]
    fn dense_minor_and_shifted_normalization() {
        // The tridiagonal 3 by 3 determinant is 2*(4-1)-2 = 4.
        let mut matrix = [[0_i128; MINOR]; MINOR];
        for (row, values) in matrix.iter_mut().zip([[2, 1, 0], [1, 2, 1], [0, 1, 2]]) {
            for (cell, value) in row.iter_mut().zip(values) {
                *cell = value;
            }
        }
        assert_eq!(determinant(matrix, 3), Ok(4));
        assert_eq!(determinant(matrix, 0), Ok(1));
        assert_eq!(determinant(matrix, 1), Ok(2));
        let expected = LaurentPoly::from_coefficients(-1, &[2, -3, 2]).unwrap();
        assert_eq!(normalize(&[0, 2, -3, 2, 0]), Ok(expected));
    }

}
