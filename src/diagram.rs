//! Invariants read directly from the crossing signs: the component count, the writhe and the
//! linking number.
//!
//! Status: implemented (seed). Spec `spec/diagram.yaml`.

use crate::error::{Error, invalid};
use crate::pd::PdCode;

/// Tells you how many separate loops the diagram has. You need it to know if you have a knot
/// (one loop) or a link (more loops).
///
/// The number of components of the diagram (1 for the unknot code).
///
/// # Usage
///
/// Use for the number of link components in any valid diagram (at most 64 crossings).
/// The empty code is one unknot, not a link with zero components.
/// Use [`crate::seifert_circle_count`] for circles after oriented smoothing instead.
///
/// # Examples
///
/// ```
/// use ricemath_knots::{PdCode, component_count};
/// let hopf = PdCode::new(&[[3, 2, 4, 1], [2, 3, 1, 4]]).unwrap();
/// assert_eq!(component_count(&hopf), 2);
/// ```
///
/// # How it fits
///
/// Call it first to see if your diagram is a knot or a link. Use it before
/// [`linking_number`], because the two loop numbers `i` and `j` must be
/// below this count. The knot-only functions such as
/// [`alexander_polynomial`](crate::alexander_polynomial) refuse a diagram when this count is
/// not 1. Read more on Wikipedia: [Link (knot
/// theory)](https://en.wikipedia.org/wiki/Link_%28knot_theory%29).
///
/// # See also
///
/// [`PdCode::component_of`] identifies the component of an edge;
/// [`linking_number`] measures linking between two distinct components.
///
/// # References
///
/// - Method: `docs/methods/diagram.md#component_count`; kind definition.
/// - Complete: the register has no gap for this function.
#[must_use]
pub fn component_count(pd: &PdCode) -> usize {
    pd.component_count()
}

/// Tells you the sum of the signs of all crossings. It shows how much the diagram twists. You
/// need it to turn a bracket into a Jones polynomial.
///
/// The writhe: the sum of the signs of all crossings.
///
/// # Usage
///
/// Use for the signed crossing sum of any valid diagram (at most 64 crossings).
/// This counts signs, not crossings; opposite signs cancel.
/// Use [`linking_number`] when only crossings between two components should contribute.
///
/// # Examples
///
/// ```
/// use ricemath_knots::{PdCode, writhe};
/// let trefoil = PdCode::new(&[[4, 2, 5, 1], [2, 6, 3, 5], [6, 4, 1, 3]]).unwrap();
/// assert_eq!(writhe(&trefoil), 3);
/// ```
///
/// # How it fits
///
/// [`jones_polynomial`](crate::jones_polynomial) uses it to correct the bracket. For a braid,
/// [`exponent_sum`](crate::exponent_sum) gives the same number without a diagram. Use
/// [`linking_number`] when only the crossings between two loops must
/// count. [`mirror`](crate::mirror) gives the negative writhe. Read more on Wikipedia:
/// [Writhe](https://en.wikipedia.org/wiki/Writhe).
///
/// # See also
///
/// [`PdCode::sign`] gives one crossing's sign;
/// [`crate::mirror`] changes every sign.
///
/// # References
///
/// - Method: `docs/methods/diagram.md#writhe`; kind definition.
/// - Lickorish, W. B. R. (1997). An Introduction to Knot Theory. Graduate Texts in Mathematics. doi:10.1007/978-1-4612-0691-0 Role: see-also; locator: missing; not read.
/// - Complete: the register has no gap for this function.
#[must_use]
pub fn writhe(pd: &PdCode) -> i32 {
    (0..pd.crossing_count()).filter_map(|x| pd.sign(x)).sum()
}

/// Tells you how many times two loops of a link wind around each other. You need it when a link
/// has two or more loops.
///
/// The linking number of the components `i` and `j`: half the sum of the signs of the
/// crossings where one strand is of component `i` and the other of component `j`.
///
/// # Usage
///
/// Use for the integer linking number of two oriented components of a valid diagram
/// (at most 64 crossings). Component indices are zero-based, below the component count,
/// and must differ. Use [`writhe`] for the signed sum over all crossings instead.
/// A knot has only one component, so it has no valid pair of indices.
///
/// # Errors
///
/// `Error::InvalidInput` (`i`) when `i` is not below the component count;
/// `Error::InvalidInput` (`j`) when `j` is not below the component count or `j == i`.
///
/// # Examples
///
/// ```
/// use ricemath_knots::{PdCode, linking_number};
/// let hopf = PdCode::new(&[[3, 2, 4, 1], [2, 3, 1, 4]]).unwrap();
/// assert_eq!(linking_number(&hopf, 0, 1).unwrap(), 1);
/// ```
///
/// # How it fits
///
/// Use [`component_count`] first to know how many loops exist. Use
/// [`writhe`] when all crossings must count, also the ones of a loop with
/// itself. A link with linking number other than 0 cannot be pulled apart. Read more on
/// Wikipedia: [Linking number](https://en.wikipedia.org/wiki/Linking_number).
///
/// # See also
///
/// [`component_count`] bounds the component indices;
/// [`PdCode::component_of`] maps an edge label to its component.
///
/// # References
///
/// - Method: `docs/methods/diagram.md#linking_number`; kind definition.
/// - Lickorish, W. B. R. (1997). An Introduction to Knot Theory. Graduate Texts in Mathematics. doi:10.1007/978-1-4612-0691-0 Role: see-also; locator: missing; not read.
/// - Note: The spec also names Rolfsen, Knots and Links; it has no entry in works.toml.
/// - Complete: the register has no gap for this function.
pub fn linking_number(pd: &PdCode, i: usize, j: usize) -> Result<i32, Error> {
    let c = pd.component_count();
    if i >= c {
        return Err(invalid("i", "must be below the component count"));
    }
    if j >= c || j == i {
        return Err(invalid(
            "j",
            "must be below the component count and differ from i",
        ));
    }
    let mut sum = 0_i32;
    for x in 0..pd.crossing_count() {
        let Some(r) = pd.roles(x) else { continue };
        let (u, o) = (pd.component_of(r.under_in), pd.component_of(r.over_in));
        if (u, o) == (Some(i), Some(j)) || (u, o) == (Some(j), Some(i)) {
            sum += if r.positive { 1 } else { -1 };
        }
    }
    Ok(sum / 2)
}
