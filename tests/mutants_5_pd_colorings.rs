//! Independent colouring enumeration and diagram boundary regressions.
#[cfg(test)]
mod common;

use ricemath_knots::colorings::{fox_coloring_count_mod, is_fox_colorable};
use ricemath_knots::{BraidWord, Error, PdCode, Roles, braid_closure};

fn closure(strands: usize, letters: &[i8]) -> PdCode {
    braid_closure(&BraidWord::new(strands, letters).unwrap()).unwrap()
}

// Count fixed colour assignments to braid positions: a closed braid preserves its top colours.
// This enumerates assignments rather than eliminating the diagram's Fox matrix.
fn enumerate_closed_colours(strands: usize, letters: &[i8], modulus: u32) -> u128 {
    let mut count = 0;
    for assignment in 0..modulus.pow(u32::try_from(strands).unwrap()) {
        let mut digits = assignment;
        let mut top = vec![0; strands];
        for colour in &mut top {
            *colour = digits % modulus;
            digits /= modulus;
        }
        let mut bottom = top.clone();
        for &letter in letters {
            let at = usize::from(letter.unsigned_abs()) - 1;
            let left = bottom[at];
            let right = bottom[at + 1];
            let pair = if letter > 0 {
                [(2 * left + modulus - right) % modulus, left]
            } else {
                [right, (2 * right + modulus - left) % modulus]
            };
            bottom[at..at + 2].copy_from_slice(&pair);
        }
        count += u128::from(top == bottom);
    }
    count
}

// Given short braid closures and composite moduli, when counted, then every assignment agrees.
#[test]
fn composite_colourings_match_closed_braid_assignments() {
    for (strands, letters) in [
        (2, vec![1, 1]),
        (2, vec![1; 3]),
        (2, vec![1; 9]),
        (3, vec![1, -2, 1, -2]),
        (3, vec![1, 2, 1, 2, 1, 2]),
        (4, vec![1, 1, 3, 3]),
    ] {
        let pd = closure(strands, &letters);
        for modulus in [4, 6, 8, 9, 12, 16, 25, 27] {
            let expected = enumerate_closed_colours(strands, &letters, modulus);
            assert_eq!(fox_coloring_count_mod(&pd, modulus), Ok(expected));
            assert_eq!(
                is_fox_colorable(&pd, modulus),
                Ok(expected > u128::from(modulus))
            );
        }
    }
}

// Given consecutive component labels, when walked, then each last edge wraps within its component.
#[test]
fn component_walks_close_at_every_boundary() {
    for (strands, letters) in [(2, vec![1; 64]), (4, vec![1, 1, 3, 3])] {
        let pd = closure(strands, &letters);
        assert_eq!(pd.next_edge(0), None);
        let mut visited = vec![false; pd.edge_count() + 1];
        for first in 1..=pd.edge_count() {
            if visited[first] {
                continue;
            }
            let first = u8::try_from(first).unwrap();
            let component = pd.component_of(first);
            let mut edge = first;
            for _ in 0..pd.edge_count() {
                assert_eq!(pd.component_of(edge), component);
                assert!(!visited[usize::from(edge)]);
                visited[usize::from(edge)] = true;
                edge = pd.next_edge(edge).unwrap();
                if edge == first {
                    break;
                }
            }
            assert_eq!(edge, first);
        }
        assert!(visited.iter().skip(1).all(|seen| *seen));
    }
}

// Given a zero or repeated oriented id, when constructed, then malformed strands are refused.
#[test]
fn oriented_zero_and_duplicate_ids_are_rejected() {
    for (incoming, outgoing) in [(0, 1), (1, 0), (0, 0), (1, 1)] {
        let roles = Roles {
            under_in: incoming,
            under_out: outgoing,
            over_in: 1,
            over_out: 2,
            positive: true,
        };
        assert!(matches!(
            PdCode::from_oriented(&[roles]),
            Err(Error::InvalidInput { name: "roles", .. })
        ));
    }
}

// Given stabilized unknot diagrams, when normalized, then monomial factors leave polynomial one.
#[test]
fn alexander_ignores_cancelled_pairs_and_stabilizations() {
    use ricemath_knots::{LaurentPoly, alexander_polynomial, knot_determinant};

    for letters in [
        vec![1],
        vec![1, -1, 1],
        vec![1, 2],
        vec![1, 2, -2, -1, 1, 2],
    ] {
        let strands = if letters.iter().any(|l: &i8| l.unsigned_abs() == 2) {
            3
        } else {
            2
        };
        let pd = closure(strands, &letters);
        assert_eq!(alexander_polynomial(&pd), Ok(LaurentPoly::one()));
        assert_eq!(knot_determinant(&pd), Ok(1));
    }
}

// Given planar braid diagrams, when smoothed, then each original braid strand is one circle.
#[test]
fn smoothing_and_alternation_cover_the_last_labels() {
    use ricemath_knots::{is_alternating, seifert_circle_count};

    for strands in 2..=16 {
        let letters: Vec<i8> = (1..strands)
            .map(|i| i8::try_from(i).unwrap())
            .cycle()
            .take(64)
            .collect();
        let pd = closure(strands, &letters);
        assert_eq!(pd.edge_count(), 128);
        assert_eq!(seifert_circle_count(&pd), strands);
        // Each edge has exactly two ends, so one under end also means one over end.
        let expected = (1..=pd.edge_count()).all(|edge| {
            pd.crossings()
                .iter()
                .flat_map(|tuple| [tuple[0], tuple[2]])
                .filter(|label| usize::from(*label) == edge)
                .count()
                == 1
        });
        assert_eq!(is_alternating(&pd), expected);
    }
}

// Given validated signed generators, when compared or represented, then inverse signs cancel.
#[test]
fn order_and_burau_sign_boundary() {
    use core::cmp::Ordering;
    use ricemath_knots::dehornoy::burau_matrix;
    use ricemath_knots::{LaurentPoly, sigma_compare};

    let identity = BraidWord::new(2, &[]).unwrap();
    for sign in [-1, 1] {
        let word = BraidWord::new(2, &[sign]).unwrap();
        assert_eq!(
            sigma_compare(&identity, &word),
            Ok(if sign == 1 {
                Ordering::Less
            } else {
                Ordering::Greater
            })
        );
        let inverse_pair = BraidWord::new(2, &[sign, -sign]).unwrap();
        let mut out = [LaurentPoly::zero(); 4];
        assert_eq!(burau_matrix(&inverse_pair, &mut out), Ok(4));
        assert_eq!(
            out,
            [
                LaurentPoly::one(),
                LaurentPoly::zero(),
                LaurentPoly::zero(),
                LaurentPoly::one()
            ]
        );
    }
}

#[test]
fn zero_product_ignores_unrepresentable_exponent_sum() {
    use ricemath_knots::LaurentPoly;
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
    use ricemath_knots::LaurentPoly;
    // (1 + x)(1 - x) has three exponent positions, including its zero middle.
    let a = LaurentPoly::from_coefficients(-1, &[1, 1]).unwrap();
    let b = LaurentPoly::from_coefficients(1, &[1, -1]).unwrap();
    let expected = LaurentPoly::from_coefficients(0, &[1, 0, -1]).unwrap();
    assert_eq!(a.checked_mul(&b), Ok(expected));
}
