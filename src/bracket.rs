//! The Kauffman bracket and the Jones polynomial.
//!
//! Status: implemented. Row `KAUFFMAN-BRACKET-AND-JONES` writes this module and its test file
//! `tests/bracket.rs`, and sets `status: implemented` in `spec/bracket.yaml`.
//!
//! Functions to write (keep the signatures exactly; the spec file holds the formula, the
//! citations and the routes):
//!
//! ```text
//! pub const MAX_BRACKET_CROSSINGS: usize = 24;
//! pub fn kauffman_bracket(pd: &PdCode) -> Result<LaurentPoly, Error>
//! pub fn jones_polynomial(pd: &PdCode) -> Result<LaurentPoly, Error>
//! pub fn all_a_state_circles(pd: &PdCode) -> usize
//! pub fn all_b_state_circles(pd: &PdCode) -> usize
//! pub fn is_plus_adequate(pd: &PdCode) -> bool
//! pub fn is_minus_adequate(pd: &PdCode) -> bool
//! ```
//!
//! Input rule (bracket and Jones functions): `pd.crossing_count() <= MAX_BRACKET_CROSSINGS`, else
//! `Error::InvalidInput` with the name `pd`. The unknot code gives 1.
//!
//! `kauffman_bracket`: the bracket `<D>` in the variable `A`, normalized so that one circle
//! gives 1. State sum over the `2^n` states:
//!
//! ```text
//! state bit x = 0: A-smoothing of crossing x: join (a, b) and (c, d), weight A
//! state bit x = 1: B-smoothing of crossing x: join (a, d) and (b, c), weight A^-1
//! loops(s) = the classes of the labels 1..=2n after all joins (union-find on the labels)
//! <D> = sum over s of A^(#A(s) - #B(s)) * delta^(loops(s) - 1),  delta = -A^2 - A^-2
//! ```
//!
//! Count the states per pair `(#A, loops)` in a table of `u64` first, then expand: `delta^k`
//! for `k = 0..=2n` is computed once with `LaurentPoly::checked_mul`; every step is checked
//! (an overflow is `Error::NoValue`).
//!
//! `jones_polynomial`: the Jones polynomial in the variable `s = t^(1/2)` (the exponent `e` of
//! the result is the power `t^(e/2)`; a knot has only even `e`):
//!
//! ```text
//! V = (-A^3)^(-w) <D>,  w = the writhe (crate::diagram::writhe),  then A^k -> s^(-k/2)
//! ```
//!
//! Every exponent `k` of `(-A^3)^(-w) <D>` is even; build the result with
//! `LaurentPoly::from_coefficients`. Example: the closure of `sigma_1^3` (the trefoil with
//! three positive crossings) gives `t + t^3 - t^4`, that is `s^2 + s^6 - s^8`.
//!
//! Cost: `2^n` states times `O(n)` union-find steps; 24 crossings take some seconds in a
//! release build. Canonically labelled two-strand closures instead combine the two
//! smoothing connectivities in linear many polynomial operations. The fixture diagrams
//! have at most 15 crossings.

use crate::error::{invalid, no_value, overflow};
use crate::{Error, LaurentPoly, PdCode};

/// The largest supported crossing count for the exponential bracket state sum.
pub const MAX_BRACKET_CROSSINGS: usize = 24;
const LABELS: usize = 2 * MAX_BRACKET_CROSSINGS + 1;
type StateCounts = [[u64; MAX_BRACKET_CROSSINGS + 1]; LABELS];

fn internal() -> Error {
    no_value("the bracket state or polynomial exceeds its storage")
}

fn root(parent: &[usize], mut edge: usize) -> Result<usize, Error> {
    loop {
        let next = *parent.get(edge).ok_or_else(internal)?;
        if next == edge {
            return Ok(edge);
        }
        edge = next;
    }
}

fn join(parent: &mut [usize], a: u8, b: u8) -> Result<usize, Error> {
    let a = root(parent, usize::from(a))?;
    let b = root(parent, usize::from(b))?;
    if a == b {
        return Ok(0);
    }
    // Always attach the larger root to the smaller root, keeping the forest acyclic.
    *parent.get_mut(a.max(b)).ok_or_else(internal)? = a.min(b);
    Ok(1)
}

fn count_state(pd: &PdCode, state: u32, counts: &mut StateCounts) -> Result<usize, Error> {
    let mut parent: [usize; LABELS] = core::array::from_fn(|i| i);
    let mut loops = 2 * pd.crossing_count();
    let mut a_count = 0;
    for (x, &[a, b, c, d]) in pd.crossings().iter().enumerate() {
        let pairs = if state & (1 << x) == 0 {
            a_count += 1;
            [(a, b), (c, d)]
        } else {
            [(a, d), (b, c)]
        };
        for (u, v) in pairs {
            loops -= join(&mut parent, u, v)?;
        }
    }
    let count = counts
        .get_mut(loops)
        .and_then(|r| r.get_mut(a_count))
        .ok_or_else(internal)?;
    *count = count.checked_add(1).ok_or_else(overflow)?;
    Ok(loops)
}

// Recognize canonical two-strand closures before using their two smoothing connectivities.
// Exact diagram equality keeps the general state sum as the fallback for other diagrams.
fn two_strand_bracket(pd: &PdCode) -> Result<Option<LaurentPoly>, Error> {
    let mut letters = [0_i8; MAX_BRACKET_CROSSINGS];
    for (x, letter) in letters.iter_mut().enumerate().take(pd.crossing_count()) {
        *letter = i8::try_from(pd.sign(x).ok_or_else(internal)?).map_err(|_| internal())?;
    }
    let letters = letters.get(..pd.crossing_count()).ok_or_else(internal)?;
    let braid = crate::BraidWord::new(2, letters)?;
    if crate::braids::braid_closure(&braid)? != *pd {
        return Ok(None);
    }
    // Write the smoothing sum as u I + v E, where E^2 = delta E.
    // A positive crossing is A I + A^-1 E; a negative crossing swaps A and A^-1.
    // Since A^s + A^-s delta = -A^-3s, each step needs only shifts and subtraction.
    let mut identity = LaurentPoly::one();
    let mut joined = LaurentPoly::zero();
    for &letter in letters {
        let sign = i32::from(letter);
        joined = identity
            .shifted(-sign)?
            .checked_sub(&joined.shifted(-3 / sign)?)?;
        identity = identity.shifted(sign)?;
    }
    // Closing I gives two circles; closing E gives one.
    let delta = LaurentPoly::from_coefficients(-2, &[-1, 0, 0, 0, -1])?;
    Ok(Some(identity.checked_mul(&delta)?.checked_add(&joined)?))
}

/// Gives you the Kauffman bracket, a raw formula that you make from the diagram. You need it as
/// the first step of the Jones polynomial.
///
/// The Kauffman bracket in `A`, with one circle equal to 1 and
/// `delta = -A^2 - A^-2`, computed by the smoothing state sum.
/// The input must have at most [`MAX_BRACKET_CROSSINGS`] crossings.
///
/// # Usage
///
/// Use this for the smoothing state sum in `A` of a validated knot or link
/// with 0..=24 crossings. The unknot gives 1; work grows as `2^n` states.
/// The bracket depends on diagram writhe: use `jones_polynomial` for the
/// writhe-normalized invariant. Do not read powers of `A` as powers of `t`.
///
/// # Errors
///
/// Returns [`Error::InvalidInput`] named `pd` above the crossing limit, or
/// [`Error::NoValue`] on integer overflow or insufficient polynomial storage.
///
/// # Examples
///
/// ```
/// use ricemath_knots::{LaurentPoly, PdCode, kauffman_bracket};
/// fn main() -> Result<(), ricemath_knots::Error> {
///     assert_eq!(kauffman_bracket(&PdCode::unknot())?, LaurentPoly::one());
///     Ok(())
/// }
/// ```
///
/// # How it fits
///
/// Call [`jones_polynomial`] when you want the invariant: it
/// multiplies this result by a factor that uses the [`writhe`](crate::writhe).
/// [`all_a_state_circles`] and
/// [`all_b_state_circles`] give the loop counts of the two extreme
/// states. Read more on Wikipedia: [Bracket
/// polynomial](https://en.wikipedia.org/wiki/Bracket_polynomial).
///
/// # See also
///
/// [`jones_polynomial`] normalizes the bracket by writhe;
/// [`crate::writhe`] gives that signed crossing count.
///
/// # References
///
/// - Method: `docs/methods/bracket.md#kauffman_bracket`; kind published.
/// - Kauffman, L. H. (1987). State models and the Jones polynomial. Topology 26(3), 395-407. doi:10.1016/0040-9383(87)90009-7 Role: formula; locator: missing; not read (publication data only).
/// - Lickorish, W. B. R. (1997). An Introduction to Knot Theory. Graduate Texts in Mathematics. doi:10.1007/978-1-4612-0691-0 Role: see-also; locator: missing; not read (publication data only).
/// - Gap: source not read (read none, locator missing): kauffman1987, lickorish1997.
pub fn kauffman_bracket(pd: &PdCode) -> Result<LaurentPoly, Error> {
    let n = pd.crossing_count();
    if n > MAX_BRACKET_CROSSINGS {
        return Err(invalid(
            "pd",
            "too many crossings for the bracket state sum",
        ));
    }
    if n == 0 {
        return Ok(LaurentPoly::one());
    }
    if let Some(bracket) = two_strand_bracket(pd)? {
        return Ok(bracket);
    }
    let mut counts: StateCounts = [[0; MAX_BRACKET_CROSSINGS + 1]; LABELS];
    let mut most_loops = 0;
    for state in 0..(1_u32 << n) {
        let loops = count_state(pd, state, &mut counts)?;
        most_loops = most_loops.max(loops);
    }
    let delta = LaurentPoly::from_coefficients(-2, &[-1, 0, 0, 0, -1])?;
    let mut power = LaurentPoly::one();
    let mut out = LaurentPoly::zero();
    // Advance delta once per loop count, reusing each power for all A counts.
    for loops in 1..=most_loops {
        let row = counts.get(loops).ok_or_else(internal)?;
        for (a_count, count) in row.iter().enumerate().filter(|(_, c)| **c != 0) {
            let exponent = 2 * i32::try_from(a_count).map_err(|_| internal())?
                - i32::try_from(n).map_err(|_| internal())?;
            let term = power
                .checked_scale(i64::try_from(*count).map_err(|_| overflow())?)?
                .shifted(exponent)?;
            out = out.checked_add(&term)?;
        }
        if loops < most_loops {
            power = power.checked_mul(&delta)?;
        }
    }
    Ok(out)
}

/// Gives you the Jones polynomial, a well known knot formula. You need it to tell a knot from
/// its mirror image, and to tell many knots apart.
///
/// The Jones polynomial in `s = t^(1/2)`, obtained from the bracket by
/// `V = (-A^3)^(-w) <D>` and `A^k = s^(-k/2)`.
/// The input must have at most [`MAX_BRACKET_CROSSINGS`] crossings.
///
/// # Usage
///
/// Use this for the writhe-normalized invariant of a validated knot or link
/// with 0..=24 crossings. Work grows as `2^n` states.
/// Returned exponents are powers of `s = t^(1/2)`, not `t`; knots have even
/// exponents. Use `kauffman_bracket` for the unnormalized result in `A`.
///
/// # Errors
///
/// Returns [`Error::InvalidInput`] named `pd` above the crossing limit, or
/// [`Error::NoValue`] on overflow or insufficient polynomial storage.
///
/// # Examples
///
/// ```
/// use ricemath_knots::{BraidWord, LaurentPoly, braid_closure, jones_polynomial};
/// fn main() -> Result<(), ricemath_knots::Error> {
///     let pd = braid_closure(&BraidWord::new(2, &[1, 1, 1])?)?;
///     assert_eq!(jones_polynomial(&pd)?,
///                LaurentPoly::from_coefficients(2, &[1, 0, 0, 0, 1, 0, -1])?);
///     Ok(())
/// }
/// ```
///
/// # How it fits
///
/// It calls [`kauffman_bracket`] and [`writhe`](crate::writhe). For a
/// stronger two-letter invariant, use [`homfly_polynomial`](crate::homfly_polynomial).
/// [`alexander_polynomial`](crate::alexander_polynomial) needs much less work. Read more on
/// Wikipedia: [Jones polynomial](https://en.wikipedia.org/wiki/Jones_polynomial).
///
/// # See also
///
/// [`kauffman_bracket`] returns the state sum in `A`;
/// [`crate::knot_determinant`] gives `|Delta(-1)|` for knots.
///
/// # References
///
/// - Method: `docs/methods/bracket.md#jones_polynomial`; kind published.
/// - Jones, V. F. R. (1985). A polynomial invariant for knots via von Neumann algebras. Bulletin of the American Mathematical Society 12(1), 103-111. doi:10.1090/s0273-0979-1985-15304-2 Role: formula; locator: missing; not read (publication data only).
/// - Kauffman, L. H. (1987). State models and the Jones polynomial. Topology 26(3), 395-407. doi:10.1016/0040-9383(87)90009-7 Role: algorithm; locator: missing; not read (publication data only).
/// - Gap: source not read (read none, locator missing): jones1985, kauffman1987.
pub fn jones_polynomial(pd: &PdCode) -> Result<LaurentPoly, Error> {
    let bracket = kauffman_bracket(pd)?;
    let w = crate::diagram::writhe(pd);
    let low = bracket.low_exponent().ok_or_else(internal)?;
    let high = bracket.high_exponent().ok_or_else(internal)?;
    let start = (3 * w - high) / 2;
    let mut coefficients = [0_i64; crate::poly::LAURENT_TERMS];
    for (i, c) in bracket
        .coefficients()
        .iter()
        .enumerate()
        .filter(|(_, c)| **c != 0)
    {
        let k = low + i32::try_from(i).map_err(|_| internal())? - 3 * w;
        if k % 2 != 0 {
            return Err(internal());
        }
        let at = usize::try_from(-k / 2 - start).map_err(|_| internal())?;
        let slot = coefficients.get_mut(at).ok_or_else(internal)?;
        *slot = if w % 2 == 0 {
            *c
        } else {
            c.checked_neg().ok_or_else(overflow)?
        };
    }
    LaurentPoly::from_coefficients(start, &coefficients).map_err(|_| internal())
}

const STATE_LABELS: usize = 2 * crate::pd::MAX_CROSSINGS + 1;

fn extreme_state(pd: &PdCode, all_a: bool) -> (usize, bool) {
    let mut parent: [usize; STATE_LABELS] = core::array::from_fn(|i| i);
    let mut circles = pd.edge_count();
    for &[a, b, c, d] in pd.crossings() {
        let pairs = if all_a {
            [(a, b), (c, d)]
        } else {
            [(a, d), (b, c)]
        };
        for (u, v) in pairs {
            // Valid PdCode labels fit the full-size parent array, so joins cannot fail.
            if let Ok(merged) = join(&mut parent, u, v) {
                circles -= merged;
            }
        }
    }
    let adequate = pd.crossings().iter().all(|&[a, b, c, _]| {
        root(&parent, usize::from(a)) != root(&parent, usize::from(if all_a { c } else { b }))
    });
    (circles.max(1), adequate)
}

/// Tells you how many circles you get when you smooth every crossing the A way. You need it for
/// the adequacy tests and for the width of the bracket.
///
/// Counts circles after the A-smoothing `(a, b), (c, d)` at every crossing.
/// # Usage
/// Accepts all valid diagrams (up to 64 crossings); the empty unknot has one circle.
/// # Examples
/// ```
/// use ricemath_knots::{PdCode, bracket::all_a_state_circles};
/// assert_eq!(all_a_state_circles(&PdCode::unknot()), 1);
/// ```
/// # How it fits
///
/// [`is_plus_adequate`] uses this smoothing.
/// [`all_b_state_circles`] is the other end of the sum.
/// [`kauffman_bracket`] sums over every state, not only these two.
/// Read more on Wikipedia: [Bracket
/// polynomial](https://en.wikipedia.org/wiki/Bracket_polynomial).
///
/// # See also
/// [`all_b_state_circles`], [`is_plus_adequate`], [`kauffman_bracket`].
///
/// # References
///
/// - Method: `docs/methods/bracket.md#all_a_state_circles`; kind definition.
/// - Kauffman, L. H. (1987). State models and the Jones polynomial. Topology 26(3), 395-407. doi:10.1016/0040-9383(87)90009-7 Role: see-also; locator: missing; not read (publication data only).
/// - Complete: the register has no gap for this function.
#[must_use]
pub fn all_a_state_circles(pd: &PdCode) -> usize {
    extreme_state(pd, true).0
}

/// Tells you how many circles you get when you smooth every crossing the B way. You need it
/// together with `all_a_state_circles`.
///
/// Counts circles after the B-smoothing `(a, d), (b, c)` at every crossing.
/// # Usage
/// Accepts all valid diagrams (up to 64 crossings); the empty unknot has one circle.
/// # Examples
/// ```
/// use ricemath_knots::{PdCode, bracket::all_b_state_circles};
/// assert_eq!(all_b_state_circles(&PdCode::unknot()), 1);
/// ```
/// # How it fits
///
/// Use it together with [`all_a_state_circles`].
/// [`is_minus_adequate`] uses this smoothing.
///
/// # See also
/// [`all_a_state_circles`], [`is_minus_adequate`], [`kauffman_bracket`].
///
/// # References
///
/// - Method: `docs/methods/bracket.md#all_b_state_circles`; kind definition.
/// - Kauffman, L. H. (1987). State models and the Jones polynomial. Topology 26(3), 395-407. doi:10.1016/0040-9383(87)90009-7 Role: see-also; locator: missing; not read (publication data only).
/// - Complete: the register has no gap for this function.
#[must_use]
pub fn all_b_state_circles(pd: &PdCode) -> usize {
    extreme_state(pd, false).0
}

/// Tells you if a diagram passes the plus adequacy test. A diagram that passes it shows its
/// crossing count in the Jones polynomial. You need it to know how good a diagram is.
///
/// Tests whether the two A-smoothing arcs lie on distinct circles at every crossing.
/// # Usage
/// Accepts all valid diagrams: `a` and `c` must have distinct all-A roots.
/// # Examples
/// ```
/// use ricemath_knots::{PdCode, bracket::is_plus_adequate};
/// assert!(is_plus_adequate(&PdCode::unknot()));
/// ```
/// # How it fits
///
/// Call it together with [`is_minus_adequate`].
/// [`all_a_state_circles`] gives the circle count of the same
/// state. See [`kauffman_bracket`] for the state sum.
///
/// # See also
/// [`all_a_state_circles`], [`is_minus_adequate`], [`kauffman_bracket`].
///
/// # References
///
/// - Method: `docs/methods/bracket.md#is_plus_adequate`; kind published.
/// - Thistlethwaite, M. B. (1988). Kauffman's polynomial and alternating links. Topology 27(3), 311-318. doi:10.1016/0040-9383(88)90012-2 Role: formula; locator: missing; not read (publication data only).
/// - Lickorish, W. B. R. (1997). An Introduction to Knot Theory. Graduate Texts in Mathematics. doi:10.1007/978-1-4612-0691-0 Role: see-also; locator: missing; not read (publication data only).
/// - Gap: source not read (read none, locator missing): thistlethwaite1988, lickorish1997.
#[must_use]
pub fn is_plus_adequate(pd: &PdCode) -> bool {
    extreme_state(pd, true).1
}

/// Tells you if a diagram passes the minus adequacy test. It is the same test with the other
/// smoothing. You need it together with `is_plus_adequate`.
///
/// Tests whether the two B-smoothing arcs lie on distinct circles at every crossing.
/// # Usage
/// Accepts all valid diagrams: `a` and `b` must have distinct all-B roots.
/// # Examples
/// ```
/// use ricemath_knots::{PdCode, bracket::is_minus_adequate};
/// assert!(is_minus_adequate(&PdCode::unknot()));
/// ```
/// # How it fits
///
/// Use it with [`is_plus_adequate`].
/// [`all_b_state_circles`] gives the circle count of the all-B
/// state.
///
/// # See also
/// [`all_b_state_circles`], [`is_plus_adequate`], [`kauffman_bracket`].
///
/// # References
///
/// - Method: `docs/methods/bracket.md#is_minus_adequate`; kind published.
/// - Thistlethwaite, M. B. (1988). Kauffman's polynomial and alternating links. Topology 27(3), 311-318. doi:10.1016/0040-9383(88)90012-2 Role: formula; locator: missing; not read (publication data only).
/// - Lickorish, W. B. R. (1997). An Introduction to Knot Theory. Graduate Texts in Mathematics. doi:10.1007/978-1-4612-0691-0 Role: see-also; locator: missing; not read (publication data only).
/// - Gap: source not read (read none, locator missing): thistlethwaite1988, lickorish1997.
#[must_use]
pub fn is_minus_adequate(pd: &PdCode) -> bool {
    extreme_state(pd, false).1
}

#[cfg(test)]
mod mutant_tests {
    use super::{LABELS, join, root};

    #[test]
    fn highest_supported_label_can_be_joined() {
        // Given the maximum edge label, when joined, then it remains in the forest.
        let mut parent: [usize; LABELS] = core::array::from_fn(|i| i);
        assert_eq!(join(&mut parent, 48, 47), Ok(1));
        assert_eq!(root(&parent, 48), Ok(47));
        assert_eq!(join(&mut parent, 47, 48), Ok(0));
    }
}

#[cfg(test)]
mod tests {
    use super::{LABELS, MAX_BRACKET_CROSSINGS, StateCounts, count_state};
    use crate::PdCode;

    #[test]
    fn maximum_state_sum_accumulates_boundary_states() {
        // Given the maximum-size fallback diagram, when individual states are
        // accumulated, then both boundary columns and the largest loop row fit.
        let crossings = core::array::from_fn::<_, MAX_BRACKET_CROSSINGS, _>(|i| {
            let a = u8::try_from(2 * i + 1).unwrap();
            [a, a, a + 1, a + 1]
        });
        let pd = PdCode::new(&crossings).unwrap();
        let mut counts: StateCounts = [[0; MAX_BRACKET_CROSSINGS + 1]; LABELS];
        assert_eq!(count_state(&pd, 0, &mut counts), Ok(48));
        assert_eq!(counts.get(48).and_then(|row| row.get(24)), Some(&1));
        assert_eq!(count_state(&pd, 0, &mut counts), Ok(48));
        assert_eq!(counts.get(48).and_then(|row| row.get(24)), Some(&2));
        assert_eq!(count_state(&pd, 1, &mut counts), Ok(47));
        assert_eq!(counts.get(47).and_then(|row| row.get(23)), Some(&1));
        assert_eq!(count_state(&pd, (1 << 24) - 1, &mut counts), Ok(24));
        assert_eq!(counts.get(24).and_then(|row| row.first()), Some(&1));
    }
}
