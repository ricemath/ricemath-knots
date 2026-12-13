//! Boundary witnesses for the remaining diagram and polynomial mutants.
#[cfg(test)]
mod common;

use ricemath_knots::{LaurentPoly, PdCode, seifert_circle_count};

// Given a 64-crossing two-strand closure and every cyclic start of its labels,
// when Seifert circles are counted, then smoothing recovers the two strands.
#[test]
fn seifert_union_uses_the_last_label() {
    let word = ricemath_knots::BraidWord::new(2, &[1; 64]).unwrap();
    let original = ricemath_knots::braid_closure(&word).unwrap();
    for shift in 0..64_u8 {
        let crossings: Vec<[u8; 4]> = original
            .crossings()
            .iter()
            .map(|c| {
                c.map(|e| {
                    let base = if e <= 64 { 0 } else { 64 };
                    base + (e - base - 1 + shift) % 64 + 1
                })
            })
            .collect();
        let pd = PdCode::new(&crossings).unwrap();
        assert_eq!(seifert_circle_count(&pd), 2, "shift={shift}");
    }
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
