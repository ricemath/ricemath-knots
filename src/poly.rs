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
    ///
    /// # Usage
    ///
    /// Use as an additive identity or an empty accumulator. Use [`Self::one`] for
    /// a multiplicative identity. Zero has no exponent bounds and no coefficients;
    /// it is not stored as a single zero coefficient.
    ///
    /// # Examples
    ///
    /// ```
    /// use ricemath_knots::LaurentPoly;
    /// assert!(LaurentPoly::zero().is_zero());
    /// ```
    ///
    /// # See also
    ///
    /// - [`Self::one`]: the multiplicative identity.
    /// - [`Self::is_zero`]: test an existing polynomial.
    ///
    /// # References
    ///
    /// - Method: `docs/methods/poly.md#laurentpoly-constructors-and-accessors`; kind definition.
    /// - Complete: the register has no gap for this function.
    #[must_use]
    pub const fn zero() -> Self {
        Self {
            low: 0,
            len: 0,
            coeffs: [0; LAURENT_TERMS],
        }
    }

    /// The constant 1.
    ///
    /// # Usage
    ///
    /// Use as a multiplicative identity. Use [`Self::zero`] for an additive
    /// identity or [`Self::monomial`] for another coefficient or exponent.
    /// This constant has exponent zero, not exponent one.
    ///
    /// # Examples
    ///
    /// ```
    /// use ricemath_knots::LaurentPoly;
    /// assert_eq!(LaurentPoly::one().coefficient(0), 1);
    /// ```
    ///
    /// # See also
    ///
    /// - [`Self::zero`]: the additive identity.
    /// - [`Self::monomial`]: choose a coefficient and exponent.
    ///
    /// # References
    ///
    /// - Method: `docs/methods/poly.md#laurentpoly-constructors-and-accessors`; kind definition.
    /// - Complete: the register has no gap for this function.
    #[must_use]
    pub fn one() -> Self {
        Self::monomial(1, 0)
    }

    /// The monomial `coefficient x^exponent` (zero when `coefficient` is 0).
    ///
    /// # Usage
    ///
    /// Use for a single term; use [`Self::from_coefficients`] for several powers.
    /// The coefficient accepts any `i64` and the dimensionless exponent any `i32`,
    /// including negative powers. A zero coefficient discards the exponent.
    /// The variable has the meaning assigned by the invariant that uses it.
    ///
    /// # Examples
    ///
    /// ```
    /// use ricemath_knots::LaurentPoly;
    /// let term = LaurentPoly::monomial(3, -2);
    /// assert_eq!(term.coefficient(-2), 3);
    /// ```
    ///
    /// # See also
    ///
    /// - [`Self::from_coefficients`]: construct consecutive powers.
    /// - [`Self::one`]: construct the constant one.
    ///
    /// # References
    ///
    /// - Method: `docs/methods/poly.md#laurentpoly-constructors-and-accessors`; kind definition.
    /// - Complete: the register has no gap for this function.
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
    /// # Usage
    ///
    /// Use for coefficients ordered by increasing power; use [`Self::monomial`]
    /// for one term. `low` is an `i32` dimensionless exponent and each coefficient
    /// is an `i64`. After trimming, the exponent span must fit [`LAURENT_TERMS`]
    /// slots and every remaining exponent must fit `i32`. Interior zeros occupy
    /// slots; an empty or all-zero slice gives zero with no exponent bounds.
    ///
    /// # Errors
    ///
    /// [`Error::InvalidInput`] (`coefficients`) when more than [`LAURENT_TERMS`]
    /// slots remain after trimming, or a remaining exponent does not fit `i32`.
    ///
    /// # Examples
    ///
    /// ```
    /// use ricemath_knots::LaurentPoly;
    /// let p = LaurentPoly::from_coefficients(-2, &[0, 3, 0, 2, 0]).unwrap();
    /// assert_eq!(p.low_exponent(), Some(-1));
    /// assert_eq!(p.coefficients(), &[3, 0, 2]);
    /// ```
    ///
    /// # See also
    ///
    /// - [`Self::monomial`]: construct a single term.
    /// - [`Self::coefficients`]: read the trimmed coefficient slice.
    ///
    /// # References
    ///
    /// - Method: `docs/methods/poly.md#laurentpolyfrom_coefficients`; kind definition.
    /// - Complete: the register has no gap for this function.
    pub fn from_coefficients(low: i32, coefficients: &[i64]) -> Result<Self, Error> {
        build(i64::from(low), coefficients)
            .map_err(|_| invalid("coefficients", "too many terms or an exponent above i32"))
    }

    /// True for the zero polynomial.
    ///
    /// # Usage
    ///
    /// Use to test whether every coefficient is zero. Use [`Self::coefficient`]
    /// to inspect one power: a missing term alone does not make a polynomial zero.
    /// This accepts any stored polynomial, including the empty zero polynomial.
    ///
    /// # Examples
    ///
    /// ```
    /// use ricemath_knots::LaurentPoly;
    /// assert!(LaurentPoly::monomial(0, -2).is_zero());
    /// assert!(!LaurentPoly::one().is_zero());
    /// ```
    ///
    /// # See also
    ///
    /// - [`Self::zero`]: construct zero.
    /// - [`Self::coefficient`]: inspect one exponent.
    ///
    /// # References
    ///
    /// - Method: `docs/methods/poly.md#laurentpoly-constructors-and-accessors`; kind definition.
    /// - Complete: the register has no gap for this function.
    #[must_use]
    pub const fn is_zero(&self) -> bool {
        self.len == 0
    }

    /// The lowest exponent with a nonzero coefficient (`None` for zero).
    ///
    /// # Usage
    ///
    /// Use to locate the first entry of [`Self::coefficients`]; use
    /// [`Self::high_exponent`] for the other bound. The returned dimensionless
    /// power is an `i32` and may be negative. Zero returns `None`, not `Some(0)`.
    ///
    /// # Examples
    ///
    /// ```
    /// use ricemath_knots::LaurentPoly;
    /// let p = LaurentPoly::from_coefficients(-2, &[0, 3, 2]).unwrap();
    /// assert_eq!(p.low_exponent(), Some(-1));
    /// assert_eq!(LaurentPoly::zero().low_exponent(), None);
    /// ```
    ///
    /// # See also
    ///
    /// - [`Self::high_exponent`]: the highest nonzero power.
    /// - [`Self::coefficients`]: coefficients starting at this power.
    ///
    /// # References
    ///
    /// - Method: `docs/methods/poly.md#laurentpoly-constructors-and-accessors`; kind definition.
    /// - Complete: the register has no gap for this function.
    #[must_use]
    pub fn low_exponent(&self) -> Option<i32> {
        (self.len > 0).then_some(self.low)
    }

    /// The highest exponent with a nonzero coefficient (`None` for zero).
    ///
    /// # Usage
    ///
    /// Use for the upper exponent bound; use [`Self::low_exponent`] for the lower
    /// bound. The returned dimensionless power is an `i32`, possibly negative.
    /// It is not the coefficient count, and zero returns `None`.
    ///
    /// # Examples
    ///
    /// ```
    /// use ricemath_knots::LaurentPoly;
    /// let p = LaurentPoly::from_coefficients(-2, &[3, 2, 0]).unwrap();
    /// assert_eq!(p.high_exponent(), Some(-1));
    /// assert_eq!(LaurentPoly::zero().high_exponent(), None);
    /// ```
    ///
    /// # See also
    ///
    /// - [`Self::low_exponent`]: the lowest nonzero power.
    /// - [`Self::coefficients`]: the stored exponent span.
    ///
    /// # References
    ///
    /// - Method: `docs/methods/poly.md#laurentpoly-constructors-and-accessors`; kind definition.
    /// - Complete: the register has no gap for this function.
    #[must_use]
    pub fn high_exponent(&self) -> Option<i32> {
        let span = i32::try_from(self.len).ok()?;
        (self.len > 0).then(|| self.low + (span - 1))
    }

    /// The coefficients from the lowest to the highest exponent (empty for zero).
    ///
    /// # Usage
    ///
    /// Use to borrow all stored `i64` coefficients, in increasing exponent order;
    /// use [`Self::coefficient`] for a specific power. The slice has at most
    /// [`LAURENT_TERMS`] entries and retains interior zeros. Its first entry is
    /// at [`Self::low_exponent`], which need not be zero; zero gives an empty slice.
    ///
    /// # Examples
    ///
    /// ```
    /// use ricemath_knots::LaurentPoly;
    /// let p = LaurentPoly::from_coefficients(-1, &[3, 0, 2]).unwrap();
    /// assert_eq!(p.coefficients(), &[3, 0, 2]);
    /// assert!(LaurentPoly::zero().coefficients().is_empty());
    /// ```
    ///
    /// # See also
    ///
    /// - [`Self::coefficient`]: query by exponent rather than slice index.
    /// - [`Self::low_exponent`]: locate the slice's first coefficient.
    ///
    /// # References
    ///
    /// - Method: `docs/methods/poly.md#laurentpoly-constructors-and-accessors`; kind definition.
    /// - Complete: the register has no gap for this function.
    #[must_use]
    pub fn coefficients(&self) -> &[i64] {
        self.coeffs.get(..self.len).unwrap_or(&[])
    }

    /// The coefficient of `x^exponent`.
    ///
    /// # Usage
    ///
    /// Use to query a dimensionless power given by any `i32`, including negative
    /// powers. Use [`Self::coefficients`] to inspect the full stored span.
    /// Powers outside that span return zero; the argument is an exponent,
    /// not an index into the coefficient slice.
    ///
    /// # Examples
    ///
    /// ```
    /// use ricemath_knots::LaurentPoly;
    /// let p = LaurentPoly::monomial(3, -2);
    /// assert_eq!(p.coefficient(-2), 3);
    /// assert_eq!(p.coefficient(0), 0);
    /// ```
    ///
    /// # See also
    ///
    /// - [`Self::coefficients`]: borrow the stored coefficient slice.
    /// - [`Self::evaluate`]: evaluate the polynomial at an integer.
    ///
    /// # References
    ///
    /// - Method: `docs/methods/poly.md#laurentpoly-constructors-and-accessors`; kind definition.
    /// - Complete: the register has no gap for this function.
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
    /// # Usage
    ///
    /// Use to add polynomials expressed in the same variable and convention;
    /// use [`Self::checked_sub`] for a difference. Both operands may be any stored
    /// polynomial. The result's exponent span, including interior zeros, must
    /// fit [`LAURENT_TERMS`] slots; even two single terms can be too far apart.
    ///
    /// # Errors
    ///
    /// [`Error::NoValue`] if adding `i64` coefficients overflows, the result's
    /// exponent span exceeds [`LAURENT_TERMS`], or the operands' aligned spans
    /// exceed the internal working storage before cancellation.
    ///
    /// # Examples
    ///
    /// ```
    /// use ricemath_knots::LaurentPoly;
    /// let p = LaurentPoly::monomial(3, -1);
    /// let sum = p.checked_add(&LaurentPoly::monomial(2, -1)).unwrap();
    /// assert_eq!(sum, LaurentPoly::monomial(5, -1));
    /// ```
    ///
    /// # See also
    ///
    /// - [`Self::checked_sub`]: subtract the other polynomial.
    /// - [`Self::checked_scale`]: multiply all coefficients by an integer.
    ///
    /// # References
    ///
    /// - Method: `docs/methods/poly.md#laurentpolychecked_add`; kind definition.
    /// - Complete: the register has no gap for this function.
    pub fn checked_add(&self, other: &Self) -> Result<Self, Error> {
        combine(self, other, 1)
    }

    /// `self - other`.
    ///
    /// # Usage
    ///
    /// Use for a difference in the same variable and convention; use
    /// [`Self::checked_add`] for a sum. Both operands may be any stored polynomial.
    /// The result's exponent span, including interior zeros, must fit
    /// [`LAURENT_TERMS`] slots. Subtraction negates the other operand's
    /// coefficients, so `i64::MIN` can overflow even if cancellation would fit.
    ///
    /// # Errors
    ///
    /// [`Error::NoValue`] if negating or combining `i64` coefficients overflows,
    /// the result's exponent span exceeds [`LAURENT_TERMS`], or the operands'
    /// aligned spans exceed internal working storage before cancellation.
    ///
    /// # Examples
    ///
    /// ```
    /// use ricemath_knots::LaurentPoly;
    /// let p = LaurentPoly::monomial(3, -1);
    /// let difference = p.checked_sub(&LaurentPoly::monomial(2, -1)).unwrap();
    /// assert_eq!(difference, LaurentPoly::monomial(1, -1));
    /// assert!(p.checked_sub(&p).unwrap().is_zero());
    /// ```
    ///
    /// # See also
    ///
    /// - [`Self::checked_add`]: add the other polynomial.
    /// - [`Self::checked_scale`]: multiply all coefficients by an integer.
    ///
    /// # References
    ///
    /// - Method: `docs/methods/poly.md#laurentpolychecked_sub`; kind definition.
    /// - Complete: the register has no gap for this function.
    pub fn checked_sub(&self, other: &Self) -> Result<Self, Error> {
        combine(self, other, -1)
    }

    /// `c * self`.
    ///
    /// # Usage
    ///
    /// Multiply every coefficient by the exact integer `c` (any `i64`). Use
    /// [`Self::checked_mul`] for a polynomial factor, or [`Self::shifted`] for `x^k`.
    /// Scaling by zero returns zero; scaling does not change the variable or its exponents.
    ///
    /// # Errors
    ///
    /// [`Error::NoValue`] when a coefficient multiplied by `c` overflows `i64`.
    ///
    /// # Examples
    ///
    /// ```
    /// use ricemath_knots::LaurentPoly;
    /// let p = LaurentPoly::monomial(2, -1);
    /// assert_eq!(p.checked_scale(-1).unwrap(), LaurentPoly::monomial(-2, -1));
    /// ```
    ///
    /// # See also
    ///
    /// [`Self::checked_mul`] multiplies polynomials; [`Self::shifted`] shifts exponents.
    ///
    /// # References
    ///
    /// - Method: `docs/methods/poly.md#laurentpolychecked_scale`; kind definition.
    /// - Complete: the register has no gap for this function.
    pub fn checked_scale(&self, c: i64) -> Result<Self, Error> {
        let mut out = [0_i64; LAURENT_TERMS];
        for (o, a) in out.iter_mut().zip(self.coefficients()) {
            *o = a.checked_mul(c).ok_or_else(overflow)?;
        }
        build(i64::from(self.low), out.get(..self.len).unwrap_or(&[]))
    }

    /// `self * other`.
    ///
    /// # Usage
    ///
    /// Multiply two polynomials in the same variable, with exact `i64` coefficients.
    /// The result must span at most [`LAURENT_TERMS`] exponent positions, with `i32`
    /// exponents. Gaps count toward that span. Use [`Self::checked_scale`] for an integer
    /// factor and [`Self::shifted`] for `x^k`; do not mix different invariant variables.
    ///
    /// # Errors
    ///
    /// [`Error::NoValue`] if an intermediate coefficient product or sum overflows `i64`,
    /// the product spans more than [`LAURENT_TERMS`] positions, or an exponent does not
    /// fit `i32`.
    ///
    /// # Examples
    ///
    /// ```
    /// use ricemath_knots::LaurentPoly;
    /// let p = LaurentPoly::from_coefficients(0, &[1, 1]).unwrap();
    /// let square = p.checked_mul(&p).unwrap();
    /// assert_eq!(square.coefficients(), &[1, 2, 1]);
    /// ```
    ///
    /// # See also
    ///
    /// [`Self::checked_scale`] uses an integer factor; [`Self::shifted`] multiplies by `x^k`.
    ///
    /// # References
    ///
    /// - Method: `docs/methods/poly.md#laurentpolychecked_mul`; kind definition.
    /// - Complete: the register has no gap for this function.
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
    /// # Usage
    ///
    /// Add the signed integer `k` (any `i32`) to every occupied exponent, preserving
    /// coefficients. Resulting exponents must fit `i32`; zero stays zero for every shift.
    /// Use [`Self::checked_scale`] to change coefficients. This shifts powers of the
    /// stored variable; it does not substitute a value or convert between variables.
    ///
    /// # Errors
    ///
    /// [`Error::NoValue`] when a shifted nonzero term's exponent does not fit `i32`.
    ///
    /// # Examples
    ///
    /// ```
    /// use ricemath_knots::LaurentPoly;
    /// let p = LaurentPoly::monomial(3, -2);
    /// assert_eq!(p.shifted(2).unwrap(), LaurentPoly::monomial(3, 0));
    /// ```
    ///
    /// # See also
    ///
    /// [`Self::checked_scale`] scales coefficients; [`Self::checked_mul`] uses any polynomial
    /// factor; [`Self::evaluate`] substitutes an integer for the variable.
    ///
    /// # References
    ///
    /// - Method: `docs/methods/poly.md#laurentpolyshifted`; kind definition.
    /// - Complete: the register has no gap for this function.
    pub fn shifted(&self, k: i32) -> Result<Self, Error> {
        build(i64::from(self.low) + i64::from(k), self.coefficients())
    }

    /// The value at the integer `t`.
    ///
    /// # Usage
    ///
    /// Substitute an exact `i64` integer for the stored variable and return an `i128`.
    /// Any `i64` is accepted for nonnegative exponents; negative exponents require
    /// `t = 1` or `t = -1`. Zero evaluates to zero for every `t`.
    /// Use [`Self::coefficient`] to inspect a coefficient instead. The argument is the
    /// stored variable: for a Jones polynomial it is `t^(1/2)`, not the Jones parameter `t`.
    ///
    /// # Errors
    ///
    /// [`Error::InvalidInput`] (`t`) when the polynomial has a negative exponent and `t`
    /// is neither 1 nor -1. [`Error::NoValue`] if an intermediate multiplication or sum
    /// overflows `i128`, even if the final mathematical value would fit.
    ///
    /// # Examples
    ///
    /// ```
    /// use ricemath_knots::LaurentPoly;
    /// let p = LaurentPoly::from_coefficients(0, &[1, 2, 1]).unwrap();
    /// assert_eq!(p.evaluate(2).unwrap(), 9);
    /// ```
    ///
    /// # See also
    ///
    /// [`Self::coefficient`] reads one coefficient; [`Self::shifted`] multiplies by a power
    /// without evaluating.
    ///
    /// # References
    ///
    /// - Method: `docs/methods/poly.md#laurentpolyevaluate`; kind definition.
    /// - Complete: the register has no gap for this function.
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
        // Power by squaring: a large exponent with t = 0, 1 or -1 must not loop for billions of steps.
        let factor = t
            .checked_pow(self.low.unsigned_abs())
            .ok_or_else(overflow)?;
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
    ///
    /// # Usage
    ///
    /// Start an empty two-variable polynomial before adding terms with [`Self::add_term`].
    /// There are no inputs; all `i64` coefficients are zero. Use [`Self::one`] for the
    /// multiplicative identity. Zero has no occupied exponent range, rather than `(0, 0)`.
    ///
    /// # Examples
    ///
    /// ```
    /// use ricemath_knots::Poly2;
    /// let p = Poly2::zero();
    /// assert!(p.is_zero());
    /// assert_eq!(p.v_range(), None);
    /// ```
    ///
    /// # See also
    ///
    /// [`Self::one`] constructs the constant 1; [`Self::add_term`] adds a monomial;
    /// [`Self::is_zero`] checks whether all coefficients vanish.
    ///
    /// # References
    ///
    /// - Method: `docs/methods/poly.md#poly2-constructors-and-accessors`; kind definition.
    /// - Complete: the register has no gap for this function.
    #[must_use]
    pub const fn zero() -> Self {
        Self {
            coeffs: [[0; Z_TERMS]; V_TERMS],
        }
    }

    /// The constant 1.
    ///
    /// # Usage
    ///
    /// Construct the two-variable multiplicative identity, with coefficient 1 at
    /// `v^0 z^0` and zero elsewhere. There are no inputs. Use [`Self::zero`] to start an
    /// additive accumulator; adding this polynomial increases the constant coefficient.
    ///
    /// # Examples
    ///
    /// ```
    /// use ricemath_knots::Poly2;
    /// let p = Poly2::one();
    /// assert_eq!(p.coefficient(0, 0), 1);
    /// assert_eq!(p.v_range(), Some((0, 0)));
    /// ```
    ///
    /// # See also
    ///
    /// [`Self::zero`] constructs the additive identity; [`Self::add_term`] builds other
    /// constants or monomials; [`Self::coefficient`] reads a coefficient.
    ///
    /// # References
    ///
    /// - Method: `docs/methods/poly.md#poly2-constructors-and-accessors`; kind definition.
    /// - Complete: the register has no gap for this function.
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
    /// # Usage
    ///
    /// Accumulate one exact `i64` coefficient into this polynomial. For a nonzero term,
    /// `v_exp` must be in `-32..=31` and `z_exp` in `-12..=19` (integer powers).
    /// A zero coefficient is ignored even outside the window. This adds to the existing
    /// coefficient; it does not replace it. Use [`Self::checked_add`] for a whole polynomial.
    ///
    /// # Errors
    ///
    /// [`Error::NoValue`] when a nonzero term has an exponent outside the window, or
    /// adding its coefficient to the existing coefficient overflows `i64`.
    ///
    /// # Examples
    ///
    /// ```
    /// use ricemath_knots::Poly2;
    /// let mut p = Poly2::zero();
    /// p.add_term(2, -1, 1).unwrap();
    /// p.add_term(-1, -1, 1).unwrap();
    /// assert_eq!(p.coefficient(-1, 1), 1);
    /// ```
    ///
    /// # See also
    ///
    /// [`Self::checked_add`] adds whole polynomials; [`Self::coefficient`] reads a term;
    /// [`Self::zero`] starts an accumulator.
    ///
    /// # References
    ///
    /// - Method: `docs/methods/poly.md#poly2add_term`; kind definition.
    /// - Complete: the register has no gap for this function.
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
    /// # Usage
    ///
    /// Add two polynomials in the same variables `v` and `z`, producing a new polynomial.
    /// Both use exact `i64` coefficients in the fixed window `v: -32..=31`, `z: -12..=19`.
    /// Use [`Self::add_term`] to add one monomial in place. Matching terms can cancel;
    /// addition does not join the variable names or change their meaning.
    ///
    /// # Errors
    ///
    /// [`Error::NoValue`] when a sum of matching coefficients overflows `i64`.
    ///
    /// # Examples
    ///
    /// ```
    /// use ricemath_knots::Poly2;
    /// let mut p = Poly2::zero();
    /// p.add_term(2, -1, 1).unwrap();
    /// let sum = p.checked_add(&Poly2::one()).unwrap();
    /// assert_eq!(sum.coefficient(-1, 1), 2);
    /// assert_eq!(sum.coefficient(0, 0), 1);
    /// ```
    ///
    /// # See also
    ///
    /// [`Self::add_term`] mutates one coefficient; [`Self::coefficient`] inspects the sum.
    ///
    /// # References
    ///
    /// - Method: `docs/methods/poly.md#poly2checked_add`; kind definition.
    /// - Complete: the register has no gap for this function.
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
    ///
    /// # Usage
    ///
    /// Read the exact `i64` coefficient at two integer powers, each supplied as any `i32`.
    /// Stored powers lie in `v: -32..=31`, `z: -12..=19`; outside that window the result
    /// is zero. The arguments are exponents, not values to substitute for `v` and `z`.
    /// Use [`Self::v_range`] or [`Self::z_range`] to find the occupied exponent bounds.
    ///
    /// # Examples
    ///
    /// ```
    /// use ricemath_knots::Poly2;
    /// let mut p = Poly2::zero();
    /// p.add_term(2, -1, 1).unwrap();
    /// assert_eq!(p.coefficient(-1, 1), 2);
    /// assert_eq!(p.coefficient(0, 0), 0);
    /// ```
    ///
    /// # See also
    ///
    /// [`Self::add_term`] changes a coefficient; [`Self::v_range`] finds occupied `v` bounds;
    /// [`Self::z_range`] finds occupied `z` bounds.
    ///
    /// # References
    ///
    /// - Method: `docs/methods/poly.md#poly2-constructors-and-accessors`; kind definition.
    /// - Complete: the register has no gap for this function.
    #[must_use]
    pub fn coefficient(&self, v_exp: i32, z_exp: i32) -> i64 {
        Self::index(v_exp, z_exp)
            .and_then(|(i, j)| self.coeffs.get(i)?.get(j).copied())
            .unwrap_or(0)
    }

    /// True for the zero polynomial.
    ///
    /// # Usage
    ///
    /// Use to test whether every coefficient is zero, for example after cancellation.
    ///
    /// # Examples
    ///
    /// ```
    /// use ricemath_knots::Poly2;
    /// assert!(Poly2::zero().is_zero());
    /// assert!(!Poly2::one().is_zero());
    /// ```
    ///
    /// # See also
    ///
    /// [`Self::coefficient`] reads one term; [`Self::zero`] constructs the zero polynomial.
    ///
    /// # References
    ///
    /// - Method: `docs/methods/poly.md#poly2-constructors-and-accessors`; kind definition.
    /// - Complete: the register has no gap for this function.
    #[must_use]
    pub fn is_zero(&self) -> bool {
        self.coeffs.iter().flatten().all(|c| *c == 0)
    }

    /// The lowest and the highest `v` exponent with a nonzero coefficient (`None` for zero).
    ///
    /// # Usage
    ///
    /// Use to bound a loop over the `v` powers that occur.
    ///
    /// # Examples
    ///
    /// ```
    /// use ricemath_knots::Poly2;
    /// let mut p = Poly2::one();
    /// p.add_term(2, -1, 1).unwrap();
    /// assert_eq!(p.v_range(), Some((-1, 0)));
    /// assert_eq!(Poly2::zero().v_range(), None);
    /// ```
    ///
    /// # See also
    ///
    /// [`Self::z_range`] bounds the `z` powers; [`Self::coefficient`] reads a term.
    ///
    /// # References
    ///
    /// - Method: `docs/methods/poly.md#poly2-constructors-and-accessors`; kind definition.
    /// - Complete: the register has no gap for this function.
    #[must_use]
    pub fn v_range(&self) -> Option<(i32, i32)> {
        let used = |row: &[i64; Z_TERMS]| row.iter().any(|c| *c != 0);
        let lo = self.coeffs.iter().position(used)?;
        let hi = self.coeffs.iter().rposition(used)?;
        Some((offset(POLY2_V_MIN, lo)?, offset(POLY2_V_MIN, hi)?))
    }

    /// The lowest and the highest `z` exponent with a nonzero coefficient (`None` for zero).
    ///
    /// # Usage
    ///
    /// Use to bound a loop over the `z` powers that occur.
    ///
    /// # Examples
    ///
    /// ```
    /// use ricemath_knots::Poly2;
    /// let mut p = Poly2::one();
    /// p.add_term(2, -1, 1).unwrap();
    /// assert_eq!(p.z_range(), Some((0, 1)));
    /// assert_eq!(Poly2::zero().z_range(), None);
    /// ```
    ///
    /// # See also
    ///
    /// [`Self::v_range`] bounds the `v` powers; [`Self::coefficient`] reads a term.
    ///
    /// # References
    ///
    /// - Method: `docs/methods/poly.md#poly2-constructors-and-accessors`; kind definition.
    /// - Complete: the register has no gap for this function.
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

    // Given exponents just outside either axis, indexing must reject both coordinates.
    #[test]
    fn index_rejects_upper_edges() {
        assert_eq!(Poly2::index(POLY2_V_MAX + 1, 0), None);
        assert_eq!(Poly2::index(0, super::POLY2_Z_MAX + 1), None);
        assert_eq!(
            Poly2::index(POLY2_V_MAX, super::POLY2_Z_MAX),
            Some((63, 31))
        );
    }
}
