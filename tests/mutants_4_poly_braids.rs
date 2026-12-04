//! Boundary checks for the equivalent polynomial and braid closure mutations.
#[cfg(test)]
mod common;

use ricemath_knots::{BraidWord, Error, LaurentPoly, braid_closure, writhe};

// Given zero and an extreme polynomial, when multiplied in either order, then zero is canonical.
#[test]
fn zero_product_at_exponent_and_coefficient_limits() {
    let zero = LaurentPoly::zero();
    let full = LaurentPoly::from_coefficients(i32::MAX - 127, &[i64::MAX; 128]).unwrap();
    for p in [
        zero,
        LaurentPoly::monomial(i64::MIN, i32::MIN),
        LaurentPoly::monomial(i64::MAX, i32::MAX),
        full,
    ] {
        for product in [zero.checked_mul(&p), p.checked_mul(&zero)] {
            let product = product.unwrap();
            assert_eq!(product, zero);
            assert_eq!(product.low_exponent(), None);
            assert_eq!(product.high_exponent(), None);
            assert!(product.coefficients().is_empty());
        }
    }
}

// Given factors of different lengths, when multiplied by one, then every occupied term survives.
#[test]
fn multiplication_by_one_preserves_boundary_terms() {
    let one = LaurentPoly::one();
    for p in [
        LaurentPoly::monomial(i64::MIN, i32::MIN),
        LaurentPoly::from_coefficients(-1, &[1, -1]).unwrap(),
        LaurentPoly::from_coefficients(i32::MAX - 127, &[1; 128]).unwrap(),
    ] {
        assert_eq!(p.checked_mul(&one), Ok(p));
        assert_eq!(one.checked_mul(&p), Ok(p));
    }
}

// Given the letters nearest zero, when validated and closed, then zero is refused and signs survive.
#[test]
fn closure_sign_boundary_excludes_zero() {
    for letters in [&[0][..], &[1, 0][..], &[0, -1][..]] {
        assert!(matches!(
            BraidWord::new(2, letters),
            Err(Error::InvalidInput {
                name: "letters",
                ..
            })
        ));
    }
    for letter in [-1, 1] {
        let braid = BraidWord::new(2, &[letter]).unwrap();
        assert_eq!(braid.letters(), &[letter]);
        let pd = braid_closure(&braid).unwrap();
        assert_eq!(pd.crossing_count(), 1);
        assert_eq!(pd.component_count(), 1);
        assert_eq!(writhe(&pd), i32::from(letter));
    }
}
