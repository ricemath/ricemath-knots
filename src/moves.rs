//! The mirror image, the Seifert circles and the alternating test.
//!
//! Status: planned. Row `MIRROR-SEIFERT-ALTERNATING` writes this module and its test file
//! `tests/moves.rs`, and sets `status: implemented` in `spec/moves.yaml`. Nothing else is in
//! this file yet.
//!
//! Functions to write (keep the signatures exactly; the spec file holds the formula, the
//! citations and the routes):
//!
//! ```text
//! pub fn mirror(pd: &PdCode) -> PdCode
//! pub fn seifert_circle_count(pd: &PdCode) -> usize
//! pub fn is_alternating(pd: &PdCode) -> bool
//! ```
//!
//! - `mirror`: every crossing changed (`PdCode::switched` for each crossing); the labels stay.
//! - `seifert_circle_count`: the circles of the oriented smoothing of every crossing:
//!   union-find on the labels `1..=2n`, joining `under_in` with `over_out` and `over_in` with
//!   `under_out` at each crossing (`PdCode::roles`); the number of classes. The unknot code
//!   gives 1.
//! - `is_alternating`: true when every edge has one end at an under position (`a` or `c`) and
//!   the other end at an over position (`b` or `d`); the unknot code gives true.
