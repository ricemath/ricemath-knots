//! The closure of a braid word as a PD code, and the exponent sum.
//!
//! Status: implemented (seed). Spec `spec/braids.yaml`.

use crate::braid::{BraidWord, MAX_STRANDS};
use crate::error::{Error, invalid};
use crate::pd::{MAX_CROSSINGS, PdCode, Roles};

/// The closure of the braid word `b` as a PD code (design point C6 of `PLAN.md`).
///
/// The strands go up. Before the first letter the strand at position `p` (from 1) is on the
/// edge with id `p`; each letter `+-i` ends the edges at positions `i` and `i + 1` and starts
/// two new edges (ids `strands + 1, strands + 2, ...` in the order of the letters: first the
/// one that leaves at position `i + 1`, then the one that leaves at position `i`). The
/// strand from position `i` moves to position `i + 1`; it is the over strand for `+i` and
/// the under strand for `-i`. The closure joins the last edge at each position to the first
/// one. [`PdCode::from_oriented`] then gives the labels.
///
/// # Usage
///
/// Use this to feed a braid word into diagram invariants. `b` has 2..=16
/// strands and at most 64 letters, with `1 <= |letter| < strands`.
/// Every strand position must participate in a letter; an empty word cannot
/// be represented as a closure here. Use `exponent_sum` if only writhe is needed.
///
/// # Errors
///
/// `Error::InvalidInput` (`b`) when a strand position takes part in no letter (the closure
/// would hold a circle with no crossing; this includes the empty word).
///
/// # Examples
///
/// ```
/// use ricemath_knots::{BraidWord, braid_closure, writhe};
/// fn main() -> Result<(), ricemath_knots::Error> {
///     let b = BraidWord::new(2, &[1, 1, 1])?;
///     assert_eq!(writhe(&braid_closure(&b)?), 3);
///     Ok(())
/// }
/// ```
///
/// # See also
///
/// [`exponent_sum`] gets writhe without building a diagram;
/// [`BraidWord::new`] validates the input word.
pub fn braid_closure(b: &BraidWord) -> Result<PdCode, Error> {
    let n = b.strands();
    let mut touched = [false; MAX_STRANDS];
    for l in b.letters() {
        let i = usize::from(l.unsigned_abs());
        for p in [i - 1, i] {
            if let Some(t) = touched.get_mut(p) {
                *t = true;
            }
        }
    }
    if touched.iter().take(n).any(|t| !t) {
        return Err(invalid(
            "b",
            "every strand position must take part in a letter",
        ));
    }
    let mut cur = [0_u8; MAX_STRANDS];
    for (p, c) in cur.iter_mut().enumerate() {
        *c = u8::try_from(p + 1).unwrap_or(0);
    }
    let first = cur;
    let mut fresh = u8::try_from(n + 1).unwrap_or(0);
    let mut roles = [Roles::default(); MAX_CROSSINGS];
    for (slot, l) in roles.iter_mut().zip(b.letters()) {
        let i = usize::from(l.unsigned_abs()) - 1;
        let (Some(&a_in), Some(&b_in)) = (cur.get(i), cur.get(i + 1)) else {
            continue;
        };
        let (a_out, b_out) = (fresh, fresh.saturating_add(1));
        fresh = fresh.saturating_add(2);
        if let Some(c) = cur.get_mut(i + 1) {
            *c = a_out;
        }
        if let Some(c) = cur.get_mut(i) {
            *c = b_out;
        }
        *slot = if *l >= 0 {
            Roles {
                under_in: b_in,
                under_out: b_out,
                over_in: a_in,
                over_out: a_out,
                positive: true,
            }
        } else {
            Roles {
                under_in: a_in,
                under_out: a_out,
                over_in: b_in,
                over_out: b_out,
                positive: false,
            }
        };
    }
    let roles = roles.get_mut(..b.len()).unwrap_or(&mut []);
    for (last, start) in cur.iter().zip(&first).take(n) {
        for r in roles.iter_mut() {
            for e in [&mut r.under_out, &mut r.over_out] {
                if *e == *last {
                    *e = *start;
                }
            }
        }
    }
    PdCode::from_oriented(roles)
}

/// The exponent sum: the number of positive letters less the number of negative letters (the
/// writhe of the closure).
///
/// # Usage
///
/// Use this for the signed letter count of any validated `BraidWord`
/// (2..=16 strands, 0..=64 letters). The result is in -64..=64.
/// Count signs, not generator indices: `-2` contributes -1. Empty words give 0.
/// Use `braid_closure` when you also need the diagram.
///
/// # Examples
///
/// ```
/// use ricemath_knots::{BraidWord, exponent_sum};
/// let b = BraidWord::new(3, &[1, -2, 1, -2]).unwrap();
/// assert_eq!(exponent_sum(&b), 0);
/// ```
///
/// # See also
///
/// [`braid_closure`] constructs the diagram; [`crate::writhe`] counts its signed crossings.
#[must_use]
pub fn exponent_sum(b: &BraidWord) -> i32 {
    b.letters().iter().map(|l| i32::from(l.signum())).sum()
}
