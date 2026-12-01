//! The HOMFLY-PT polynomial.
//!
//! Status: planned. Row `HOMFLY-PT-POLYNOMIAL` writes this module and its test file
//! `tests/homfly.rs`, and sets `status: implemented` in `spec/homfly.yaml`. Nothing else is in
//! this file yet.
//!
//! Functions to write (keep the signatures exactly; the spec file holds the formula, the
//! citations and the routes):
//!
//! ```text
//! pub const MAX_HOMFLY_CROSSINGS: usize = 20;
//! pub fn homfly_polynomial(pd: &PdCode) -> Result<Poly2, Error>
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
