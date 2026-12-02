//! Exact oracle replay and algebraic identities for the unreduced Burau matrix.

#[cfg(test)]
mod common;

use ricemath_knots::dehornoy::{braids_equal, burau_matrix};
use ricemath_knots::{BraidWord, Error, LaurentPoly};

fn matrix(b: &BraidWord) -> Vec<LaurentPoly> {
    let mut out = vec![LaurentPoly::zero(); b.strands() * b.strands()];
    assert_eq!(burau_matrix(b, &mut out).unwrap(), out.len());
    out
}

#[test]
fn empty_word_is_identity() {
    let b = BraidWord::new(2, &[]).unwrap();
    let out = matrix(&b);
    for (k, p) in out.iter().enumerate() {
        assert_eq!(*p, LaurentPoly::monomial(i64::from(k / 2 == k % 2), 0));
    }
}
