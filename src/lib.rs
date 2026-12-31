//! Knot and braid invariants from caller-given diagrams, in exact integer arithmetic.
//!
//! A diagram is a [`PdCode`] (a planar diagram code of at most [`MAX_CROSSINGS`] (64)
//! crossings, checked for planarity, with its orientation and crossing signs) or the closure
//! of a [`BraidWord`]. Polynomial invariants come back as [`LaurentPoly`] (one variable) and
//! [`Poly2`] (two variables), with `i64` coefficients and checked arithmetic.
//!
//! The functions are in the modules [`diagram`] (the component count, the writhe, the linking
//! number), [`braids`] (the closure of a braid word, the exponent sum), [`bracket`] (the
//! Kauffman bracket and the Jones polynomial), [`alexander`] (the Alexander and Conway
//! polynomials, the knot determinant), [`homfly`] (the HOMFLY-PT polynomial), [`dehornoy`]
//! (the braid word problem and the Dehornoy order by handle reduction), [`colorings`] (Fox
//! colourings) and [`moves`] (the mirror image, Seifert circles, the alternating test). Every
//! public function and constant of these modules is also exported at the crate root, for
//! example `ricemath_knots::writhe`. `docs/validation-report.json` in the repository counts
//! the reference rows that each function equals.
//!
//! The crate holds no knot table: every value is computed from the diagram that the caller
//! gives. It is `no_std` without the default feature `std`, it allocates nothing, and it has
//! It uses the shared `ricemath-core` number type and allocates nothing.
//! The `_f32` forms take `f32`. The `_ratio` forms take integers and exact ratios ([`ExactNumber`]).
//!
//! ```
//! use ricemath_knots::{BraidWord, braid_closure, component_count, linking_number, writhe};
//! let hopf = braid_closure(&BraidWord::new(2, &[1, 1]).unwrap()).unwrap();
//! assert_eq!(component_count(&hopf), 2);
//! assert_eq!(linking_number(&hopf, 0, 1), Ok(1));
//! let figure_eight = braid_closure(&BraidWord::new(3, &[1, -2, 1, -2]).unwrap()).unwrap();
//! assert_eq!(writhe(&figure_eight), 0);
//! ```
//!
//! One function of each other function module, through the root path:
//!
//! ```
//! use ricemath_knots::{
//!     BraidWord, braid_closure, fox_coloring_count, homfly_polynomial, is_trivial_braid,
//!     jones_polynomial, knot_determinant, seifert_circle_count,
//! };
//! let word = BraidWord::new(2, &[1, 1, 1]).unwrap();
//! let trefoil = braid_closure(&word).unwrap();
//! assert!(!jones_polynomial(&trefoil).unwrap().is_zero());
//! assert_eq!(knot_determinant(&trefoil).unwrap(), 3);
//! assert!(!homfly_polynomial(&trefoil).unwrap().is_zero());
//! assert!(!is_trivial_braid(&word).unwrap());
//! assert_eq!(fox_coloring_count(&trefoil, 3).unwrap(), 9);
//! assert_eq!(seifert_circle_count(&trefoil), 2);
//! ```
#![cfg_attr(not(feature = "std"), no_std)]
#![forbid(unsafe_code)]

mod braid;
mod error;
mod number;
mod pd;
mod poly;

pub mod alexander;
pub mod bracket;
pub mod braids;
pub mod colorings;
pub mod dehornoy;
pub mod diagram;
pub mod homfly;
pub mod moves;

pub use braid::{BraidWord, MAX_LETTERS, MAX_STRANDS};
pub use error::Error;
pub use number::{ExactNumber, Fraction};
pub use pd::{MAX_CROSSINGS, PdCode, Roles};
pub use poly::{
    LAURENT_TERMS, LaurentPoly, POLY2_V_MAX, POLY2_V_MIN, POLY2_Z_MAX, POLY2_Z_MIN, Poly2,
};

// Root-level re-exports of the public functions and constants of the function modules.
pub use alexander::{
    MAX_ALEXANDER_CROSSINGS, alexander_polynomial, arf_invariant, conway_polynomial,
    knot_determinant,
};
pub use bracket::{
    MAX_BRACKET_CROSSINGS, all_a_state_circles, all_b_state_circles, is_minus_adequate,
    is_plus_adequate, jones_polynomial, kauffman_bracket,
};
pub use braids::{braid_closure, exponent_sum};
pub use colorings::{
    fox_coloring_count, fox_coloring_count_mod, is_fox_colorable, is_tricolorable,
};
pub use dehornoy::{
    MAX_WORK_LETTERS, braids_equal, burau_matrix, handle_reduce, is_trivial_braid, sigma_compare,
};
pub use diagram::{component_count, linking_number, writhe};
pub use homfly::{MAX_HOMFLY_CROSSINGS, braid_index_lower_bound, homfly_polynomial};
pub use moves::{is_alternating, kink_count, mirror, remove_kinks, seifert_circle_count};

/// The crate version, from `Cargo.toml`.
pub const VERSION: &str = env!("CARGO_PKG_VERSION");

#[cfg(test)]
mod tests {
    #[test]
    fn version_is_set() {
        assert_eq!(super::VERSION, "0.1.2");
        let lock = include_str!("../Cargo.lock");
        assert!(lock.contains("name = \"ricemath-knots\"\nversion = \"0.1.2\"\n"));
        assert!(include_str!("../CITATION.cff").contains("\nversion: 0.1.2\n"));
        // The release removed the publish guard from the root manifest.
        assert!(!include_str!("../Cargo.toml").contains("\npublish = false\n"));
    }
}
