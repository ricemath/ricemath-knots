//! Boundary witnesses for the remaining diagram and polynomial mutations.
#[cfg(test)]
mod common;

use ricemath_knots::{BraidWord, LaurentPoly, PdCode, braid_closure, seifert_circle_count};

#[test]
fn multiplication_keeps_the_highest_convolution_term() {
    // Given two binomials, when multiplied, then the degree-two coefficient is retained.
    let p = LaurentPoly::from_coefficients(-1, &[1, 1]).unwrap();
    assert_eq!(
        p.checked_mul(&p).unwrap(),
        LaurentPoly::from_coefficients(-2, &[1, 2, 1]).unwrap()
    );
}

#[test]
fn seifert_smoothing_keeps_the_largest_label() {
    // Given the 64-crossing two-strand closure, when labels rotate within either component,
    // then oriented smoothing still gives the two braid strands.
    let pd = braid_closure(&BraidWord::new(2, &[1; 64]).unwrap()).unwrap();
    for shift in 0..64_u8 {
        let cr: Vec<[u8; 4]> = pd
            .crossings()
            .iter()
            .map(|crossing| {
                crossing.map(|edge| {
                    let base = if edge <= 64 { 0 } else { 64 };
                    base + (edge - base - 1 + shift) % 64 + 1
                })
            })
            .collect();
        let rotated = PdCode::new(&cr).unwrap();
        assert_eq!(seifert_circle_count(&rotated), 2, "shift {shift}");
    }
}
