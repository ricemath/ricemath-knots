//! Exact oracle replay and algebraic identities for the unreduced Burau matrix.

#[cfg(test)]
mod common;

use ricemath_knots::dehornoy::{braids_equal, burau_matrix};
use ricemath_knots::{BraidWord, Error, LaurentPoly};

fn matrix(b: &BraidWord) -> Vec<LaurentPoly> {
    let mut out = vec![LaurentPoly::zero(); b.strands() * b.strands()];
    assert_eq!(burau_matrix(b, &mut out).unwrap(), out.len());
    out
}

#[test]
fn empty_word_is_identity() {
    let b = BraidWord::new(2, &[]).unwrap();
    let out = matrix(&b);
    for (k, p) in out.iter().enumerate() {
        assert_eq!(*p, LaurentPoly::monomial(i64::from(k / 2 == k % 2), 0));
    }
}

fn properties(b: &BraidWord, entries: &[LaurentPoly]) {
    let n = b.strands();
    for row in entries.chunks_exact(n) {
        let sum = row
            .iter()
            .try_fold(LaurentPoly::zero(), |s, p| s.checked_add(p));
        assert_eq!(sum.unwrap(), LaurentPoly::one());
        let values: Vec<_> = row.iter().map(|p| p.evaluate(1).unwrap()).collect();
        assert!(values.iter().all(|v| *v == 0 || *v == 1));
        assert_eq!(values.iter().sum::<i128>(), 1);
    }
    for c in 0..n {
        assert_eq!(
            (0..n)
                .map(|r| entries[r * n + c].evaluate(1).unwrap())
                .sum::<i128>(),
            1
        );
    }
}

#[test]
fn replay_burau_matrix() {
    let t = common::Table::read_file("../data/burau.tsv");
    let mut successes = 0;
    let mut errors = 0;
    for fields in &t.rows {
        let row = common::Row {
            pd: &fields[t.col("pd")],
            braid: &fields[t.col("braid")],
            ints: &fields[t.col("ints")],
        };
        let b = row.braid(0).unwrap();
        let n = b.strands();
        let size = row
            .ints()
            .first()
            .map_or(n * n, |v| usize::try_from(*v).unwrap());
        let mut out = vec![LaurentPoly::monomial(7, 3); size + 1];
        let result = burau_matrix(&b, &mut out[..size]);
        assert_eq!(out[size], LaurentPoly::monomial(7, 3));
        match fields[t.col("error")].as_str() {
            "InvalidInput:out" => {
                assert!(matches!(
                    result,
                    Err(Error::InvalidInput { name: "out", .. })
                ));
                assert!(out.iter().all(|p| *p == LaurentPoly::monomial(7, 3)));
                errors += 1;
            }
            "NoValue" => {
                assert!(matches!(result, Err(Error::NoValue { .. })));
                errors += 1;
            }
            "-" => {
                assert_eq!(result.unwrap(), n * n);
                let mut encoded = vec![i128::try_from(n).unwrap()];
                for p in out.iter().take(size) {
                    encoded.push(i128::try_from(p.coefficients().len()).unwrap());
                    encoded.extend(common::laurent(p));
                }
                for route in ["o", "x"] {
                    assert_eq!(
                        encoded,
                        common::exact(&fields[t.col(route)]),
                        "{} {route}",
                        fields[t.col("case")]
                    );
                }
                properties(&b, &out[..size]);
                successes += 1;
            }
            other => panic!("unknown error {other}"),
        }
    }
    assert!(successes >= 60);
    assert!(errors >= 1);
}

#[test]
fn inverse_and_braid_relations() {
    for (n, letters) in [
        (2, vec![1]),
        (3, vec![1, -2, 1, 2]),
        (16, vec![-15; 32]),
        (3, vec![1, -2].repeat(16)),
    ] {
        let b = BraidWord::new(n, &letters).unwrap();
        let mut joined = letters.clone();
        joined.extend_from_slice(b.inverse().letters());
        assert_eq!(
            matrix(&BraidWord::new(n, &joined).unwrap()),
            matrix(&BraidWord::new(n, &[]).unwrap())
        );
    }
    for (n, left, right) in [
        (3, vec![1, 2, 1], vec![2, 1, 2]),
        (4, vec![1, 3], vec![3, 1]),
        (3, vec![1, 2, -1], vec![-2, 1, 2]),
        (3, vec![-1, -2, -1], vec![-2, -1, -2]),
    ] {
        let a = BraidWord::new(n, &left).unwrap();
        let b = BraidWord::new(n, &right).unwrap();
        assert!(braids_equal(&a, &b).unwrap());
        assert_eq!(matrix(&a), matrix(&b));
    }
}
