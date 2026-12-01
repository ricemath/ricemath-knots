//! Knot and braid invariants from caller-given diagrams, in exact integer arithmetic.
//!
//! A diagram is a [`PdCode`] (a planar diagram code of at most [`MAX_CROSSINGS`] (64)
//! crossings, checked for planarity, with its orientation and crossing signs) or the closure
//! of a [`BraidWord`]. Polynomial invariants come back as [`LaurentPoly`] (one variable) and
//! [`Poly2`] (two variables), with `i64` coefficients and checked arithmetic.
//!
//! This crate is at its start: `PLAN.md` in the repository lists the rows that build it.
//! Today the modules [`diagram`] (the component count, the writhe, the linking number) and
//! [`braids`] (the closure of a braid word, the exponent sum) are written. Each other function
//! module holds the description of the functions that a row writes (the Kauffman bracket and
//! the Jones polynomial, the Alexander and Conway polynomials, the HOMFLY-PT polynomial, the
//! braid word problem by handle reduction, Fox colourings, the mirror image and Seifert
//! circles); functions are called by their module path, for example
//! `ricemath_knots::diagram::writhe`.
//!
//! The crate holds no knot table: every value is computed from the diagram that the caller
//! gives. It is `no_std` without the default feature `std`, it allocates nothing, and it has
//! no dependency.
//!
//! ```
//! use ricemath_knots::{BraidWord, braid_closure, component_count, linking_number, writhe};
//! let hopf = braid_closure(&BraidWord::new(2, &[1, 1]).unwrap()).unwrap();
//! assert_eq!(component_count(&hopf), 2);
//! assert_eq!(linking_number(&hopf, 0, 1), Ok(1));
//! let figure_eight = braid_closure(&BraidWord::new(3, &[1, -2, 1, -2]).unwrap()).unwrap();
//! assert_eq!(writhe(&figure_eight), 0);
//! ```
#![cfg_attr(not(feature = "std"), no_std)]
#![forbid(unsafe_code)]

mod braid;
mod error;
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
pub use pd::{MAX_CROSSINGS, PdCode, Roles};
pub use poly::{
    LAURENT_TERMS, LaurentPoly, POLY2_V_MAX, POLY2_V_MIN, POLY2_Z_MAX, POLY2_Z_MIN, Poly2,
};

// Root-level re-exports of the functions. A function row adds nothing here: the report row of
// release 0.1 adds the re-exports of the functions that the other rows wrote.
pub use braids::{braid_closure, exponent_sum};
pub use diagram::{component_count, linking_number, writhe};

/// The crate version, from `Cargo.toml`.
pub const VERSION: &str = env!("CARGO_PKG_VERSION");

#[cfg(test)]
mod tests {
    #[test]
    fn version_is_set() {
        assert!(super::VERSION.contains('.'));
    }
}
