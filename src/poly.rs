//! The exact result types: [`LaurentPoly`] (one variable, `i64` coefficients) and [`Poly2`]
//! (two variables, `i64` coefficients, a fixed exponent window).
//!
//! Design point C5 (`PLAN.md`). Both are fixed arrays (no allocation) and `Copy`. Every
//! operation is checked: an overflow or a result outside the storage is `Error::NoValue`,
//! never a wrong value.

use crate::error::{Error, invalid, no_value, overflow};

/// The most terms (from the lowest to the highest exponent) that a [`LaurentPoly`] holds.
pub const LAURENT_TERMS: usize = 128;

/// The smallest `v` exponent that a [`Poly2`] holds.
pub const POLY2_V_MIN: i32 = -32;
/// The largest `v` exponent that a [`Poly2`] holds.
pub const POLY2_V_MAX: i32 = 31;
/// The smallest `z` exponent that a [`Poly2`] holds.
pub const POLY2_Z_MIN: i32 = -12;
/// The largest `z` exponent that a [`Poly2`] holds.
pub const POLY2_Z_MAX: i32 = 19;

const V_TERMS: usize = 64;
const Z_TERMS: usize = 32;
const WIDE: usize = 2 * LAURENT_TERMS;

fn too_long() -> Error {
    no_value("the polynomial has more terms than LAURENT_TERMS")
}

/// A Laurent polynomial `sum c_e x^e` with `i64` coefficients, at most [`LAURENT_TERMS`]
/// terms from its lowest to its highest exponent.
///
/// The variable is named by the function that returns it (for example `A` for the Kauffman
/// bracket, `t^(1/2)` for the Jones polynomial). Two equal polynomials compare equal.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct LaurentPoly {
    low: i32,
    len: usize,
    coeffs: [i64; LAURENT_TERMS],
}

impl LaurentPoly {
    /// The zero polynomial.
    #[must_use]
    pub const fn zero() -> Self {
        Self {
            low: 0,
            len: 0,
            coeffs: [0; LAURENT_TERMS],
        }
    }

    /// The constant 1.
    #[must_use]
    pub fn one() -> Self {
        Self::monomial(1, 0)
    }

    /// The monomial `coefficient x^exponent` (zero when `coefficient` is 0).
    #[must_use]
    pub fn monomial(coefficient: i64, exponent: i32) -> Self {
        let mut p = Self::zero();
        if coefficient != 0 {
            p.coeffs[0] = coefficient;
            p.len = 1;
            p.low = exponent;
        }
        p
    }

    /// The polynomial `sum_i coefficients[i] x^(low + i)`; zeros at both ends are dropped.
    ///
    /// # Errors
    ///
    /// `Error::InvalidInput` (`coefficients`) when more than [`LAURENT_TERMS`] terms are left
    /// after the zeros at both ends are dropped, or when an exponent does not fit `i32`.
    pub fn from_coefficients(low: i32, coefficients: &[i64]) -> Result<Self, Error> {
        build(i64::from(low), coefficients)
            .map_err(|_| invalid("coefficients", "too many terms or an exponent above i32"))
    }

    /// True for the zero polynomial.
    #[must_use]
    pub const fn is_zero(&self) -> bool {
        self.len == 0
    }

    /// The lowest exponent with a nonzero coefficient (`None` for zero).
    #[must_use]
    pub fn low_exponent(&self) -> Option<i32> {
        (self.len > 0).then_some(self.low)
    }

    /// The highest exponent with a nonzero coefficient (`None` for zero).
    #[must_use]
    pub fn high_exponent(&self) -> Option<i32> {
        let span = i32::try_from(self.len).ok()?;
        (self.len > 0).then(|| self.low + span - 1)
    }

    /// The coefficients from the lowest to the highest exponent (empty for zero).
    #[must_use]
    pub fn coefficients(&self) -> &[i64] {
        self.coeffs.get(..self.len).unwrap_or(&[])
    }

    /// The coefficient of `x^exponent`.
    #[must_use]
    pub fn coefficient(&self, exponent: i32) -> i64 {
        let at = i64::from(exponent) - i64::from(self.low);
        usize::try_from(at)
            .ok()
            .and_then(|i| self.coefficients().get(i).copied())
            .unwrap_or(0)
    }

    /// `self + other`.
    ///
    /// # Errors
    ///
    /// `Error::NoValue` on an overflow or when the sum has more than [`LAURENT_TERMS`] terms.
    pub fn checked_add(&self, other: &Self) -> Result<Self, Error> {
        combine(self, other, 1)
    }

    /// `self - other`.
    ///
    /// # Errors
    ///
    /// `Error::NoValue` on an overflow or when the difference has more than
    /// [`LAURENT_TERMS`] terms.
    pub fn checked_sub(&self, other: &Self) -> Result<Self, Error> {
        combine(self, other, -1)
    }

    /// `c * self`.
    ///
    /// # Errors
    ///
    /// `Error::NoValue` on an overflow.
    pub fn checked_scale(&self, c: i64) -> Result<Self, Error> {
        let mut out = [0_i64; LAURENT_TERMS];
        for (o, a) in out.iter_mut().zip(self.coefficients()) {
            *o = a.checked_mul(c).ok_or_else(overflow)?;
        }
        build(i64::from(self.low), out.get(..self.len).unwrap_or(&[]))
    }

    /// `self * other`.
    ///
    /// # Errors
    ///
    /// `Error::NoValue` on an overflow or when the product has more than [`LAURENT_TERMS`]
    /// terms.
    pub fn checked_mul(&self, other: &Self) -> Result<Self, Error> {
        if self.is_zero() || other.is_zero() {
            return Ok(Self::zero());
        }
        let mut out = [0_i64; WIDE];
        for (i, a) in self.coefficients().iter().enumerate() {
            for (j, b) in other.coefficients().iter().enumerate() {
                let slot = out.get_mut(i + j).ok_or_else(too_long)?;
                let t = a.checked_mul(*b).ok_or_else(overflow)?;
                *slot = slot.checked_add(t).ok_or_else(overflow)?;
            }
        }
        let used = self.len + other.len - 1;
        build(
            i64::from(self.low) + i64::from(other.low),
            out.get(..used).unwrap_or(&[]),
        )
    }

    /// `x^k * self`.
    ///
    /// # Errors
    ///
    /// `Error::NoValue` when an exponent does not fit `i32`.
    pub fn shifted(&self, k: i32) -> Result<Self, Error> {
        build(i64::from(self.low) + i64::from(k), self.coefficients())
    }

    /// The value at the integer `t`.
    ///
    /// # Errors
    ///
    /// `Error::InvalidInput` (`t`) when the polynomial has a negative exponent and `t` is not
    /// 1 or -1; `Error::NoValue` on an overflow of `i128`.
    pub fn evaluate(&self, t: i64) -> Result<i128, Error> {
        if self.is_zero() {
            return Ok(0);
        }
        if self.low < 0 && t != 1 && t != -1 {
            return Err(invalid("t", "a negative exponent needs t = 1 or t = -1"));
        }
        let t = i128::from(t);
        let mut acc = 0_i128;
        for c in self.coefficients().iter().rev() {
            acc = acc
                .checked_mul(t)
                .and_then(|v| v.checked_add(i128::from(*c)))
                .ok_or_else(overflow)?;
        }
        let mut factor = 1_i128;
        for _ in 0..self.low.unsigned_abs() {
            factor = factor.checked_mul(t).ok_or_else(overflow)?;
        }
        // t = 1 or -1 when low < 0: t^low = t^|low|.
        acc.checked_mul(factor).ok_or_else(overflow)
    }
}

impl Default for LaurentPoly {
    fn default() -> Self {
        Self::zero()
    }
}

/// The polynomial `sum raw[i] x^(low + i)`, trimmed; `NoValue` when it does not fit.
fn build(low: i64, raw: &[i64]) -> Result<LaurentPoly, Error> {
    let Some(first) = raw.iter().position(|c| *c != 0) else {
        return Ok(LaurentPoly::zero());
    };
    let last = raw.iter().rposition(|c| *c != 0).unwrap_or(first);
    let body = raw.get(first..=last).unwrap_or(&[]);
    if body.len() > LAURENT_TERMS {
        return Err(too_long());
    }
    let start = i64::try_from(first).map_err(|_| too_long())?;
    let end = i64::try_from(last).map_err(|_| too_long())?;
    let low = i32::try_from(low + start).map_err(|_| too_long())?;
    i32::try_from(i64::from(low) + end - start).map_err(|_| too_long())?;
    let mut p = LaurentPoly::zero();
    p.low = low;
    p.len = body.len();
    for (o, c) in p.coeffs.iter_mut().zip(body) {
        *o = *c;
    }
    Ok(p)
}

/// `a + sign * b`.
fn combine(a: &LaurentPoly, b: &LaurentPoly, sign: i64) -> Result<LaurentPoly, Error> {
    if b.is_zero() {
        return Ok(*a);
    }
    if a.is_zero() {
        return b.checked_scale(sign);
    }
    let low = i64::from(a.low.min(b.low));
    let mut out = [0_i64; WIDE];
    let mut used = 0_usize;
    for (p, s) in [(a, 1_i64), (b, sign)] {
        let offset = usize::try_from(i64::from(p.low) - low).map_err(|_| too_long())?;
        for (i, c) in p.coefficients().iter().enumerate() {
            let slot = out.get_mut(offset + i).ok_or_else(too_long)?;
            let t = c.checked_mul(s).ok_or_else(overflow)?;
            *slot = slot.checked_add(t).ok_or_else(overflow)?;
            used = used.max(offset + i + 1);
        }
    }
    build(low, out.get(..used).unwrap_or(&[]))
}

/// A polynomial `sum c_(a,b) v^a z^b` in two variables with `i64` coefficients; the exponents
/// lie in the window [`POLY2_V_MIN`]..=[`POLY2_V_MAX`] and [`POLY2_Z_MIN`]..=[`POLY2_Z_MAX`].
///
/// The HOMFLY-PT polynomial comes back in this type. It is 16 KB: pass it by reference.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Poly2 {
    coeffs: [[i64; Z_TERMS]; V_TERMS],
}

impl Poly2 {
    /// The zero polynomial.
    #[must_use]
    pub const fn zero() -> Self {
        Self {
            coeffs: [[0; Z_TERMS]; V_TERMS],
        }
    }

    /// The constant 1.
    #[must_use]
    pub fn one() -> Self {
        let mut p = Self::zero();
        if let Some(c) = p.slot_mut(0, 0) {
            *c = 1;
        }
        p
    }

    fn index(v: i32, z: i32) -> Option<(usize, usize)> {
        let i = usize::try_from(i64::from(v) - i64::from(POLY2_V_MIN)).ok()?;
        let j = usize::try_from(i64::from(z) - i64::from(POLY2_Z_MIN)).ok()?;
        (i < V_TERMS && j < Z_TERMS).then_some((i, j))
    }

    fn slot_mut(&mut self, v: i32, z: i32) -> Option<&mut i64> {
        let (i, j) = Self::index(v, z)?;
        self.coeffs.get_mut(i)?.get_mut(j)
    }

    /// Adds `coefficient v^v_exp z^z_exp`.
    ///
    /// # Errors
    ///
    /// `Error::NoValue` on an overflow or when an exponent is outside the window.
    pub fn add_term(&mut self, coefficient: i64, v_exp: i32, z_exp: i32) -> Result<(), Error> {
        if coefficient == 0 {
            return Ok(());
        }
        let slot = self
            .slot_mut(v_exp, z_exp)
            .ok_or_else(|| no_value("an exponent is outside the window of Poly2"))?;
        *slot = slot.checked_add(coefficient).ok_or_else(overflow)?;
        Ok(())
    }

    /// `self + other`.
    ///
    /// # Errors
    ///
    /// `Error::NoValue` on an overflow.
    pub fn checked_add(&self, other: &Self) -> Result<Self, Error> {
        let mut out = *self;
        for (row, orow) in out.coeffs.iter_mut().zip(&other.coeffs) {
            for (c, o) in row.iter_mut().zip(orow) {
                *c = c.checked_add(*o).ok_or_else(overflow)?;
            }
        }
        Ok(out)
    }

    /// The coefficient of `v^v_exp z^z_exp` (0 outside the window).
    #[must_use]
    pub fn coefficient(&self, v_exp: i32, z_exp: i32) -> i64 {
        Self::index(v_exp, z_exp)
            .and_then(|(i, j)| self.coeffs.get(i)?.get(j).copied())
            .unwrap_or(0)
    }

    /// True for the zero polynomial.
    #[must_use]
    pub fn is_zero(&self) -> bool {
        self.coeffs.iter().flatten().all(|c| *c == 0)
    }

    /// The lowest and the highest `v` exponent with a nonzero coefficient (`None` for zero).
    #[must_use]
    pub fn v_range(&self) -> Option<(i32, i32)> {
        let used = |row: &[i64; Z_TERMS]| row.iter().any(|c| *c != 0);
        let lo = self.coeffs.iter().position(used)?;
        let hi = self.coeffs.iter().rposition(used)?;
        Some((offset(POLY2_V_MIN, lo)?, offset(POLY2_V_MIN, hi)?))
    }

    /// The lowest and the highest `z` exponent with a nonzero coefficient (`None` for zero).
    #[must_use]
    pub fn z_range(&self) -> Option<(i32, i32)> {
        let used = |j: &usize| {
            self.coeffs
                .iter()
                .any(|row| row.get(*j).is_some_and(|c| *c != 0))
        };
        let lo = (0..Z_TERMS).find(used)?;
        let hi = (0..Z_TERMS).rev().find(used)?;
        Some((offset(POLY2_Z_MIN, lo)?, offset(POLY2_Z_MIN, hi)?))
    }
}

impl Default for Poly2 {
    fn default() -> Self {
        Self::zero()
    }
}

fn offset(min: i32, i: usize) -> Option<i32> {
    min.checked_add(i32::try_from(i).ok()?)
}

#[cfg(test)]
mod tests {
    use super::{LaurentPoly, POLY2_V_MAX, POLY2_Z_MIN, Poly2};
    use crate::Error;

    fn lp(low: i32, c: &[i64]) -> LaurentPoly {
        LaurentPoly::from_coefficients(low, c).unwrap()
    }

    #[test]
    fn laurent_arithmetic() {
        let a = lp(-1, &[1, -1, 1]);
        let b = lp(0, &[0, 2]);
        assert_eq!(a.checked_add(&b).unwrap(), lp(-1, &[1, -1, 3]));
        assert_eq!(a.checked_sub(&a).unwrap(), LaurentPoly::zero());
        assert_eq!(a.checked_mul(&b).unwrap(), lp(0, &[2, -2, 2]));
        assert_eq!(a.checked_scale(-3).unwrap(), lp(-1, &[-3, 3, -3]));
        assert_eq!(a.shifted(2).unwrap().low_exponent(), Some(1));
        assert_eq!(a.high_exponent(), Some(1));
        assert_eq!(a.coefficient(0), -1);
        assert_eq!(a.coefficient(7), 0);
        assert_eq!(a.evaluate(-1), Ok(-3));
        assert_eq!(b.evaluate(3), Ok(6));
        assert!(matches!(
            a.evaluate(2),
            Err(Error::InvalidInput { name: "t", .. })
        ));
        assert_eq!(lp(3, &[0, 0, 5, 0]), LaurentPoly::monomial(5, 5));
        assert!(LaurentPoly::monomial(0, 9).is_zero());
        assert_eq!(LaurentPoly::one().coefficients(), &[1]);
        assert_eq!(LaurentPoly::default(), LaurentPoly::zero());
    }

    #[test]
    fn laurent_limits() {
        let big = LaurentPoly::monomial(i64::MAX, 0);
        assert!(matches!(big.checked_add(&big), Err(Error::NoValue { .. })));
        let wide = [1_i64; 129];
        assert!(LaurentPoly::from_coefficients(0, &wide).is_err());
        let half = lp(0, &[1; 100]);
        assert!(matches!(
            half.checked_mul(&half),
            Err(Error::NoValue { .. })
        ));
        let far = LaurentPoly::monomial(1, 200);
        assert!(matches!(
            LaurentPoly::one().checked_add(&far),
            Err(Error::NoValue { .. })
        ));
        assert!(LaurentPoly::monomial(1, i32::MAX).shifted(1).is_err());
    }

    #[test]
    fn poly2() {
        let mut p = Poly2::zero();
        assert!(p.is_zero() && p.v_range().is_none() && p.z_range().is_none());
        p.add_term(2, 3, -1).unwrap();
        p.add_term(-1, -2, 4).unwrap();
        assert_eq!(p.coefficient(3, -1), 2);
        assert_eq!(p.v_range(), Some((-2, 3)));
        assert_eq!(p.z_range(), Some((-1, 4)));
        let q = p.checked_add(&Poly2::one()).unwrap();
        assert_eq!(q.coefficient(0, 0), 1);
        assert!(p.add_term(1, POLY2_V_MAX + 1, 0).is_err());
        assert!(p.add_term(1, 0, POLY2_Z_MIN - 1).is_err());
        assert!(p.add_term(i64::MAX, 3, -1).is_err());
        assert_eq!(Poly2::default(), Poly2::zero());
    }
}
