//! Exact fixture replay and independent torus and substitution identities.
#[cfg(test)]
mod common;

use ricemath_knots::alexander::{
    MAX_ALEXANDER_CROSSINGS, alexander_polynomial, conway_polynomial, knot_determinant,
};
use ricemath_knots::braids::braid_closure;
use ricemath_knots::{BraidWord, Error, LaurentPoly, PdCode};

#[test]
fn replay_alexander() {
    let r = common::replay_exact("alexander_polynomial", |r| {
        alexander_polynomial(&r.pd()?).map(|p| common::laurent(&p))
    });
    assert_eq!((r.rows, r.error_rows), (72, 35));
}

#[test]
fn replay_conway() {
    let r = common::replay_exact("conway_polynomial", |r| {
        conway_polynomial(&r.pd()?).map(|p| common::laurent(&p))
    });
    assert_eq!((r.rows, r.error_rows), (72, 35));
}

#[test]
fn replay_determinant() {
    let r = common::replay_exact("knot_determinant", |r| {
        knot_determinant(&r.pd()?).map(common::one)
    });
    assert_eq!((r.rows, r.error_rows), (72, 35));
}

fn torus(p: usize, q: usize) -> PdCode {
    let letters: Vec<i8> = (0..q)
        .flat_map(|_| (1..p).map(|i| i8::try_from(i).unwrap()))
        .collect();
    braid_closure(&BraidWord::new(p, &letters).unwrap()).unwrap()
}

#[test]
fn torus_and_conway_identities() {
    for (p, q) in [(2, 3), (2, 5), (2, 9), (3, 4), (3, 5)] {
        let pd = torus(p, q);
        let delta = alexander_polynomial(&pd).unwrap();
        let factor = |degree| {
            LaurentPoly::monomial(1, i32::try_from(degree).unwrap())
                .checked_sub(&LaurentPoly::one())
                .unwrap()
        };
        let shift = i32::try_from((p - 1) * (q - 1) / 2).unwrap();
        assert_eq!(
            delta
                .shifted(shift)
                .unwrap()
                .checked_mul(&factor(p))
                .unwrap()
                .checked_mul(&factor(q))
                .unwrap(),
            factor(p * q).checked_mul(&factor(1)).unwrap()
        );
        assert_eq!(delta.evaluate(1).unwrap(), 1);
        for e in -20..=20 {
            assert_eq!(delta.coefficient(e), delta.coefficient(-e));
        }
        let conway = conway_polynomial(&pd).unwrap();
        let z_squared = LaurentPoly::from_coefficients(-1, &[1, -2, 1]).unwrap();
        let mut power = LaurentPoly::one();
        let mut back = LaurentPoly::zero();
        for k in 0..=10 {
            assert_eq!(conway.coefficient(2 * k + 1), 0);
            back = back
                .checked_add(&power.checked_scale(conway.coefficient(2 * k)).unwrap())
                .unwrap();
            power = power.checked_mul(&z_squared).unwrap();
        }
        assert_eq!(back, delta);
        let mut mirror = pd;
        for x in 0..pd.crossing_count() {
            mirror = mirror.switched(x).unwrap();
        }
        assert_eq!(alexander_polynomial(&mirror).unwrap(), delta);
        assert_eq!(conway_polynomial(&mirror).unwrap(), conway);
        assert_eq!(
            i128::from(knot_determinant(&pd).unwrap()),
            delta.evaluate(-1).unwrap().abs()
        );
    }
}

#[test]
fn knot_and_crossing_limits() {
    assert_eq!(MAX_ALEXANDER_CROSSINGS, 20);
    for pd in [torus(2, 2), torus(2, 21)] {
        for result in [alexander_polynomial(&pd), conway_polynomial(&pd)] {
            assert!(matches!(
                result,
                Err(Error::InvalidInput { name: "pd", .. })
            ));
        }
        assert!(matches!(
            knot_determinant(&pd),
            Err(Error::InvalidInput { name: "pd", .. })
        ));
    }
}
