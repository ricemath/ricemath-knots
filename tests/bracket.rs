//! Exact fixture replay and independent Jones polynomial identities.
#[cfg(test)]
mod common;

use ricemath_knots::bracket::{MAX_BRACKET_CROSSINGS, jones_polynomial, kauffman_bracket};
use ricemath_knots::{BraidWord, Error, LaurentPoly, PdCode, braid_closure};

fn closure(n: usize, word: &[i8]) -> PdCode {
    braid_closure(&BraidWord::new(n, word).unwrap()).unwrap()
}

#[test]
fn replay_kauffman_bracket() {
    let r = common::replay_exact("kauffman_bracket", |r| {
        kauffman_bracket(&r.pd()?).map(|p| common::laurent(&p))
    });
    assert_eq!((r.rows, r.error_rows), (71, 8));
}

#[test]
fn replay_jones_polynomial() {
    let r = common::replay_exact("jones_polynomial", |r| {
        jones_polynomial(&r.pd()?).map(|p| common::laurent(&p))
    });
    assert_eq!((r.rows, r.error_rows), (71, 8));
}

#[test]
fn torus_closed_form() {
    for (p, q) in [(2, 3), (2, 5), (2, 7), (3, 4), (3, 5)] {
        let word: Vec<i8> = (0..q).flat_map(|_| 1..p).collect();
        let pd = closure(usize::try_from(p).unwrap(), &word);
        // Divide the numerator by 1-t^2, starting at its constant term.
        let mut numerator = vec![0_i64; usize::try_from(p + q + 1).unwrap()];
        for (e, c) in [(0, 1), (p + 1, -1), (q + 1, -1), (p + q, 1)] {
            numerator[usize::try_from(e).unwrap()] += c;
        }
        let mut quotient = vec![0_i64; numerator.len()];
        for i in 0..numerator.len() - 2 {
            let c = numerator[i];
            quotient[i] = c;
            numerator[i] -= c;
            numerator[i + 2] += c;
        }
        assert!(numerator.iter().all(|c| *c == 0));
        let low = i32::from((p - 1) * (q - 1));
        let mut expected = LaurentPoly::zero();
        for (i, c) in quotient.into_iter().enumerate() {
            expected = expected
                .checked_add(&LaurentPoly::monomial(
                    c,
                    low + 2 * i32::try_from(i).unwrap(),
                ))
                .unwrap();
        }
        assert_eq!(jones_polynomial(&pd).unwrap(), expected);
    }
}

#[test]
fn mirror_and_value_at_one() {
    let cases: [(usize, &[i8]); 5] = [
        (2, &[1, 1, 1]),
        (2, &[1, 1]),
        (3, &[1, 1, 2, 2]),
        (3, &[1, -2, 1, -2]),
        (4, &[1, 2, 3, 1, 2, 3]),
    ];
    for (n, word) in cases {
        let pd = closure(n, word);
        let mut mirror = pd;
        for x in 0..pd.crossing_count() {
            mirror = mirror.switched(x).unwrap();
        }
        let original = jones_polynomial(&pd).unwrap();
        let mirrored = jones_polynomial(&mirror).unwrap();
        let mut expected = LaurentPoly::zero();
        for (i, c) in original.coefficients().iter().enumerate() {
            let e = original.low_exponent().unwrap() + i32::try_from(i).unwrap();
            expected = expected
                .checked_add(&LaurentPoly::monomial(*c, -e))
                .unwrap();
        }
        assert_eq!(mirrored, expected);
        assert_eq!(
            original.evaluate(1).unwrap(),
            (-2_i128).pow(u32::try_from(pd.component_count() - 1).unwrap())
        );
    }
    assert_eq!(
        jones_polynomial(&PdCode::unknot()).unwrap(),
        LaurentPoly::one()
    );
    assert_eq!(
        kauffman_bracket(&PdCode::unknot()).unwrap(),
        LaurentPoly::one()
    );
}

#[test]
fn markov_stabilization() {
    let cases: [(usize, &[i8]); 4] = [
        (2, &[1]),
        (2, &[1, 1, 1]),
        (3, &[1, -2, 1, -2]),
        (3, &[1, 1, 2, 2]),
    ];
    for (n, word) in cases {
        let expected = jones_polynomial(&closure(n, word)).unwrap();
        for sign in [-1, 1] {
            let mut stabilized = word.to_vec();
            stabilized.push(sign * i8::try_from(n).unwrap());
            assert_eq!(
                jones_polynomial(&closure(n + 1, &stabilized)).unwrap(),
                expected
            );
        }
    }
}

#[test]
fn crossing_limit() {
    assert_eq!(MAX_BRACKET_CROSSINGS, 24);
    let pd = closure(2, &[1; 25]);
    for result in [kauffman_bracket(&pd), jones_polynomial(&pd)] {
        assert!(matches!(
            result,
            Err(Error::InvalidInput { name: "pd", .. })
        ));
    }
}
