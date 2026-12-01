//! Tests of the HOMFLY-PT polynomial: fixture replay and route P (unknot, kinks, torus
//! links, the skein relation, the mirror image, the crossing limit).

#[cfg(test)]
mod common;

use ricemath_knots::homfly::{MAX_HOMFLY_CROSSINGS, homfly_polynomial};
use ricemath_knots::{BraidWord, Error, PdCode, Poly2, braid_closure};

fn closure(strands: usize, letters: &[i8]) -> PdCode {
    braid_closure(&BraidWord::new(strands, letters).unwrap()).unwrap()
}

fn four_closures() -> [PdCode; 4] {
    [
        closure(2, &[1, 1]),
        closure(2, &[1, 1, 1]),
        closure(2, &[-1, -1, -1]),
        closure(3, &[1, -2, 1, -2]),
    ]
}

fn monomial(poly: &Poly2, factor: i64, dv: i32, dz: i32) -> Poly2 {
    let mut out = Poly2::zero();
    let Some((v_lo, v_hi)) = poly.v_range() else {
        return out;
    };
    let Some((z_lo, z_hi)) = poly.z_range() else {
        return out;
    };
    for v in v_lo..=v_hi {
        for z in z_lo..=z_hi {
            let coeff = poly.coefficient(v, z);
            if coeff != 0 {
                out.add_term(
                    coeff.checked_mul(factor).unwrap(),
                    v.checked_add(dv).unwrap(),
                    z.checked_add(dz).unwrap(),
                )
                .unwrap();
            }
        }
    }
    out
}

/// `poly * ((v^-1 - v) / z)^extra`.
fn with_free_circles(poly: &Poly2, extra: usize) -> Poly2 {
    let mut acc = *poly;
    for _ in 0..extra {
        let low = monomial(&acc, 1, -1, -1);
        let high = monomial(&acc, -1, 1, -1);
        acc = low.checked_add(&high).unwrap();
    }
    acc
}

fn from_terms(terms: &[(i32, i32, i64)]) -> Poly2 {
    let mut poly = Poly2::zero();
    for (v, z, coeff) in terms {
        poly.add_term(*coeff, *v, *z).unwrap();
    }
    poly
}

fn assert_same(got: &Poly2, expect: &Poly2) {
    let span = |range: Option<(i32, i32)>| range.unwrap_or((0, -1));
    let (got_v, expect_v) = (span(got.v_range()), span(expect.v_range()));
    let (got_z, expect_z) = (span(got.z_range()), span(expect.z_range()));
    let v_lo = got_v.0.min(expect_v.0);
    let v_hi = got_v.1.max(expect_v.1);
    let z_lo = got_z.0.min(expect_z.0);
    let z_hi = got_z.1.max(expect_z.1);
    for v in v_lo..=v_hi {
        for z in z_lo..=z_hi {
            assert_eq!(
                got.coefficient(v, z),
                expect.coefficient(v, z),
                "coefficient of v^{v} z^{z}"
            );
        }
    }
}

/// `P(-v^-1, z)` from `P(v, z)`.
fn mirror_variable(poly: &Poly2) -> Poly2 {
    let mut out = Poly2::zero();
    let Some((v_lo, v_hi)) = poly.v_range() else {
        return out;
    };
    let Some((z_lo, z_hi)) = poly.z_range() else {
        return out;
    };
    for v in v_lo..=v_hi {
        for z in z_lo..=z_hi {
            let coeff = poly.coefficient(v, z);
            if coeff != 0 {
                let sign = if v & 1 == 0 { 1 } else { -1 };
                out.add_term(coeff.checked_mul(sign).unwrap(), -v, z)
                    .unwrap();
            }
        }
    }
    out
}

fn mirror_diagram(pd: &PdCode) -> PdCode {
    let mut out = *pd;
    for crossing in 0..pd.crossing_count() {
        out = out.switched(crossing).unwrap();
    }
    out
}

#[test]
fn replay_homfly_polynomial() {
    let r = common::replay_exact("homfly_polynomial", |r| {
        homfly_polynomial(&r.pd()?).map(|p| common::poly2(&p))
    });
    assert_eq!((r.rows, r.error_rows), (72, 9));
}

#[test]
fn unknot_and_kinks_are_one() {
    assert_eq!(homfly_polynomial(&PdCode::unknot()).unwrap(), Poly2::one());
    let mut found = 0_usize;
    for a in 1..=2_u8 {
        for b in 1..=2_u8 {
            for c in 1..=2_u8 {
                for d in 1..=2_u8 {
                    if let Ok(pd) = PdCode::new(&[[a, b, c, d]]) {
                        assert_eq!(homfly_polynomial(&pd).unwrap(), Poly2::one());
                        found = found.checked_add(1).unwrap();
                    }
                }
            }
        }
    }
    assert!(found >= 4, "the one-crossing kinks are accepted");
}

#[test]
fn trefoil_and_its_mirror() {
    let positive = homfly_polynomial(&closure(2, &[1, 1, 1])).unwrap();
    assert_same(&positive, &from_terms(&[(2, 0, 2), (4, 0, -1), (2, 2, 1)]));
    let negative = homfly_polynomial(&closure(2, &[-1, -1, -1])).unwrap();
    assert_same(
        &negative,
        &from_terms(&[(-2, 0, 2), (-4, 0, -1), (-2, 2, 1)]),
    );
}

#[test]
fn skein_at_every_crossing() {
    for pd in four_closures() {
        for crossing in 0..pd.crossing_count() {
            let switched = pd.switched(crossing).unwrap();
            let (plus, minus) = if pd.sign(crossing).unwrap() > 0 {
                (&pd, &switched)
            } else {
                (&switched, &pd)
            };
            let (smoothed, extra) = pd.smoothed(crossing).unwrap();
            let p_plus = homfly_polynomial(plus).unwrap();
            let p_minus = homfly_polynomial(minus).unwrap();
            let p_smooth = with_free_circles(&homfly_polynomial(&smoothed).unwrap(), extra);
            let left = monomial(&p_plus, 1, -1, 0);
            let mid = monomial(&p_minus, -1, 1, 0);
            let right = monomial(&p_smooth, -1, 0, 1);
            let sum = left.checked_add(&mid).unwrap().checked_add(&right).unwrap();
            assert!(sum.is_zero(), "skein fails at crossing {crossing}");
        }
    }
}

#[test]
fn mirror_image_substitutes_variable() {
    for pd in four_closures() {
        let original = homfly_polynomial(&pd).unwrap();
        let mirrored = homfly_polynomial(&mirror_diagram(&pd)).unwrap();
        assert_same(&mirrored, &mirror_variable(&original));
    }
}

#[test]
fn twenty_one_crossings_are_rejected() {
    let letters = [1_i8; 21];
    let pd = closure(2, &letters);
    assert_eq!(
        pd.crossing_count(),
        MAX_HOMFLY_CROSSINGS.checked_add(1).unwrap()
    );
    let err = homfly_polynomial(&pd).unwrap_err();
    assert!(matches!(err, Error::InvalidInput { name: "pd", .. }));
}
