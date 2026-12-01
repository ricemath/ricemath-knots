//! Tests of the component count, the writhe and the linking number (seed): the replay of every
//! fixture row, and route P (crossing changes, the mirror image, smoothings, relabelling).

#[cfg(test)]
mod common;

use ricemath_knots::diagram::{component_count, linking_number, writhe};
use ricemath_knots::{BraidWord, PdCode, Roles, braid_closure};

fn closure(n: usize, w: &[i8]) -> PdCode {
    braid_closure(&BraidWord::new(n, w).unwrap()).unwrap()
}

fn arg(v: &[i128], k: usize) -> usize {
    usize::try_from(v[k]).unwrap()
}

#[test]
fn replay_component_count() {
    let r = common::replay_exact("component_count", |r| {
        Ok(common::one(component_count(&r.pd()?)))
    });
    assert_eq!((r.rows, r.error_rows), (72, 6));
}

#[test]
fn replay_writhe() {
    let r = common::replay_exact("writhe", |r| Ok(common::one(writhe(&r.pd()?))));
    assert_eq!((r.rows, r.error_rows), (72, 6));
}

#[test]
fn replay_linking_number() {
    let r = common::replay_exact("linking_number", |r| {
        let i = r.ints();
        linking_number(&r.pd()?, arg(&i, 0), arg(&i, 1)).map(common::one)
    });
    assert_eq!((r.rows, r.error_rows), (208, 84));
}

/// Route P: a crossing change moves the writhe by twice the old sign; changing every crossing
/// negates the writhe and every linking number; changing a crossing twice gives the diagram
/// back.
#[test]
fn crossing_changes() {
    let cases: [(usize, &[i8]); 3] = [
        (2, &[1, 1, 1]),
        (3, &[1, 1, 2, 2]),
        (3, &[1, -2, 1, -2, 1, -2]),
    ];
    for (n, w) in cases {
        let pd = closure(n, w);
        let mut all = pd;
        for x in 0..pd.crossing_count() {
            let s = pd.switched(x).unwrap();
            assert_eq!(writhe(&s), writhe(&pd) - 2 * pd.sign(x).unwrap());
            assert_eq!(s.switched(x).unwrap(), pd);
            all = all.switched(x).unwrap();
        }
        assert_eq!(writhe(&all), -writhe(&pd));
        let c = component_count(&pd);
        for i in 0..c {
            for j in (0..c).filter(|j| *j != i) {
                let lk = linking_number(&pd, i, j).unwrap();
                assert_eq!(linking_number(&pd, j, i), Ok(lk));
                assert_eq!(linking_number(&all, i, j), Ok(-lk));
            }
        }
    }
}

/// Route P: the torus link T(2, 2k) has two components with linking number k.
#[test]
fn torus_links() {
    for k in 1..=8_i32 {
        let w = vec![1_i8; usize::try_from(2 * k).unwrap()];
        let pd = closure(2, &w);
        assert_eq!(component_count(&pd), 2);
        assert_eq!(linking_number(&pd, 0, 1), Ok(k));
        assert_eq!(writhe(&pd), 2 * k);
    }
}

/// Route P: an oriented smoothing changes the number of circles by one; relabelling a code
/// that follows the rules gives the same code.
#[test]
fn smoothing_and_relabelling() {
    let cases: [(usize, &[i8]); 3] = [
        (2, &[1, 1, 1, 1, 1]),
        (3, &[1, -2, 1, -2]),
        (4, &[1, 1, 2, 2, 3, 3]),
    ];
    for (n, w) in cases {
        let pd = closure(n, w);
        let roles: Vec<Roles> = (0..pd.crossing_count())
            .map(|x| pd.roles(x).unwrap())
            .collect();
        assert_eq!(PdCode::from_oriented(&roles).unwrap(), pd);
        assert_eq!(PdCode::new(pd.crossings()).unwrap(), pd);
        for x in 0..pd.crossing_count() {
            let (s, extra) = pd.smoothed(x).unwrap();
            let after = component_count(&s) + extra;
            assert_eq!(after.abs_diff(component_count(&pd)), 1, "{w:?} {x}");
            assert_eq!(s.crossing_count() + 1, pd.crossing_count());
        }
    }
}
