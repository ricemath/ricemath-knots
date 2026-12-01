//! Fox p-colouring counts and tricolourability: fixture replay and route P.

#[cfg(test)]
mod common;

use ricemath_knots::colorings::{fox_coloring_count, is_tricolorable};
use ricemath_knots::{BraidWord, Error, PdCode, braid_closure};

fn closure(strands: usize, letters: &[i8]) -> PdCode {
    braid_closure(&BraidWord::new(strands, letters).unwrap()).unwrap()
}

fn count(pd: &PdCode, p: u32) -> u128 {
    fox_coloring_count(pd, p).unwrap()
}

#[test]
fn replay_fox_coloring_count() {
    let r = common::replay_exact("fox_coloring_count", |r| {
        fox_coloring_count(&r.pd()?, u32::try_from(r.ints()[0]).unwrap()).map(common::one)
    });
    assert_eq!((r.rows, r.error_rows), (406, 12));
}

#[test]
fn replay_is_tricolorable() {
    let r = common::replay_exact("is_tricolorable", |r| {
        Ok(common::flag(is_tricolorable(&r.pd()?)))
    });
    assert_eq!((r.rows, r.error_rows), (71, 6));
}

/// Route P: the unknot code has `p` colourings for `p` = 2, 3, 5 and 7, and is not tricolourable.
#[test]
fn unknot_has_p_colourings() {
    let pd = PdCode::unknot();
    for p in [2_u32, 3, 5, 7] {
        assert_eq!(count(&pd, p), u128::from(p));
    }
    assert!(!is_tricolorable(&pd));
}

/// Route P: the trefoil (closure of `sigma_1^3`) has 9 colourings for `p` = 3 and 5 for `p` = 5.
/// The figure-eight knot (closure of `(sigma_1 sigma_2^{-1})^2`) has 25 colourings for `p` = 5.
#[test]
fn trefoil_and_figure_eight() {
    let trefoil = closure(2, &[1, 1, 1]);
    assert_eq!(count(&trefoil, 3), 9);
    assert_eq!(count(&trefoil, 5), 5);
    assert!(is_tricolorable(&trefoil));
    let figure_eight = closure(3, &[1, -2, 1, -2]);
    assert_eq!(count(&figure_eight, 5), 25);
    assert!(!is_tricolorable(&figure_eight));
}

/// Route P: the closure of `sigma_1^k` for k = 3, 5, 7 (determinant k) has `k^2` colourings
/// for `p` = k and `p` colourings for the other primes from 2 to 13.
#[test]
fn torus_knots_by_determinant() {
    let primes = [2_u32, 3, 5, 7, 11, 13];
    for k in [3_u32, 5, 7] {
        let letters = vec![1_i8; usize::try_from(k).unwrap()];
        let pd = closure(2, &letters);
        for p in primes {
            let want = if p == k {
                u128::from(k) * u128::from(k)
            } else {
                u128::from(p)
            };
            assert_eq!(count(&pd, p), want, "k={k} p={p}");
        }
    }
}

/// Route P: the closure of `sigma_1^3 sigma_3^3` on 4 strands is a split union, so its
/// colouring count is the product of the counts of its two trefoils.
#[test]
fn split_union_multiplies() {
    let part = closure(2, &[1, 1, 1]);
    let split = closure(4, &[1, 1, 1, 3, 3, 3]);
    for p in [2_u32, 3, 5, 7, 11, 13] {
        let one = count(&part, p);
        assert_eq!(count(&split, p), one * one, "p={p}");
    }
    assert!(is_tricolorable(&split));
}

/// Route P: `p` = 0, 1, 4, 65537 and `u32::MAX` give `InvalidInput` with the name `p`.
#[test]
fn refused_p() {
    let pd = closure(2, &[1, 1, 1]);
    for p in [0_u32, 1, 4, 65_537, u32::MAX] {
        assert!(
            matches!(
                fox_coloring_count(&pd, p),
                Err(Error::InvalidInput { name: "p", .. })
            ),
            "p={p}"
        );
    }
}
