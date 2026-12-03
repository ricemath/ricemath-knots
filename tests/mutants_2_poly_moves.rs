//! Regression tests for polynomial capacities, diagram endpoints, and reduction boundaries.
#[cfg(test)]
mod common;

use ricemath_knots::homfly::homfly_polynomial;
use ricemath_knots::moves::{is_alternating, remove_kinks, seifert_circle_count};
use ricemath_knots::{BraidWord, Error, LaurentPoly, PdCode, braid_closure, handle_reduce};

fn closure(strands: usize, letters: &[i8]) -> PdCode {
    braid_closure(&BraidWord::new(strands, letters).unwrap()).unwrap()
}

// Given a full coefficient window, when constructed and multiplied, then capacity is inclusive.
#[test]
fn full_laurent_window() {
    let coefficients = [1; 128];
    let p = LaurentPoly::from_coefficients(-64, &coefficients).unwrap();
    assert_eq!(p.low_exponent(), Some(-64));
    assert_eq!(p.high_exponent(), Some(63));
    assert_eq!(p.coefficients(), &coefficients);
    assert_eq!(p.checked_mul(&LaurentPoly::one()), Ok(p));
    assert!(matches!(p.checked_mul(&p), Err(Error::NoValue { .. })));
}

// Given leading padding at the exponent limit, when trimmed, then only occupied powers count.
#[test]
fn trimmed_exponent_limits() {
    assert_eq!(
        LaurentPoly::from_coefficients(i32::MAX - 1, &[0, 7]),
        Ok(LaurentPoly::monomial(7, i32::MAX))
    );
    assert!(LaurentPoly::from_coefficients(i32::MAX - 1, &[0, 7, 9]).is_err());
    assert!(LaurentPoly::from_coefficients(i32::MAX - 2, &[7, 0, 0, 9]).is_err());
    assert!(LaurentPoly::from_coefficients(i32::MAX, &[7, 9]).is_err());
}

// Given all 128 edge labels, when inspected, then closed two-strand braids have two circles.
#[test]
fn largest_diagram_endpoints() {
    let pd = closure(2, &[1; 64]);
    assert_eq!(pd.edge_count(), 128);
    assert_eq!(seifert_circle_count(&pd), 2);
    assert!(is_alternating(&pd));
}

// Given two disjoint kinks, when removed, then one extra crossing-free circle survives.
#[test]
fn split_kinks_keep_the_other_circle() {
    let pd = closure(4, &[1, 3]);
    assert_eq!(pd.component_count(), 2);
    assert_eq!(remove_kinks(&pd), Ok((PdCode::unknot(), 1)));
}

// Given a handle-free word at capacity, when reduced, then all 64 letters survive.
#[test]
fn reduced_word_at_capacity() {
    let b = BraidWord::new(2, &[1; 64]).unwrap();
    assert_eq!(handle_reduce(&b), Ok(b));
}

// Given twenty cancelling crossings, when HOMFLY is evaluated, then the two-circle unlink remains.
#[test]
fn homfly_at_crossing_limit() {
    let pd = closure(2, &[1, -1].repeat(10));
    assert_eq!(pd.crossing_count(), 20);
    let mut unlink = ricemath_knots::Poly2::zero();
    unlink.add_term(1, -1, -1).unwrap();
    unlink.add_term(-1, 1, -1).unwrap();
    assert_eq!(homfly_polynomial(&pd), Ok(unlink));
}
