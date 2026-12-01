//! The braid word problem and the Dehornoy order by handle reduction.
//!
//! Status: planned. Row `DEHORNOY-HANDLE-REDUCTION` writes this module and its test file
//! `tests/dehornoy.rs`, and sets `status: implemented` in `spec/dehornoy.yaml`. Nothing else
//! is in this file yet.
//!
//! Functions to write (keep the signatures exactly; the spec file holds the formula, the
//! citations and the routes):
//!
//! ```text
//! pub const MAX_WORK_LETTERS: usize = 4096;
//! pub fn handle_reduce(b: &BraidWord) -> Result<BraidWord, Error>
//! pub fn is_trivial_braid(b: &BraidWord) -> Result<bool, Error>
//! pub fn braids_equal(a: &BraidWord, b: &BraidWord) -> Result<bool, Error>
//! pub fn sigma_compare(a: &BraidWord, b: &BraidWord) -> Result<core::cmp::Ordering, Error>
//! ```
//!
//! Handle reduction on a work buffer `[i8; MAX_WORK_LETTERS]` (no allocation):
//!
//! ```text
//! a handle is w_j .. w_k (j < k) with |w_j| = |w_k| = i, w_j = -w_k, and no letter between
//!   them with absolute value i or i - 1
//! choose the handle that ends first: the smallest k for which one exists; for that k, j is
//!   the nearest index left of k with |w_j| in {i, i - 1} (a handle only when |w_j| = i and
//!   w_j = -w_k)
//! reduce it: with e = sign of w_j, drop w_j and w_k and replace each letter d (i + 1) between
//!   them (d = +-1) by the three letters  -e (i + 1),  d i,  e (i + 1);  other letters stay
//! repeat until no handle is left
//! ```
//!
//! When the word passes `MAX_WORK_LETTERS` letters after a step: `Error::NoValue`.
//!
//! - `handle_reduce`: the reduced word, with the strands of `b`; `Error::NoValue` when it has
//!   more than `MAX_LETTERS` letters.
//! - `is_trivial_braid`: true when the reduced word is empty.
//! - `braids_equal`: `a.strands() != b.strands()` is `Error::InvalidInput` (`b`); true when
//!   the reduced word of `a^-1 b` (`BraidWord::inverse`, then the letters of `b`) is empty.
//! - `sigma_compare`: the same input rule; reduce `a^-1 b`; empty gives `Equal`; else the
//!   letters with the smallest absolute value in the reduced word all have one sign (a theorem
//!   of Dehornoy): positive gives `Less` (`a < b`), negative gives `Greater`.
//!
//! Example: `sigma_1 sigma_2 sigma_1^-1` reduces to `sigma_2^-1 sigma_1 sigma_2`.
