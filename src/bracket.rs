//! The Kauffman bracket and the Jones polynomial.
//!
//! Status: planned. Row `KAUFFMAN-BRACKET-AND-JONES` writes this module and its test file
//! `tests/bracket.rs`, and sets `status: implemented` in `spec/bracket.yaml`. Nothing else is
//! in this file yet.
//!
//! Functions to write (keep the signatures exactly; the spec file holds the formula, the
//! citations and the routes):
//!
//! ```text
//! pub const MAX_BRACKET_CROSSINGS: usize = 24;
//! pub fn kauffman_bracket(pd: &PdCode) -> Result<LaurentPoly, Error>
//! pub fn jones_polynomial(pd: &PdCode) -> Result<LaurentPoly, Error>
//! ```
//!
//! Input rule (both functions): `pd.crossing_count() <= MAX_BRACKET_CROSSINGS`, else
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
//! release build. The fixture diagrams have at most 15 crossings.
