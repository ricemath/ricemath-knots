//! The braid word problem and the Dehornoy order by handle reduction.
//!
//! Status: implemented. Spec `spec/dehornoy.yaml`. The test file is `tests/dehornoy.rs`.
//!
//! Functions (keep the signatures exactly; the spec file holds the formula, the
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

use crate::Error;
use crate::braid::BraidWord;
use crate::error::{invalid, no_value};
use core::cmp::Ordering;

/// The size of the work buffer, in letters.
pub const MAX_WORK_LETTERS: usize = 4096;

/// Finds the handle that ends first in `w`: the pair `(j, k)`.
fn find_handle(w: &[i8]) -> Option<(usize, usize)> {
    for (k, &wk) in w.iter().enumerate() {
        let i = wk.unsigned_abs();
        let head = w.get(..k)?;
        let near = head
            .iter()
            .rposition(|&x| x.unsigned_abs() == i || x.unsigned_abs() + 1 == i);
        if let Some(j) = near {
            if head.get(j).is_some_and(|&x| x == -wk) {
                return Some((j, k));
            }
        }
    }
    None
}

/// Reduces `buf[..n]` in place; returns the new length.
fn reduce_buf(buf: &mut [i8; MAX_WORK_LETTERS], mut n: usize) -> Result<usize, Error> {
    let mut scratch = [0_i8; MAX_WORK_LETTERS];
    loop {
        let Some((j, k)) = buf.get(..n).and_then(find_handle) else {
            return Ok(n);
        };
        let wj = *buf.get(j).ok_or_else(|| no_value("internal index"))?;
        let i = wj.unsigned_abs();
        let e = wj.signum();
        let mut m = 0_usize;
        let mut push = |l: i8, m: &mut usize| -> Result<(), Error> {
            let slot = scratch
                .get_mut(*m)
                .ok_or_else(|| no_value("the work word passes MAX_WORK_LETTERS letters"))?;
            *slot = l;
            *m += 1;
            Ok(())
        };
        for &l in buf.get(..j).unwrap_or(&[]) {
            push(l, &mut m)?;
        }
        for &l in buf.get(j + 1..k).unwrap_or(&[]) {
            if l.unsigned_abs() == i + 1 {
                let up = i8::try_from(i + 1).map_err(|_| no_value("letter"))?;
                let lo = i8::try_from(i).map_err(|_| no_value("letter"))?;
                push(-e * up, &mut m)?;
                push(l.signum() * lo, &mut m)?;
                push(e * up, &mut m)?;
            } else {
                push(l, &mut m)?;
            }
        }
        for &l in buf.get(k + 1..n).unwrap_or(&[]) {
            push(l, &mut m)?;
        }
        buf.get_mut(..m)
            .ok_or_else(|| no_value("internal index"))?
            .copy_from_slice(scratch.get(..m).ok_or_else(|| no_value("internal index"))?);
        n = m;
    }
}

/// Reduces the word `x` followed by `y` and returns the buffer and its length.
fn reduce_pair(x: &[i8], y: &[i8]) -> Result<([i8; MAX_WORK_LETTERS], usize), Error> {
    let mut buf = [0_i8; MAX_WORK_LETTERS];
    let mut n = 0_usize;
    for (slot, &l) in buf.iter_mut().zip(x.iter().chain(y)) {
        *slot = l;
        n += 1;
    }
    let n = reduce_buf(&mut buf, n)?;
    Ok((buf, n))
}

/// The reduced word of `b` by Dehornoy handle reduction (the handle that ends first).
///
/// The result has the strands of `b`.
///
/// # Errors
///
/// `Error::NoValue` when the work passes [`MAX_WORK_LETTERS`] letters or the result has more
/// than `MAX_LETTERS` letters.
///
/// # Example
///
/// ```
/// use ricemath_knots::BraidWord;
/// let b = BraidWord::new(3, &[1, 2, -1]).unwrap();
/// let r = ricemath_knots::dehornoy::handle_reduce(&b).unwrap();
/// assert_eq!(r.letters(), &[-2, 1, 2]);
/// ```
pub fn handle_reduce(b: &BraidWord) -> Result<BraidWord, Error> {
    let (buf, n) = reduce_pair(b.letters(), &[])?;
    let word = buf.get(..n).ok_or_else(|| no_value("internal index"))?;
    if word.len() > crate::braid::MAX_LETTERS {
        return Err(no_value(
            "the reduced word has more than MAX_LETTERS letters",
        ));
    }
    BraidWord::new(b.strands(), word)
}

/// True when the reduced word of `b` is empty.
///
/// # Errors
///
/// `Error::NoValue` when the work passes [`MAX_WORK_LETTERS`] letters.
///
/// # Example
///
/// ```
/// use ricemath_knots::BraidWord;
/// let b = BraidWord::new(3, &[1, 2, -2, -1]).unwrap();
/// assert!(ricemath_knots::dehornoy::is_trivial_braid(&b).unwrap());
/// ```
pub fn is_trivial_braid(b: &BraidWord) -> Result<bool, Error> {
    let (_, n) = reduce_pair(b.letters(), &[])?;
    Ok(n == 0)
}

/// Reduces `a^-1 b` after the strand check.
fn quotient(a: &BraidWord, b: &BraidWord) -> Result<([i8; MAX_WORK_LETTERS], usize), Error> {
    if a.strands() != b.strands() {
        return Err(invalid("b", "must have the strands of a"));
    }
    reduce_pair(a.inverse().letters(), b.letters())
}

/// True when `a` and `b` are the same braid: the reduced word of `a^-1 b` is empty.
///
/// # Errors
///
/// `Error::InvalidInput` (`b`) when the strands differ; `Error::NoValue` when the work passes
/// [`MAX_WORK_LETTERS`] letters.
///
/// # Example
///
/// ```
/// use ricemath_knots::BraidWord;
/// let a = BraidWord::new(3, &[1, 2, 1]).unwrap();
/// let b = BraidWord::new(3, &[2, 1, 2]).unwrap();
/// assert!(ricemath_knots::dehornoy::braids_equal(&a, &b).unwrap());
/// ```
pub fn braids_equal(a: &BraidWord, b: &BraidWord) -> Result<bool, Error> {
    let (_, n) = quotient(a, b)?;
    Ok(n == 0)
}

/// The Dehornoy order of `a` and `b`: `Less` when the reduced `a^-1 b` has positive letters
/// of smallest index, `Greater` when negative, `Equal` when it is empty.
///
/// # Errors
///
/// `Error::InvalidInput` (`b`) when the strands differ; `Error::NoValue` when the work passes
/// [`MAX_WORK_LETTERS`] letters.
///
/// # Example
///
/// ```
/// use core::cmp::Ordering;
/// use ricemath_knots::BraidWord;
/// let e = BraidWord::new(3, &[]).unwrap();
/// let p = BraidWord::new(3, &[1]).unwrap();
/// assert_eq!(ricemath_knots::dehornoy::sigma_compare(&e, &p).unwrap(), Ordering::Less);
/// ```
pub fn sigma_compare(a: &BraidWord, b: &BraidWord) -> Result<Ordering, Error> {
    let (buf, n) = quotient(a, b)?;
    let word = buf.get(..n).ok_or_else(|| no_value("internal index"))?;
    let Some(low) = word.iter().map(|l| l.unsigned_abs()).min() else {
        return Ok(Ordering::Equal);
    };
    let first = word.iter().find(|l| l.unsigned_abs() == low);
    Ok(if first.is_some_and(|l| *l > 0) {
        Ordering::Less
    } else {
        Ordering::Greater
    })
}
