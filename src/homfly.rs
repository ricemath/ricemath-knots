//! The HOMFLY-PT polynomial.
//!
//! Status: implemented. Spec `spec/homfly.yaml`.
//!
//! The function (the spec file holds the formula, the citations and the routes):
//!
//! ```text
//! pub const MAX_HOMFLY_CROSSINGS: usize = 20;
//! pub fn homfly_polynomial(pd: &PdCode) -> Result<Poly2, Error>
//! pub fn braid_index_lower_bound(pd: &PdCode) -> Result<usize, Error>
//! ```
//!
//! Input rule: `pd.crossing_count() <= MAX_HOMFLY_CROSSINGS`, else `Error::InvalidInput`
//! (`pd`). Convention: `v^-1 P(L+) - v P(L-) = z P(L0)` and `P(unknot) = 1`; the result
//! holds the coefficient of `v^a z^b` (`Poly2::coefficient(a, b)`).
//!
//! Method (descending diagrams, a recursion on `PdCode` values):
//!
//! ```text
//! P(D, extra) for a diagram D and `extra` circles with no crossing:
//!   walk the components in the order of their number (PdCode::component_of), each from its
//!   smallest label along PdCode::next_edge; for each edge e the crossing at its head is the
//!   crossing whose under_in or over_in is e. The first crossing x that is met for the first
//!   time at its under pass is "bad".
//!   no bad crossing (D is descending, an unlink): c = D.component_count() + extra,
//!     P = ((v^-1 - v) / z)^(c - 1) = z^(1-c) sum_j binom(c-1, j) (-1)^j v^(2j - (c-1))
//!   x bad and positive: P(D) = v^2 P(D.switched(x)) + v z P(D.smoothed(x))
//!   x bad and negative: P(D) = v^-2 P(D.switched(x)) - v^-1 z P(D.smoothed(x))
//! ```
//!
//! `PdCode::smoothed` returns the smoothed diagram and its extra circles: add them to
//! `extra`. Pass a monomial weight (coefficient, `v` power, `z` power) down the recursion and
//! add `weight * P(unlink)` to one `Poly2` accumulator at each leaf (`Poly2::add_term`,
//! checked: an overflow or an exponent outside the window is `Error::NoValue`). The depth is
//! at most `2n`; each frame holds one `PdCode` (about 300 bytes). Example: the closure of
//! `sigma_1^3` gives `2 v^2 - v^4 + v^2 z^2`.
//!
//! Cost: at most `2^n` leaves; the fixture diagrams have at most 15 crossings.

use crate::error::{Error, invalid, no_value, overflow};
use crate::pd::PdCode;
use crate::poly::Poly2;

/// The most crossings [`homfly_polynomial`] accepts.
pub const MAX_HOMFLY_CROSSINGS: usize = 20;

/// One edge slot per label `0..=2 * MAX_HOMFLY_CROSSINGS`.
const EDGE_SLOTS: usize = MAX_HOMFLY_CROSSINGS * 2 + 1;

/// No crossing is stored at this incoming edge.
const NO_CROSSING: u8 = u8::MAX;

/// A monomial `coeff * v^v_exp * z^z_exp` carried down one branch.
#[derive(Clone, Copy)]
struct Monomial {
    coeff: i64,
    v_exp: i32,
    z_exp: i32,
}

/// Which crossing an incoming edge enters, and whether that entry is the under pass.
struct Incoming {
    cross: [u8; EDGE_SLOTS],
    under: [bool; EDGE_SLOTS],
}

/// Gives you the HOMFLY-PT polynomial, a formula with two letters. It holds more than the Jones
/// and Alexander formulas. You need it for a fine test of two knots.
///
/// The HOMFLY-PT polynomial `P(v, z)` of `pd`.
///
/// `v^-1 P(L+) - v P(L-) = z P(L0)` and `P` of the unknot is 1. The value is the
/// coefficient of `v^a z^b` ([`Poly2::coefficient`]). A descending diagram (no crossing is
/// met first on its under pass) is an unlink of `c` circles, with
/// `P = ((v^-1 - v) / z)^(c - 1)`.
///
/// The input rule: [`PdCode::crossing_count`](PdCode::crossing_count) is at most
/// [`MAX_HOMFLY_CROSSINGS`].
///
/// # Usage
///
/// Use for a two-variable invariant of a knot or link with at most 20 crossings.
/// The variables `v` and `z` are formal, with integer exponents and exact `i64` coefficients;
/// the stored windows are `v` in `-32..=31` and `z` in `-12..=19`.
/// Use [`crate::jones_polynomial`] for the one-variable Jones invariant instead.
/// Do not exchange the variables or assume that link polynomials have no negative powers.
///
/// # Errors
///
/// [`Error::InvalidInput`] (`pd`) when `pd` has more than [`MAX_HOMFLY_CROSSINGS`] crossings.
/// [`Error::NoValue`] when a coefficient overflows or an exponent is outside the window of
/// [`Poly2`].
///
/// # Examples
///
/// ```
/// use ricemath_knots::{BraidWord, braid_closure, homfly_polynomial};
/// let trefoil = braid_closure(&BraidWord::new(2, &[1, 1, 1]).unwrap()).unwrap();
/// let p = homfly_polynomial(&trefoil).unwrap();
/// assert_eq!(p.coefficient(2, 0), 2);
/// assert_eq!(p.coefficient(2, 2), 1);
/// assert_eq!(p.coefficient(4, 0), -1);
/// ```
///
/// # How it fits
///
/// [`braid_index_lower_bound`] reads the `v` powers of this
/// result. Use [`jones_polynomial`](crate::jones_polynomial) when you need up to 24 crossings.
/// Use [`remove_kinks`](crate::remove_kinks) first to make the diagram smaller and the work
/// faster. Read more on Wikipedia: [HOMFLY
/// polynomial](https://en.wikipedia.org/wiki/HOMFLY_polynomial).
///
/// # See also
///
/// [`crate::jones_polynomial`] returns the Jones polynomial in `s = t^(1/2)`;
/// [`crate::conway_polynomial`] returns the Conway polynomial for knots only.
///
/// # References
///
/// - Method: `docs/methods/homfly.md#homfly_polynomial`; kind published.
/// - Freyd, P.; Yetter, D.; Hoste, J.; Lickorish, W. B. R.; et al. (1985). A new polynomial invariant of knots and links. Bulletin of the American Mathematical Society 12(2), 239-246. doi:10.1090/s0273-0979-1985-15361-3 Role: formula; locator: missing; not read.
/// - Jones, V. F. R. (1987). Hecke Algebra Representations of Braid Groups and Link Polynomials. The Annals of Mathematics 126(2), 335. doi:10.2307/1971403 Role: see-also; locator: missing; not read.
/// - Lickorish, W. B. R. (1997). An Introduction to Knot Theory. Graduate Texts in Mathematics. doi:10.1007/978-1-4612-0691-0 Role: see-also; locator: missing; not read.
/// - Note: The spec also names Przytycki and Traczyk (1987); it has no entry in works.toml. The code uses the skein relation on descending diagrams; the paper gives the relation, not this recursion.
/// - Gap: source not read (read none, locator missing): freyd1985, jones1987, lickorish1997.
pub fn homfly_polynomial(pd: &PdCode) -> Result<Poly2, Error> {
    if pd.crossing_count() > MAX_HOMFLY_CROSSINGS {
        return Err(invalid("pd", "more than MAX_HOMFLY_CROSSINGS crossings"));
    }
    let mut acc = Poly2::zero();
    descend(
        pd,
        Monomial {
            coeff: 1,
            v_exp: 0,
            z_exp: 0,
        },
        0,
        &mut acc,
    )?;
    Ok(acc)
}

/// Tells you the least number of strands that a braid needs to make this knot. The true number
/// is this number or more. You need it to judge how complex a knot is.
///
/// The Morton–Franks–Williams lower bound on the braid index of `pd`.
///
/// The value is `span_v(P) / 2 + 1`, where `P` is the HOMFLY-PT polynomial. The unknot
/// therefore gives 1. The input and arithmetic limits are those of [`homfly_polynomial`].
///
/// # Usage
///
/// Use this value as a lower bound for the number of strands in any braid whose closure is
/// the given link. It does not in general determine the braid index exactly.
///
/// # Errors
///
/// Returns [`Error::InvalidInput`] (`pd`) above [`MAX_HOMFLY_CROSSINGS`] crossings and
/// [`Error::NoValue`] when the HOMFLY-PT polynomial cannot be represented.
///
/// # Examples
///
/// ```
/// use ricemath_knots::{BraidWord, braid_closure};
/// use ricemath_knots::homfly::braid_index_lower_bound;
/// let trefoil = braid_closure(&BraidWord::new(2, &[1, 1, 1]).unwrap()).unwrap();
/// assert_eq!(braid_index_lower_bound(&trefoil), Ok(2));
/// ```
///
/// # How it fits
///
/// It calls [`homfly_polynomial`], so it has the same 20-crossing
/// limit. [`seifert_circle_count`](crate::seifert_circle_count) counts the Seifert circles of
/// the diagram that you give. Read more on Wikipedia: [Braid
/// theory](https://en.wikipedia.org/wiki/Braid_theory).
///
/// # See also
///
/// [`homfly_polynomial`] provides the polynomial whose `v` span defines this bound.
///
/// # References
///
/// - Method: `docs/methods/homfly.md#braid_index_lower_bound`; kind published.
/// - Franks, J.; Williams, R. F. (1987). Braids and the Jones polynomial. Transactions of the American Mathematical Society 303(1), 97-108. doi:10.1090/s0002-9947-1987-0896009-2 Role: formula; locator: missing; not read.
/// - Morton, H. R. (1986). Seifert circles and knot polynomials. Mathematical Proceedings of the Cambridge Philosophical Society 99(1), 107-109. doi:10.1017/s0305004100063982 Role: formula; locator: missing; not read.
/// - Note: The spec names the Morton paper as 'Seifert circles and the Alexander polynomial of an open braid'; the register title is used here. The code takes (vhi - vlo) / 2 + 1 with integer division of the v span of the HOMFLY-PT polynomial; the row does not prove that the span is even.
/// - Gap: source not read (read none, locator missing): franks1987, morton1986.
pub fn braid_index_lower_bound(pd: &PdCode) -> Result<usize, Error> {
    let polynomial = homfly_polynomial(pd)?;
    let Some((vlo, vhi)) = polynomial.v_range() else {
        return Err(no_value("HOMFLY-PT polynomial has no v range"));
    };
    let span = vhi.checked_sub(vlo).ok_or_else(overflow)?;
    let half = usize::try_from(span / 2).map_err(|_| overflow())?;
    half.checked_add(1).ok_or_else(overflow)
}

fn descend(pd: &PdCode, term: Monomial, extra: usize, acc: &mut Poly2) -> Result<(), Error> {
    let Some(crossing) = first_bad(pd)? else {
        return add_unlink(term, pd.component_count(), extra, acc);
    };
    let positive = pd.roles(crossing).ok_or_else(overflow)?.positive;
    {
        let switched = pd.switched(crossing)?;
        let delta = if positive { 2 } else { -2 };
        descend(&switched, shift_v(term, delta)?, extra, acc)?;
    }
    let (smoothed, circles) = pd.smoothed(crossing)?;
    let smooth_term = if positive {
        shift_vz(term, 1, 1, false)?
    } else {
        shift_vz(term, -1, 1, true)?
    };
    let smooth_extra = extra.checked_add(circles).ok_or_else(overflow)?;
    descend(&smoothed, smooth_term, smooth_extra, acc)
}

fn shift_v(term: Monomial, delta: i32) -> Result<Monomial, Error> {
    Ok(Monomial {
        coeff: term.coeff,
        v_exp: term.v_exp.checked_add(delta).ok_or_else(overflow)?,
        z_exp: term.z_exp,
    })
}

/// `term * v^dv * z^dz`, and negate the coefficient when `negate` is set.
fn shift_vz(term: Monomial, dv: i32, dz: i32, negate: bool) -> Result<Monomial, Error> {
    let coeff = if negate {
        term.coeff.checked_neg().ok_or_else(overflow)?
    } else {
        term.coeff
    };
    Ok(Monomial {
        coeff,
        v_exp: term.v_exp.checked_add(dv).ok_or_else(overflow)?,
        z_exp: term.z_exp.checked_add(dz).ok_or_else(overflow)?,
    })
}

/// `weight * ((v^-1 - v) / z)^(c - 1)` with `c = components + extra`.
fn add_unlink(
    term: Monomial,
    components: usize,
    extra: usize,
    acc: &mut Poly2,
) -> Result<(), Error> {
    let circles = components.checked_add(extra).ok_or_else(overflow)?;
    let degree_us = circles.checked_sub(1).ok_or_else(overflow)?;
    let degree = u32::try_from(degree_us).map_err(|_| overflow())?;
    let shift = i32::try_from(degree).map_err(|_| overflow())?;
    let z_exp = term.z_exp.checked_sub(shift).ok_or_else(overflow)?;
    let mut sign = 1_i64;
    for j in 0..=degree {
        let choose = binom(degree, j).ok_or_else(overflow)?;
        let coeff = term
            .coeff
            .checked_mul(choose)
            .and_then(|c| c.checked_mul(sign))
            .ok_or_else(overflow)?;
        let twice = i32::try_from(j)
            .map_err(|_| overflow())?
            .checked_mul(2)
            .ok_or_else(overflow)?;
        let v_exp = term
            .v_exp
            .checked_add(twice)
            .and_then(|v| v.checked_sub(shift))
            .ok_or_else(overflow)?;
        acc.add_term(coeff, v_exp, z_exp)?;
        sign = sign.checked_neg().ok_or_else(overflow)?;
    }
    Ok(())
}

/// `binom(n, k)` by the multiplicative formula. `None` when the value does not fit `i64`.
fn binom(n: u32, k: u32) -> Option<i64> {
    if k > n {
        return Some(0);
    }
    let k = k.min(n - k);
    let mut value = 1_i64;
    for i in 0..k {
        let step = i.checked_add(1)?;
        let numerator = i64::from(n - i);
        let denominator = i64::from(step);
        let product = value.checked_mul(numerator)?;
        let divided = product.checked_div(denominator)?;
        if divided.checked_mul(denominator) != Some(product) {
            return None;
        }
        value = divided;
    }
    Some(value)
}

fn first_bad(pd: &PdCode) -> Result<Option<usize>, Error> {
    if pd.crossing_count() == 0 {
        return Ok(None);
    }
    let table = incoming(pd)?;
    let mut seen = [false; MAX_HOMFLY_CROSSINGS];
    for component in 0..pd.component_count() {
        let start = component_start(pd, component)?;
        let mut edge = start;
        loop {
            if let Some(bad) = first_visit(&table, &mut seen, edge)? {
                return Ok(Some(bad));
            }
            edge = pd.next_edge(edge).ok_or_else(overflow)?;
            if edge == start {
                break;
            }
        }
    }
    Ok(None)
}

fn component_start(pd: &PdCode, component: usize) -> Result<u8, Error> {
    let mut index = 0_usize;
    let last = u8::try_from(pd.edge_count()).map_err(|_| overflow())?;
    let mut edge = 1_u8;
    while edge <= last {
        if pd.component_of(edge) == Some(index) {
            if index == component {
                return Ok(edge);
            }
            index = index.checked_add(1).ok_or_else(overflow)?;
        }
        edge = edge.checked_add(1).ok_or_else(overflow)?;
    }
    Err(overflow())
}

fn incoming(pd: &PdCode) -> Result<Incoming, Error> {
    let mut table = Incoming {
        cross: [NO_CROSSING; EDGE_SLOTS],
        under: [false; EDGE_SLOTS],
    };
    for x in 0..pd.crossing_count() {
        let roles = pd.roles(x).ok_or_else(overflow)?;
        let id = u8::try_from(x).map_err(|_| overflow())?;
        let under_at = usize::from(roles.under_in);
        let over_at = usize::from(roles.over_in);
        *table.cross.get_mut(under_at).ok_or_else(overflow)? = id;
        *table.under.get_mut(under_at).ok_or_else(overflow)? = true;
        *table.cross.get_mut(over_at).ok_or_else(overflow)? = id;
    }
    Ok(table)
}

/// The crossing entered by `edge`, when this is its first visit and the visit is under.
fn first_visit(
    table: &Incoming,
    seen: &mut [bool; MAX_HOMFLY_CROSSINGS],
    edge: u8,
) -> Result<Option<usize>, Error> {
    let at = usize::from(edge);
    let id = table.cross.get(at).copied().ok_or_else(overflow)?;
    if id == NO_CROSSING {
        return Ok(None);
    }
    let slot = seen.get_mut(usize::from(id)).ok_or_else(overflow)?;
    if *slot {
        return Ok(None);
    }
    *slot = true;
    let under = table.under.get(at).copied().ok_or_else(overflow)?;
    Ok(under.then_some(usize::from(id)))
}

#[cfg(test)]
mod tests {
    // Given k = n, symmetry must avoid overflowing intermediate binomial products.
    #[test]
    fn binomial_endpoints_do_not_overflow() {
        assert_eq!(super::binom(67, 67), Some(1));
        assert_eq!(super::binom(67, 66), Some(67));
    }
}
