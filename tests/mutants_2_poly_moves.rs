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

// Given a wide product with late overflow, the checked arithmetic error retains its detail.
#[test]
fn wide_product_preserves_overflow_detail() {
    let mut a = [0; 128];
    let mut b = [0; 128];
    *a.first_mut().unwrap() = 1;
    *a.last_mut().unwrap() = i64::MAX;
    *b.first_mut().unwrap() = -1;
    *b.last_mut().unwrap() = 2;
    let left = LaurentPoly::from_coefficients(0, &a).unwrap();
    let right = LaurentPoly::from_coefficients(0, &b).unwrap();
    let overflow = LaurentPoly::monomial(i64::MAX, 0).checked_mul(&LaurentPoly::monomial(2, 0));
    assert!(matches!(overflow, Err(Error::NoValue { .. })));
    assert_eq!(left.checked_mul(&right), overflow);
}

// Given leading padding at the exponent limit, when trimmed, then only occupied powers count.
#[test]
fn trimmed_exponent_limits() {
    assert_eq!(
        LaurentPoly::from_coefficients(i32::MAX - 1, &[0, 7]),
        Ok(LaurentPoly::monomial(7, i32::MAX))
    );
    assert_eq!(
        LaurentPoly::from_coefficients(i32::MAX - 2, &[0, 0, 7]),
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

// Given sixteen split kinks, when summed, then no unused thirty-second delta power is needed.
#[test]
fn bracket_last_needed_delta_power() {
    let crossings: Vec<[u8; 4]> = (0..16_u8)
        .map(|i| [2 * i + 1, 2 * i + 1, 2 * i + 2, 2 * i + 2])
        .collect();
    let pd = PdCode::new(&crossings).unwrap();
    let delta = LaurentPoly::from_coefficients(-2, &[-1, 0, 0, 0, -1]).unwrap();
    let mut expected = LaurentPoly::monomial(1, 48);
    for _ in 0..15 {
        expected = expected.checked_mul(&delta).unwrap();
    }
    assert_eq!(ricemath_knots::kauffman_bracket(&pd), Ok(expected));
}

// Given 24 two-strand crossings, when evaluated, then the full state sum is exact.
#[test]
fn bracket_accepts_crossing_limit() {
    let n = 24;
    let pd = closure(2, &[1; 24]);
    let delta = LaurentPoly::from_coefficients(-2, &[-1, 0, 0, 0, -1]).unwrap();
    // The all-A state has two circles. With k B-smoothings there are k circles,
    // and binomial(n, k) states share that smoothing weight and circle count.
    let mut expected = delta.shifted(n).unwrap();
    let mut power = LaurentPoly::one();
    let mut choose = 1_i64;
    for k in 1..=n {
        choose = choose * i64::from(n - k + 1) / i64::from(k);
        expected = expected
            .checked_add(
                &power
                    .checked_scale(choose)
                    .unwrap()
                    .shifted(n - 2 * k)
                    .unwrap(),
            )
            .unwrap();
        if k < n {
            power = power.checked_mul(&delta).unwrap();
        }
    }
    assert_eq!(ricemath_knots::kauffman_bracket(&pd), Ok(expected));
}
