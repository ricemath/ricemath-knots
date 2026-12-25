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
//! p = 2^61 - 1 (a prime); every step below is exact arithmetic modulo p
//! for t_k = 0, 1, ..., m: y_k = det of M(t_k) mod p (Gaussian elimination mod p, a row swap
//!   when the pivot is 0 changes the sign, the inverse of a pivot is pivot^(p-2) mod p); the
//!   m x m matrix of u128 is at most 19 x 19 (5.8 KB)
//! Newton divided differences on the nodes 0..=m mod p (division by the node gap `order`
//!   is a multiplication by its inverse mod p)
//! expand the Newton form into the coefficients of t^0 .. t^m mod p
//! lift each coefficient c to the integer in (-p/2, p/2): the sum of the absolute values of
//!   the coefficients of D is at most the product of the row sums of the absolute values of
//!   the coefficients of the entries, so at most 4^m <= 4^19 < p/2, and the lift is exact
//! ```
//!
//! Use checked conversions (an overflow is `Error::NoValue`). Normalize `D(t)`: multiply by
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
type Matrix = [[u128; MINOR]; MINOR];
/// The prime modulus `2^61 - 1` of the exact evaluation and interpolation.
const P: u128 = (1 << 61) - 1;

fn entry<T: Copy>(values: &[T], index: usize) -> Result<T, Error> {
    values.get(index).copied().ok_or_else(overflow)
}

fn mul(a: u128, b: u128) -> u128 {
    a * b % P
}

fn sub(a: u128, b: u128) -> u128 {
    (a + P - b % P) % P
}

fn inverse(value: u128) -> u128 {
    let (mut base, mut exponent, mut result) = (value % P, P - 2, 1);
    while exponent > 0 {
        if exponent & 1 == 1 {
            result = mul(result, base);
        }
        base = mul(base, base);
        exponent >>= 1;
    }
    result
}

fn lift(value: u128) -> Result<i128, Error> {
    let p = i128::try_from(P).map_err(|_| overflow())?;
    let v = i128::try_from(value % P).map_err(|_| overflow())?;
    Ok(if v > p / 2 { v - p } else { v })
}

fn determinant(mut matrix: Matrix, size: usize) -> Result<u128, Error> {
    let mut result = 1_u128;
    for k in 0..size {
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
            result = sub(0, result);
        }
        let top = entry(&matrix, k)?;
        let pivot = entry(&top, k)?;
        result = mul(result, pivot);
        let scale = inverse(pivot);
        for row in matrix.iter_mut().take(size).skip(k + 1) {
            let factor = mul(entry(row, k)?, scale);
            for (j, cell) in row.iter_mut().enumerate().take(size).skip(k) {
                *cell = sub(*cell, mul(factor, entry(&top, j)?));
            }
        }
    }
    Ok(result)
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

fn sample(pd: &PdCode, arcs: &[usize; 41], t: u128) -> Result<u128, Error> {
    let size = pd.crossing_count() - 1;
    let mut matrix = [[0_u128; MINOR]; MINOR];
    for (x, row) in matrix.iter_mut().enumerate().take(size) {
        let r = pd.roles(x).ok_or_else(overflow)?;
        let under = if r.positive { (t, P - 1) } else { (P - 1, t) };
        for (edge, value) in [
            (r.over_in, sub(1, t)),
            (r.under_in, under.0),
            (r.under_out, under.1),
        ] {
            let column = entry(arcs, usize::from(edge))?;
            if column < size {
                let cell = row.get_mut(column).ok_or_else(overflow)?;
                *cell = (*cell + value) % P;
            }
        }
    }
    determinant(matrix, size)
}

/// Gives you the Alexander polynomial, a formula that is the same for the same knot. You need
/// it to tell two knots apart.
///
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
/// cannot be normalized.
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
/// # How it fits
///
/// It is the base of [`conway_polynomial`],
/// [`knot_determinant`] and [`arf_invariant`].
/// It sees less than [`jones_polynomial`](crate::jones_polynomial) and
/// [`homfly_polynomial`](crate::homfly_polynomial) for many knots, but it is fast and works up
/// to 20 crossings. Make the diagram with [`PdCode::new`](crate::PdCode::new) or
/// [`braid_closure`](crate::braid_closure). Read more on Wikipedia: [Alexander
/// polynomial](https://en.wikipedia.org/wiki/Alexander_polynomial).
///
/// # See also
///
/// [`conway_polynomial`] uses `z`; [`knot_determinant`] returns only `|Delta(-1)|`.
///
/// # References
///
/// - Method: `docs/methods/alexander.md#alexander_polynomial`; kind published.
/// - Alexander, J. W. (1928). Topological invariants of knots and links. Transactions of the American Mathematical Society 30(2), 275-306. doi:10.1090/s0002-9947-1928-1501429-1 Role: formula; locator: missing; not read (publication data only).
/// - Lickorish, W. B. R. (1997). An Introduction to Knot Theory. Graduate Texts in Mathematics. doi:10.1007/978-1-4612-0691-0 Role: see-also; locator: missing; not read (publication data only).
/// - Burau, W. (1935). Über Zopfgruppen und gleichsinnig verdrillte Verkettungen. Abhandlungen aus dem Mathematischen Seminar der Universität Hamburg 11(1), 179-186. doi:10.1007/bf02940722 Role: see-also; locator: missing; not read (publication data only).
/// - Note: The spec names Burau with the year 1936; the register gives 1935, which is used here. The code finds the minor by interpolation modulo a prime, not by a Burau matrix.
/// - Gap: source not read (read none, locator missing): alexander1928, lickorish1997, burau1935.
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
    let mut differences = [0_u128; MAX_ALEXANDER_CROSSINGS];
    for (k, value) in differences.iter_mut().enumerate().take(size + 1) {
        *value = sample(pd, &arcs, u128::try_from(k).map_err(|_| overflow())?)?;
    }
    for order in 1..=size {
        let scale = inverse(u128::try_from(order).map_err(|_| overflow())?);
        for j in (order..=size).rev() {
            let gap = sub(entry(&differences, j)?, entry(&differences, j - 1)?);
            *differences.get_mut(j).ok_or_else(overflow)? = mul(gap, scale);
        }
    }
    let mut modular = [0_u128; MAX_ALEXANDER_CROSSINGS];
    *modular.get_mut(0).ok_or_else(overflow)? = entry(&differences, size)?;
    for k in (0..size).rev() {
        let node = u128::try_from(k).map_err(|_| overflow())?;
        let mut previous = 0_u128;
        for cell in &mut modular {
            let old = *cell;
            *cell = sub(previous, mul(old, node));
            previous = old;
        }
        let cell = modular.get_mut(0).ok_or_else(overflow)?;
        *cell = (*cell + entry(&differences, k)?) % P;
    }
    let mut coefficients = [0_i128; MAX_ALEXANDER_CROSSINGS];
    for (cell, value) in coefficients.iter_mut().zip(modular) {
        *cell = lift(value)?;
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

/// Gives you the Conway polynomial, the same knot formula in another letter. You need it when
/// you want small whole numbers in front of the powers of `z`.
///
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
/// cannot be normalized.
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
/// # How it fits
///
/// It calls [`alexander_polynomial`] first.
/// [`arf_invariant`] reads one coefficient of it. For a single number,
/// use [`knot_determinant`]. Read more on Wikipedia: [Alexander
/// polynomial](https://en.wikipedia.org/wiki/Alexander_polynomial).
///
/// # See also
///
/// [`alexander_polynomial`] uses `t`; [`knot_determinant`] returns an integer invariant.
///
/// # References
///
/// - Method: `docs/methods/alexander.md#conway_polynomial`; kind published.
/// - Conway, J. H. (1970). An enumeration of knots and links, and some of their algebraic properties. Role: formula; locator: missing; not read (publication data only).
/// - Alexander, J. W. (1928). Topological invariants of knots and links. Transactions of the American Mathematical Society 30(2), 275-306. doi:10.1090/s0002-9947-1928-1501429-1 Role: see-also; locator: missing; not read (publication data only).
/// - Note: The code reads only the coefficients of t^k for k >= 0 of the Alexander polynomial, so it relies on the symmetry of that polynomial. The row does not prove the symmetry.
/// - Gap: source not read (read none, locator missing): conway1970, alexander1928.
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

/// Gives you one whole number of a knot. You need it as a quick test: different numbers mean
/// different knots.
///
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
/// cannot be normalized.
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
/// # How it fits
///
/// It uses [`alexander_polynomial`]. A related count for the
/// trefoil is the number of Fox 3-colourings in
/// [`fox_coloring_count`](crate::fox_coloring_count) (9, with 3 of them using one colour).
///
/// # See also
///
/// [`alexander_polynomial`] returns the full polynomial;
/// [`crate::fox_coloring_count`] counts colourings modulo a prime.
///
/// # References
///
/// - Method: `docs/methods/alexander.md#knot_determinant`; kind definition.
/// - Lickorish, W. B. R. (1997). An Introduction to Knot Theory. Graduate Texts in Mathematics. doi:10.1007/978-1-4612-0691-0 Role: see-also; locator: missing; not read (publication data only).
/// - Complete: the register has no gap for this function.
pub fn knot_determinant(pd: &PdCode) -> Result<u64, Error> {
    let value = alexander_polynomial(pd)?.evaluate(-1)?;
    u64::try_from(value.checked_abs().ok_or_else(overflow)?).map_err(|_| overflow())
}

/// Tells you the Arf invariant of a knot: 0 or 1. You need it to tell apart some knots that
/// other numbers do not separate.
///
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
/// # How it fits
///
/// It reads the output of [`conway_polynomial`]. It takes only two
/// values, so use it together with [`knot_determinant`] and the
/// polynomials. Read more on Wikipedia: [Arf invariant of a
/// knot](https://en.wikipedia.org/wiki/Arf_invariant_of_a_knot).
///
/// # See also
///
/// [`conway_polynomial`] gives the full polynomial; [`knot_determinant`] gives its value at `-1`.
///
/// # References
///
/// - Method: `docs/methods/alexander.md#arf_invariant`; kind published.
/// - Robertello, R. A. (1965). An invariant of knot cobordism. Communications on Pure and Applied Mathematics 18(3), 543-555. doi:10.1002/cpa.3160180309 Role: formula; locator: missing; not read (publication data only).
/// - Levine, J. (1966). Polynomial Invariants of Knots of Codimension Two. The Annals of Mathematics 84(3), 537. doi:10.2307/1970459 Role: formula; locator: missing; not read (publication data only).
/// - Note: The code takes the z^2 coefficient of the Conway polynomial modulo 2. The spec also gives Levine's rule on the value of the Alexander polynomial at -1 modulo 8; the code does not use it. The spec names the Levine paper as 'Polynomial invariants of knots of higher genus'; the register title is used here.
/// - Gap: source not read (read none, locator missing): robertello1965, levine1966.
pub fn arf_invariant(pd: &PdCode) -> Result<u8, Error> {
    let coefficient = conway_polynomial(pd)?.coefficient(2).rem_euclid(2);
    u8::try_from(coefficient).map_err(|_| overflow())
}

#[cfg(test)]
mod mutant_tests {
    use super::{MINOR, P, determinant, inverse, lift, mul, normalize, sub};
    use crate::LaurentPoly;

    #[test]
    fn identity_minor_preserves_pivots() {
        let mut matrix = [[0_u128; MINOR]; MINOR];
        for (i, row) in matrix.iter_mut().enumerate() {
            *row.get_mut(i).unwrap() = 1;
        }
        assert_eq!(determinant(matrix, MINOR).unwrap(), 1);
    }

    #[test]
    fn swapped_minor_changes_sign() {
        // Given a minor whose first pivot is 0, the row swap negates the determinant.
        let mut matrix = [[0_u128; MINOR]; MINOR];
        *matrix.first_mut().unwrap().get_mut(1).unwrap() = 2;
        *matrix.get_mut(1).unwrap().first_mut().unwrap() = 3;
        assert_eq!(lift(determinant(matrix, 2).unwrap()), Ok(-6));
        assert_eq!(lift(P - 5), Ok(-5));
        assert_eq!(lift(5), Ok(5));
    }

    #[test]
    fn lift_boundary_is_half_the_modulus() {
        // Given P odd, residues 0..=P/2 stay positive and P/2 + 1 is the first negative one.
        let half = i128::try_from(P / 2).unwrap();
        assert_eq!(lift(P / 2), Ok(half));
        assert_eq!(lift(P / 2 + 1), Ok(-half));
        assert_eq!(lift(P), Ok(0));
    }

    #[test]
    fn residue_helpers_accept_unreduced_operands() {
        // Given operands at or above P, `sub` and `inverse` reduce them first: 1 - 4 = -3 and
        // 2 * 2^-1 = 1 modulo P.
        assert_eq!(sub(1, 3 * P + 4), P - 3);
        assert_eq!(mul(inverse((P << 20) + 2), 2), 1);
    }

    #[test]
    fn normalization_discards_monomial_factors() {
        let expected = LaurentPoly::from_coefficients(-1, &[1, -1, 1]).unwrap();
        assert_eq!(normalize(&[0, 0, -1, 1, -1, 0]).unwrap(), expected);
        assert_eq!(normalize(&[0, 0, 1]).unwrap(), LaurentPoly::one());
        assert!(normalize(&[1, 1, 1]).is_err());
        assert!(normalize(&[2, -1]).is_err());
    }
}
