//! Boundary witnesses for the Alexander, PD, colouring, move and product mutations.
#[cfg(test)]
mod common;

use ricemath_knots::{
    BraidWord, LaurentPoly, PdCode, alexander_polynomial, braid_closure, is_alternating,
    knot_determinant, seifert_circle_count,
};

fn closure(strands: usize, letters: &[i8]) -> PdCode {
    braid_closure(&BraidWord::new(strands, letters).unwrap()).unwrap()
}

// Given the torus knot T(2, n) for odd n, when its Alexander polynomial is computed, then it is
// (t^n + 1) / (t + 1), centred: n alternating unit coefficients from t^-(n-1)/2, and |D(-1)| = n.
#[test]
fn torus_two_strand_alexander_up_to_the_crossing_limit() {
    for n in (3_usize..=19).step_by(2) {
        let expected: Vec<i64> = (0..n).map(|i| if i % 2 == 0 { 1 } else { -1 }).collect();
        let low = -i32::try_from((n - 1) / 2).unwrap();
        for sign in [1_i8, -1] {
            let pd = closure(2, &vec![sign; n]);
            let poly = alexander_polynomial(&pd).unwrap();
            assert_eq!(
                poly,
                LaurentPoly::from_coefficients(low, &expected).unwrap()
            );
            assert_eq!(knot_determinant(&pd).unwrap(), u64::try_from(n).unwrap());
        }
    }
}

// Given a closed two-strand braid with the largest crossing count, when its Seifert circles are
// counted, then the label 2n = 128 is joined and the two braid strands give two circles.
#[test]
fn seifert_count_uses_the_largest_label() {
    for n in [63_usize, 64] {
        let pd = closure(2, &vec![1; n]);
        assert_eq!(seifert_circle_count(&pd), 2);
        assert!(is_alternating(&pd));
        let pd = closure(3, &vec![1, 2].repeat(n / 2));
        assert_eq!(seifert_circle_count(&pd), 3);
    }
    // A third strand met by one crossing is a Seifert circle of one edge; moving that crossing
    // through the word moves the lone edge through the labels, up to the top labels 127 and 128.
    for at in 0..64 {
        for third in [2_i8, -2] {
            let mut letters = vec![1_i8; 63];
            letters.insert(at, third);
            let pd = closure(3, &letters);
            assert_eq!(pd.crossing_count(), 64);
            assert_eq!(seifert_circle_count(&pd), 3, "letter {third} at {at}");
        }
    }
}

// Given a PD code built from a braid closure, when its crossings are passed to PdCode::new again,
// then the same code is accepted with the same traversal and orientation.
#[test]
fn closure_round_trip_keeps_traversal() {
    let words: [(usize, &[i8]); 6] = [
        (2, &[1, 1, 1]),
        (3, &[1, -2, 1, -2]),
        (3, &[1, 1, 2, -1, 2]),
        (4, &[1, 2, 3, -1, 2, -3, 1]),
        (4, &[1, -2, 3, 1, -2, 3, 2, 2]),
        (5, &[1, 2, 3, 4, -1, -2, -3, -4, 1, 3]),
    ];
    for (strands, letters) in words {
        let pd = closure(strands, letters);
        let crossings: Vec<[u8; 4]> = (0..pd.crossing_count())
            .map(|x| pd.crossings().get(x).copied().unwrap())
            .collect();
        let again = PdCode::new(&crossings).unwrap();
        assert_eq!(again, pd);
        for edge in 0..=u8::try_from(2 * pd.crossing_count() + 1).unwrap() {
            assert_eq!(again.next_edge(edge), pd.next_edge(edge));
        }
        for x in 0..pd.crossing_count() {
            assert_eq!(again.roles(x), pd.roles(x));
        }
    }
}

// Given zero operands and a product of exactly LAURENT_TERMS coefficients, when multiplied, then
// zero gives zero and the full-length product is accepted.
#[test]
fn product_of_zero_and_full_length() {
    let zero = LaurentPoly::zero();
    let one = LaurentPoly::one();
    assert_eq!(zero.checked_mul(&zero), Ok(LaurentPoly::zero()));
    assert_eq!(zero.checked_mul(&one), Ok(LaurentPoly::zero()));
    assert_eq!(one.checked_mul(&zero), Ok(LaurentPoly::zero()));
    let a = LaurentPoly::from_coefficients(-3, &[1; 64]).unwrap();
    let b = LaurentPoly::from_coefficients(2, &[1; 65]).unwrap();
    let product = a.checked_mul(&b).unwrap();
    assert_eq!(product.coefficients().len(), 128);
    assert_eq!(product.coefficients().first(), Some(&1));
    assert_eq!(product.coefficients().last(), Some(&1));
    assert_eq!(product.coefficients().get(63), Some(&64));
}
