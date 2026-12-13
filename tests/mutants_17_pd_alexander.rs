//! Boundary witnesses for the remaining diagram and polynomial mutants.
#[cfg(test)]
mod common;

use ricemath_knots::{LaurentPoly, PdCode, seifert_circle_count};

// Given 64 disjoint kinks with the last smoothing joining label 128 to 127,
// when Seifert circles are counted, then each kink contributes two circles.
#[test]
fn seifert_union_uses_the_last_label() {
    let mut crossings: Vec<[u8; 4]> = (0..64_u8)
        .map(|i| [2 * i + 1, 2 * i + 1, 2 * i + 2, 2 * i + 2])
        .collect();
    *crossings.last_mut().unwrap() = [128, 127, 127, 128];
    let pd = PdCode::new(&crossings).unwrap();
    // The first 63 smoothings each leave two loops; the last leaves one.
    assert_eq!(seifert_circle_count(&pd), 2 * 63 + 1);
}

// Given a nonzero polynomial at the exponent limit and a zero factor,
// when either multiplication order is used, then zero has no exponent overflow.
#[test]
fn zero_product_does_not_build_an_exponent_range() {
    let far = LaurentPoly::from_coefficients(i32::MAX - 1, &[1, 1]).unwrap();
    let zero = LaurentPoly::zero();
    assert_eq!(far.checked_mul(&zero).unwrap(), zero);
    assert_eq!(zero.checked_mul(&far).unwrap(), zero);
}
