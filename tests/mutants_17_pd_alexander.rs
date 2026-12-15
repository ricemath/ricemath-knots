//! Regression witnesses for the remaining PD and polynomial mutation boundaries.
#[cfg(test)]
mod common;

use ricemath_knots::{BraidWord, LaurentPoly, PdCode, braid_closure, seifert_circle_count};

// Given a braid with a final kink at the label limit, when smoothed, then each strand is a circle.
#[test]
fn seifert_final_kink_at_label_limit() {
    for sign in [-1, 1] {
        let mut letters = [sign; 64];
        letters[63] = 2;
        let pd = braid_closure(&BraidWord::new(3, &letters).unwrap()).unwrap();
        assert_eq!(pd.edge_count(), 128);
        assert_eq!(seifert_circle_count(&pd), 3);
    }
}

// Given a 64-crossing braid, when oriented smoothing removes crossings, then strands close alone.
#[test]
fn seifert_label_limit_preserves_every_braid_strand() {
    for strands in 2..=16 {
        for sign in [-1, 1] {
            let mut letters = [0; 64];
            for (index, letter) in letters.iter_mut().enumerate() {
                let generator = i8::try_from(index % (usize::from(strands) - 1) + 1).unwrap();
                *letter = if index % 2 == 0 {
                    generator
                } else {
                    sign * generator
                };
            }
            let pd = braid_closure(&BraidWord::new(strands, &letters).unwrap()).unwrap();
            assert_eq!(pd.edge_count(), 128);
            assert_eq!(seifert_circle_count(&pd), usize::from(strands));
        }
    }
}

// Given sparse polynomials, when multiplied, then trailing zeros preserve exponents and capacity.
#[test]
fn multiplication_keeps_highest_term_and_capacity() {
    let p = LaurentPoly::from_coefficients(-2, &[1, 0, 1]).unwrap();
    assert_eq!(p.checked_mul(&p).unwrap().coefficients(), &[1, 0, 2, 0, 1]);
    assert_eq!(p.checked_mul(&p).unwrap().low_exponent(), Some(-4));
    let wide = LaurentPoly::from_coefficients(0, &[1; 128]).unwrap();
    assert_eq!(wide.checked_mul(&LaurentPoly::one()).unwrap(), wide);
    assert!(wide.checked_mul(&p).is_err());
    let zero = LaurentPoly::zero();
    assert_eq!(zero.checked_mul(&wide).unwrap(), zero);
    assert_eq!(wide.checked_mul(&zero).unwrap(), zero);
}

// Given independently labelled crossing roles, when an incoming id repeats, then it is rejected.
#[test]
fn repeated_incoming_id_is_rejected() {
    let pd = PdCode::new(&[[1, 1, 2, 2]]).unwrap();
    let role = pd.roles(0).unwrap();
    assert!(PdCode::from_oriented(&[role, role]).is_err());
}

// Given zero and a monomial at either exponent limit, when multiplied, then zero stays exact.
#[test]
fn zero_product_at_exponent_limits() {
    let zero = LaurentPoly::zero();
    for exponent in [i32::MIN, i32::MAX] {
        let term = LaurentPoly::monomial(i64::MAX, exponent);
        assert_eq!(zero.checked_mul(&term).unwrap(), zero);
        assert_eq!(term.checked_mul(&zero).unwrap(), zero);
    }
}

// Given two nonzero monomials, when multiplied, then coefficients multiply and exponents add.
#[test]
fn monomial_product_has_one_term() {
    let a = LaurentPoly::monomial(3, -7);
    let b = LaurentPoly::monomial(-2, 9);
    assert_eq!(a.checked_mul(&b).unwrap(), LaurentPoly::monomial(-6, 2));
}

// Given two four-edge components, when successors are queried, then both wrap independently.
#[test]
fn component_successors_are_checked_without_a_walk_loop() {
    let pd = braid_closure(&BraidWord::new(2, &[1; 4]).unwrap()).unwrap();
    for (edge, next) in (1..=8).zip([2, 3, 4, 1, 6, 7, 8, 5]) {
        assert_eq!(pd.next_edge(edge), Some(next));
    }
    assert_eq!(pd.next_edge(0), None);
    assert_eq!(pd.next_edge(9), None);
}
