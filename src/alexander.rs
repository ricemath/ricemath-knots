//! The Alexander polynomial, the Conway polynomial and the determinant of a knot.
//!
//! Status: planned. Row `ALEXANDER-AND-CONWAY` writes this module and its test file
//! `tests/alexander.rs`, and sets `status: implemented` in `spec/alexander.yaml`. Nothing else
//! is in this file yet.
//!
//! Functions to write (keep the signatures exactly; the spec file holds the formula, the
//! citations and the routes):
//!
//! ```text
//! pub const MAX_ALEXANDER_CROSSINGS: usize = 20;
//! pub fn alexander_polynomial(pd: &PdCode) -> Result<LaurentPoly, Error>
//! pub fn conway_polynomial(pd: &PdCode) -> Result<LaurentPoly, Error>
//! pub fn knot_determinant(pd: &PdCode) -> Result<u64, Error>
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
//! for t_k = 0, 1, ..., m: y_k = det of the integer matrix M(t_k) (fraction-free Bareiss in
//!   i128, a row swap when the pivot is 0 changes the sign; the exact division by the previous
//!   pivot); the m x m matrix of i128 is at most 19 x 19 (5.8 KB)
//! Newton divided differences on the nodes 0..=m: every division is exact in integers (the
//!   divided differences of an integer polynomial on integer nodes are integers)
//! expand the Newton form into the coefficients of t^0 .. t^m
//! ```
//!
//! Use checked arithmetic (an overflow is `Error::NoValue`). Normalize `D(t)`: multiply by
//! `+-t^k` so that the lowest exponent is minus the highest one and the value at `t = 1` is
//! `+1`. Example: the trefoil gives `t^-1 - 1 + t`.
//!
//! `conway_polynomial`: with the symmetric `D = c_0 + sum_k c_k (t^k + t^-k)` and
//! `u = z^2 + 2`, `t^k + t^-k = s_k(u)` where `s_0 = 2`, `s_1 = u`,
//! `s_k = u s_(k-1) - s_(k-2)`; the result is `c_0 + sum_k c_k s_k(z^2 + 2)`, a polynomial in
//! `z` from `z^0` up (so that `D(t) = nabla(t^(1/2) - t^(-1/2))`).
//!
//! `knot_determinant`: `|D(-1)|` (`LaurentPoly::evaluate`), as `u64`.
