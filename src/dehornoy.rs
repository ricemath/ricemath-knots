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

use crate::braid::BraidWord;
use crate::error::{invalid, no_value};
use crate::{Error, LaurentPoly};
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

/// Makes a braid word shorter without a change of the braid. You need it when you want a
/// simpler word.
///
/// The reduced word of `b` by Dehornoy handle reduction (the handle that ends first).
///
/// The result has the strands of `b`.
///
/// # Usage
///
/// Use this when you need a handle-reduced word with the same strand count.
/// Input is any validated `BraidWord` (2..=16 strands, 0..=64 letters).
/// Work may grow to 4096 letters; the returned word must fit 64 letters.
/// A reduced word is not a canonical equality key: use `braids_equal` to compare braids.
///
/// # Errors
///
/// `Error::NoValue` when the work passes [`MAX_WORK_LETTERS`] letters or the result has more
/// than `MAX_LETTERS` letters.
///
/// # Examples
///
/// ```
/// use ricemath_knots::{BraidWord, handle_reduce};
/// fn main() -> Result<(), ricemath_knots::Error> {
///     let b = BraidWord::new(3, &[1, 2, -1])?;
///     assert_eq!(handle_reduce(&b)?.letters(), &[-2, 1, 2]);
///     Ok(())
/// }
/// ```
///
/// # How it fits
///
/// [`is_trivial_braid`], [`braids_equal`] and
/// [`sigma_compare`] all call this reduction. Call it yourself when you
/// want to see the short word. Build the input with [`BraidWord::new`](crate::BraidWord::new).
/// Read more on Wikipedia: [Dehornoy order](https://en.wikipedia.org/wiki/Dehornoy_order).
///
/// # See also
///
/// [`is_trivial_braid`] checks identity without returning a word;
/// [`braids_equal`] compares braid elements rather than letter slices.
///
/// # References
///
/// - Method: `docs/methods/dehornoy.md#handle_reduce`; kind algorithm.
/// - Dehornoy, P. (1997). A Fast Method for Comparing Braids. Advances in Mathematics 125(2), 200-235. doi:10.1006/aima.1997.1605 Role: algorithm; locator: missing; not read.
/// - Artin, E. (1947). Theory of Braids. The Annals of Mathematics 48(1), 101. doi:10.2307/1969218 Role: see-also; locator: missing; not read.
/// - Note: The spec cites Dehornoy 1997 and Artin 1947 as not read. The code is the handle reduction of the spec formula; the register does not show that it matches the paper.
/// - Gap: source not read (read none, locator missing): dehornoy1997, artin1947.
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

/// Tells you if a braid does nothing, so that it is the same as no crossings at all. You need
/// it to test a long word.
///
/// True when the reduced word of `b` is empty.
///
/// # Usage
///
/// Use this to decide whether a validated `BraidWord` represents identity
/// (2..=16 strands, 0..=64 input letters; at most 4096 work letters).
/// A nonempty word can represent identity; `BraidWord::is_empty` only checks
/// stored length. Use `handle_reduce` if you also need the reduced word.
///
/// # Errors
///
/// `Error::NoValue` when the work passes [`MAX_WORK_LETTERS`] letters.
///
/// # Examples
///
/// ```
/// use ricemath_knots::{BraidWord, is_trivial_braid};
/// fn main() -> Result<(), ricemath_knots::Error> {
///     let b = BraidWord::new(3, &[1, 2, -2, -1])?;
///     assert!(is_trivial_braid(&b)?);
///     Ok(())
/// }
/// ```
///
/// # How it fits
///
/// It uses [`handle_reduce`]. To compare two words, use
/// [`braids_equal`]. To order two braids, use
/// [`sigma_compare`].
///
/// # See also
///
/// [`handle_reduce`] returns a reduced word; [`BraidWord::is_empty`] checks stored length.
///
/// # References
///
/// - Method: `docs/methods/dehornoy.md#is_trivial_braid`; kind algorithm.
/// - Dehornoy, P. (1997). A Fast Method for Comparing Braids. Advances in Mathematics 125(2), 200-235. doi:10.1006/aima.1997.1605 Role: algorithm; locator: missing; not read.
/// - Note: The claim that a word without handles is trivial only when empty is the theorem of the cited paper, which nobody read here.
/// - Gap: source not read (read none, locator missing): dehornoy1997.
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

/// Tells you if two braid words give the same braid, even when they look different. You need it
/// to compare two words.
///
/// True when `a` and `b` are the same braid: the reduced word of `a^-1 b` is empty.
///
/// # Usage
///
/// Use this to compare braid elements rather than their written words.
/// Both inputs are validated words on the same 2..=16 strands, each with
/// 0..=64 letters; reduction allows up to 4096 work letters. Different
/// strand counts are an error, not false. Use `sigma_compare` for ordering.
///
/// # Errors
///
/// `Error::InvalidInput` (`b`) when the strands differ; `Error::NoValue` when the work passes
/// [`MAX_WORK_LETTERS`] letters.
///
/// # Examples
///
/// ```
/// use ricemath_knots::{BraidWord, braids_equal};
/// fn main() -> Result<(), ricemath_knots::Error> {
///     let a = BraidWord::new(3, &[1, 2, 1])?;
///     let b = BraidWord::new(3, &[2, 1, 2])?;
///     assert!(braids_equal(&a, &b)?);
///     Ok(())
/// }
/// ```
///
/// # How it fits
///
/// It builds on [`handle_reduce`] and the same test as
/// [`is_trivial_braid`]. [`sigma_compare`] goes
/// one step further and tells you which braid is smaller. Read more on Wikipedia: [Braid
/// group](https://en.wikipedia.org/wiki/Braid_group).
///
/// # See also
///
/// [`sigma_compare`] orders the elements; [`is_trivial_braid`] compares with identity.
///
/// # References
///
/// - Method: `docs/methods/dehornoy.md#braids_equal`; kind algorithm.
/// - Dehornoy, P. (1997). A Fast Method for Comparing Braids. Advances in Mathematics 125(2), 200-235. doi:10.1006/aima.1997.1605 Role: algorithm; locator: missing; not read.
/// - Artin, E. (1947). Theory of Braids. The Annals of Mathematics 48(1), 101. doi:10.2307/1969218 Role: see-also; locator: missing; not read.
/// - Gap: source not read (read none, locator missing): dehornoy1997, artin1947.
pub fn braids_equal(a: &BraidWord, b: &BraidWord) -> Result<bool, Error> {
    let (_, n) = quotient(a, b)?;
    Ok(n == 0)
}

/// Tells you which of two braids is smaller in the Dehornoy order. You need it to sort braids.
///
/// The Dehornoy order of `a` and `b`: `Less` when the reduced `a^-1 b` has positive letters
/// of smallest index, `Greater` when negative, `Equal` when it is empty.
///
/// # Usage
///
/// Use this for the Dehornoy order on braid elements, not lexicographic
/// letter order. Both inputs have the same 2..=16 strands and 0..=64
/// letters each; reduction allows up to 4096 work letters. Different strand
/// counts are an error. Use `braids_equal` if only equality is needed.
///
/// # Errors
///
/// `Error::InvalidInput` (`b`) when the strands differ; `Error::NoValue` when the work passes
/// [`MAX_WORK_LETTERS`] letters.
///
/// # Examples
///
/// ```
/// use ricemath_knots::{BraidWord, sigma_compare};
/// fn main() -> Result<(), ricemath_knots::Error> {
///     let e = BraidWord::new(3, &[])?;
///     let p = BraidWord::new(3, &[1])?;
///     assert_eq!(sigma_compare(&e, &p)?, core::cmp::Ordering::Less);
///     Ok(())
/// }
/// ```
///
/// # How it fits
///
/// It uses [`handle_reduce`]. Use [`braids_equal`]
/// when you only need a yes or no. Both words need the same strand count. Read more on
/// Wikipedia: [Dehornoy order](https://en.wikipedia.org/wiki/Dehornoy_order).
///
/// # See also
///
/// [`braids_equal`] checks equality only; [`handle_reduce`] exposes a reduced word.
///
/// # References
///
/// - Method: `docs/methods/dehornoy.md#sigma_compare`; kind algorithm.
/// - Dehornoy, P. (1997). A Fast Method for Comparing Braids. Advances in Mathematics 125(2), 200-235. doi:10.1006/aima.1997.1605 Role: algorithm; locator: missing; not read.
/// - Note: The spec also names the book Ordering Braids; it has no entry in works.toml because its publication data were not checked.
/// - Gap: source not read (read none, locator missing): dehornoy1997.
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

/// Gives you the Burau matrix of a braid: a table of polynomials that describes the braid. You
/// need it for algebra work on braids.
///
/// The unreduced Burau matrix over the Laurent polynomials in `t`.
///
/// # Usage
///
/// Write `b.strands() * b.strands()` entries row-major; return that count. From the identity,
/// letters multiply on the right: `+i` uses the block `[[1-t, t], [1, 0]]`,
/// and `-i` uses `[[0, 1], [t^-1, 1-t^-1]]`. Entries beyond the matrix are untouched.
///
/// # Errors
///
/// Returns [`Error::InvalidInput`] named `out` if the buffer is too short.
/// Returns [`Error::NoValue`] on intermediate term capacity or `i64` overflow;
/// on that error `out` may be partly written.
///
/// # Examples
///
/// ```
/// use ricemath_knots::{BraidWord, LaurentPoly};
/// use ricemath_knots::dehornoy::burau_matrix;
/// let b = BraidWord::new(2, &[1])?;
/// let mut out = [LaurentPoly::zero(); 4];
/// assert_eq!(burau_matrix(&b, &mut out)?, 4);
/// assert_eq!(out[0].coefficients(), &[1, -1]);
/// # Ok::<(), ricemath_knots::Error>(())
/// ```
///
/// # How it fits
///
/// It works on a [`BraidWord::new`](crate::BraidWord::new) and does not need a diagram. Each
/// entry is a Laurent polynomial, the same type as the output of
/// [`alexander_polynomial`](crate::alexander_polynomial). To test if two words give the same
/// braid, use [`braids_equal`]. Read more on Wikipedia: [Burau
/// representation](https://en.wikipedia.org/wiki/Burau_representation).
///
/// # See also
///
/// [`braids_equal`] decides equality; [`crate::LaurentPoly`] provides checked arithmetic.
///
/// # References
///
/// - Method: `docs/methods/dehornoy.md#burau_matrix`; kind published.
/// - Burau, W. (1935). Über Zopfgruppen und gleichsinnig verdrillte Verkettungen. Abhandlungen aus dem Mathematischen Seminar der Universität Hamburg 11(1), 179-186. doi:10.1007/bf02940722 Role: formula; locator: missing; not read.
/// - Birman, J. S. (1975). Braids, Links, and Mapping Class Groups. (AM-82). Princeton University Press. doi:10.1515/9781400881420 Role: see-also; locator: missing; not read.
/// - Note: The spec names Burau with the year 1936 and Birman with 1974; the register gives 1935 and 1975, which are used here. The code multiplies by one block for each letter on the right; the blocks are in the section.
/// - Gap: source not read (read none, locator missing): burau1935, birman1975.
pub fn burau_matrix(b: &BraidWord, out: &mut [LaurentPoly]) -> Result<usize, Error> {
    let n = b.strands();
    let count = n * n;
    let matrix = out
        .get_mut(..count)
        .ok_or_else(|| invalid("out", "the matrix needs strands squared entries"))?;
    matrix.fill(LaurentPoly::zero());
    for entry in matrix.iter_mut().step_by(n + 1) {
        *entry = LaurentPoly::one();
    }
    for &letter in b.letters() {
        let i = usize::from(letter.unsigned_abs()) - 1;
        for row in matrix.chunks_exact_mut(n) {
            let left = *row.get(i).ok_or_else(|| no_value("matrix index"))?;
            let right = *row.get(i + 1).ok_or_else(|| no_value("matrix index"))?;
            let (new_left, new_right) = if letter > 0 {
                let shifted = left.shifted(1)?;
                (left.checked_sub(&shifted)?.checked_add(&right)?, shifted)
            } else {
                let shifted = right.shifted(-1)?;
                (shifted, left.checked_add(&right.checked_sub(&shifted)?)?)
            };
            *row.get_mut(i).ok_or_else(|| no_value("matrix index"))? = new_left;
            *row.get_mut(i + 1).ok_or_else(|| no_value("matrix index"))? = new_right;
        }
    }
    Ok(count)
}

#[cfg(test)]
mod mutant_tests {
    use super::find_handle;

    // Given words with and without handles, when searched, then only opposite endpoints match.
    #[test]
    fn handle_search_returns_only_existing_endpoints() {
        assert_eq!(find_handle(&[]), None);
        assert_eq!(find_handle(&[1]), None);
        assert_eq!(find_handle(&[1, 2, 1]), None);
        assert_eq!(find_handle(&[1, -1]), Some((0, 1)));
        assert_eq!(find_handle(&[2, 1, -2]), None);
        assert_eq!(find_handle(&[2, 1, -1, -2]), Some((1, 2)));
    }
}
