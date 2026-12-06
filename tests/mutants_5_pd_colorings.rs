//! Regression boundaries for the PD, colouring and polynomial mutation audit.
#[cfg(test)]
mod common;

use ricemath_knots::colorings::{fox_coloring_count_mod, is_fox_colorable};
use ricemath_knots::{
    BraidWord, Error, LaurentPoly, PdCode, Roles, braid_closure, seifert_circle_count,
};

#[test]
fn smoothing_uses_the_largest_edge_label() {
    // Given 64 crossings on two strands, smoothing leaves the two braid strands.
    // When label 128 is joined, then it must participate in the union-find table.
    let pd = braid_closure(&BraidWord::new(2, &[1; 64]).unwrap()).unwrap();
    assert_eq!(pd.edge_count(), 128);
    assert_eq!(seifert_circle_count(&pd), 2);
}

#[test]
fn zero_product_ignores_unrepresentable_exponent_sum() {
    // Given a zero factor and an extreme exponent, multiplication is still zero.
    let zero = LaurentPoly::zero();
    for exponent in [i32::MIN, i32::MAX] {
        let p = LaurentPoly::monomial(i64::MAX, exponent);
        assert_eq!(zero.checked_mul(&p), Ok(zero));
        assert_eq!(p.checked_mul(&zero), Ok(zero));
    }
}

#[test]
fn multiplication_preserves_the_full_convolution_span() {
    // (1 + x)(1 - x) has three exponent positions, including its zero middle.
    let a = LaurentPoly::from_coefficients(-1, &[1, 1]).unwrap();
    let b = LaurentPoly::from_coefficients(1, &[1, -1]).unwrap();
    let expected = LaurentPoly::from_coefficients(0, &[1, 0, -1]).unwrap();
    assert_eq!(a.checked_mul(&b), Ok(expected));
}

#[test]
fn oriented_ids_reject_zero_and_repeated_incoming_edges() {
    let valid = Roles {
        under_in: 1,
        under_out: 2,
        over_in: 2,
        over_out: 1,
        positive: true,
    };
    for roles in [
        Roles {
            under_in: 0,
            over_out: 0,
            ..valid
        },
        Roles {
            under_out: 0,
            over_in: 0,
            ..valid
        },
        Roles {
            over_in: 1,
            ..valid
        },
    ] {
        assert!(matches!(
            PdCode::from_oriented(&[roles]),
            Err(Error::InvalidInput { name: "roles", .. })
        ));
    }
    assert!(PdCode::from_oriented(&[valid]).is_ok());
}

#[test]
fn split_kinks_wrap_each_component_at_the_boundary() {
    // Each isolated kink has two edges and one independent constant colour.
    let pd = PdCode::new(&[[1, 1, 2, 2], [3, 3, 4, 4]]).unwrap();
    assert_eq!(pd.next_edge(1), Some(2));
    assert_eq!(pd.next_edge(2), Some(1));
    assert_eq!(pd.next_edge(3), Some(4));
    assert_eq!(pd.next_edge(4), Some(3));
    for n in [4, 9, 25, 49, 65521] {
        assert_eq!(fox_coloring_count_mod(&pd, n), Ok(u128::from(n).pow(2)));
        assert_eq!(is_fox_colorable(&pd, n), Ok(true));
    }
}
