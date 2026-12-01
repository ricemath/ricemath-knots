//! Tests of the closure of a braid word and the exponent sum (seed): the replay of every
//! fixture row, and route P (writhe, components, mirror words, conjugation).

#[cfg(test)]
mod common;

use ricemath_knots::braids::{braid_closure, exponent_sum};
use ricemath_knots::{BraidWord, component_count, writhe};

fn word(n: usize, w: &[i8]) -> BraidWord {
    BraidWord::new(n, w).unwrap()
}

#[test]
fn replay_braid_closure() {
    let r = common::replay_exact("braid_closure", |r| {
        braid_closure(&r.braid(0)?).map(|p| common::pd(&p))
    });
    assert_eq!((r.rows, r.error_rows), (69, 8));
}

#[test]
fn replay_exponent_sum() {
    let r = common::replay_exact("exponent_sum", |r| {
        Ok(common::one(exponent_sum(&r.braid(0)?)))
    });
    assert_eq!((r.rows, r.error_rows), (69, 5));
}

/// The cycles of the permutation of a braid word (route S of the component count).
fn cycles(b: &BraidWord) -> usize {
    let mut perm: Vec<usize> = (0..b.strands()).collect();
    for l in b.letters() {
        let i = usize::from(l.unsigned_abs()) - 1;
        perm.swap(i, i + 1);
    }
    let mut seen = vec![false; perm.len()];
    let mut count = 0;
    for s in 0..perm.len() {
        let mut x = s;
        if !seen[x] {
            count += 1;
        }
        while !seen[x] {
            seen[x] = true;
            x = perm[x];
        }
    }
    count
}

/// Route P: the writhe of the closure is the exponent sum, its components are the cycles of the
/// braid permutation, the closure of the mirror word has every crossing changed, and a
/// conjugate word keeps the writhe and the components.
#[test]
fn closure_properties() {
    let words: [(usize, &[i8]); 6] = [
        (2, &[1, 1, 1]),
        (3, &[1, -2, 1, -2]),
        (3, &[1, 2, 1, 2, 1, 2, 1, 2]),
        (4, &[1, -2, 3, 3, -1, 2, 2]),
        (5, &[4, 3, 2, 1, -1, -2, 3, 4, 4]),
        (16, &[1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15]),
    ];
    for (n, w) in words {
        let b = word(n, w);
        let pd = braid_closure(&b).unwrap();
        assert_eq!(writhe(&pd), exponent_sum(&b));
        assert_eq!(component_count(&pd), cycles(&b));
        let m: Vec<i8> = w.iter().map(|l| -l).collect();
        let mut sw = pd;
        for x in 0..pd.crossing_count() {
            sw = sw.switched(x).unwrap();
        }
        assert_eq!(braid_closure(&word(n, &m)).unwrap(), sw);
        let mut conj = vec![1_i8];
        conj.extend_from_slice(w);
        conj.push(-1);
        let c = braid_closure(&word(n, &conj)).unwrap();
        assert_eq!(
            (writhe(&c), component_count(&c)),
            (writhe(&pd), component_count(&pd))
        );
    }
}

#[test]
fn closure_refusals() {
    let cases: [(usize, &[i8]); 3] = [(2, &[]), (3, &[1, 1]), (4, &[1, 2, 1])];
    for (n, w) in cases {
        assert!(braid_closure(&word(n, w)).is_err());
    }
}
