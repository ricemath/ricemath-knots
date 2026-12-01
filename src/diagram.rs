//! Invariants read directly from the crossing signs: the component count, the writhe and the
//! linking number.
//!
//! Status: implemented (seed). Spec `spec/diagram.yaml`.

use crate::error::{Error, invalid};
use crate::pd::PdCode;

/// The number of components of the diagram (1 for the unknot code).
///
/// # Example
///
/// ```
/// use ricemath_knots::{PdCode, component_count};
/// let hopf = PdCode::new(&[[3, 2, 4, 1], [2, 3, 1, 4]]).unwrap();
/// assert_eq!(component_count(&hopf), 2);
/// ```
#[must_use]
pub fn component_count(pd: &PdCode) -> usize {
    pd.component_count()
}

/// The writhe: the sum of the signs of all crossings.
///
/// # Example
///
/// ```
/// use ricemath_knots::{PdCode, writhe};
/// let trefoil = PdCode::new(&[[4, 2, 5, 1], [2, 6, 3, 5], [6, 4, 1, 3]]).unwrap();
/// assert_eq!(writhe(&trefoil), 3);
/// ```
#[must_use]
pub fn writhe(pd: &PdCode) -> i32 {
    (0..pd.crossing_count()).filter_map(|x| pd.sign(x)).sum()
}

/// The linking number of the components `i` and `j`: half the sum of the signs of the
/// crossings where one strand is of component `i` and the other of component `j`.
///
/// # Errors
///
/// `Error::InvalidInput` (`i`) when `i` is not below the component count;
/// `Error::InvalidInput` (`j`) when `j` is not below the component count or `j == i`.
///
/// # Example
///
/// ```
/// use ricemath_knots::{PdCode, linking_number};
/// let hopf = PdCode::new(&[[3, 2, 4, 1], [2, 3, 1, 4]]).unwrap();
/// assert_eq!(linking_number(&hopf, 0, 1), Ok(1));
/// ```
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
