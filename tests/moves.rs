//! Tests of the mirror image, the Seifert circle count and the alternating test: the replay of
//! every fixture row, and route P (mirror twice, writhe and linking, closed braids).

#[cfg(test)]
mod common;

use ricemath_knots::moves::{is_alternating, mirror, seifert_circle_count};
use ricemath_knots::{BraidWord, PdCode, braid_closure, component_count, linking_number, writhe};

/// Six closed braids: a one-crossing kink, the Hopf link, the trefoil, `T(2, 4)`, the
/// figure-eight knot and a 4-strand word.
const CASES: [(usize, &[i8]); 6] = [
    (2, &[1]),
    (2, &[1, 1]),
    (2, &[1, 1, 1]),
    (2, &[1, 1, 1, 1]),
    (3, &[1, -2, 1, -2]),
    (4, &[1, 2, 3, 1, 2, 3]),
];

fn closure(strands: usize, letters: &[i8]) -> PdCode {
    braid_closure(&BraidWord::new(strands, letters).unwrap()).unwrap()
}

fn negated(letters: &[i8]) -> Vec<i8> {
    letters.iter().map(|letter| -letter).collect()
}

#[test]
fn replay_mirror() {
    let report = common::replay_exact("mirror", |row| Ok(common::pd(&mirror(&row.pd()?))));
    assert_eq!((report.rows, report.error_rows), (72, 6));
}

#[test]
fn replay_seifert_circle_count() {
    let report = common::replay_exact("seifert_circle_count", |row| {
        Ok(common::one(seifert_circle_count(&row.pd()?)))
    });
    assert_eq!((report.rows, report.error_rows), (72, 6));
}

#[test]
fn replay_is_alternating() {
    let report = common::replay_exact("is_alternating", |row| {
        Ok(common::flag(is_alternating(&row.pd()?)))
    });
    assert_eq!((report.rows, report.error_rows), (72, 6));
}

/// Route P: the mirror of the mirror is the diagram, for six diagrams and the unknot code.
#[test]
fn mirror_twice_is_the_diagram() {
    assert_eq!(mirror(&mirror(&PdCode::unknot())), PdCode::unknot());
    for (strands, letters) in CASES {
        let diagram = closure(strands, letters);
        assert_eq!(mirror(&mirror(&diagram)), diagram, "{letters:?}");
    }
}

/// Route P: the mirror negates the writhe and every linking number.
#[test]
fn mirror_negates_writhe_and_linking() {
    let hopf = closure(2, &[1, 1]);
    assert_eq!(component_count(&hopf), 2);
    assert_eq!(writhe(&hopf), 2);
    assert_eq!(linking_number(&hopf, 0, 1), Ok(1));
    for (strands, letters) in CASES {
        let diagram = closure(strands, letters);
        let image = mirror(&diagram);
        assert_eq!(writhe(&image), -writhe(&diagram), "{letters:?}");
        let components = component_count(&diagram);
        assert_eq!(component_count(&image), components);
        for i in 0..components {
            for j in (0..components).filter(|other| *other != i) {
                let lk = linking_number(&diagram, i, j).unwrap();
                assert_eq!(linking_number(&image, i, j), Ok(-lk), "{letters:?} {i} {j}");
            }
        }
    }
}

/// Route P: the closure of a braid on `n` strands has `n` Seifert circles, for six words.
#[test]
fn closed_braid_has_n_seifert_circles() {
    for (strands, letters) in CASES {
        let diagram = closure(strands, letters);
        assert_eq!(seifert_circle_count(&diagram), strands, "{letters:?}");
    }
}

/// Route P: the closure of the mirror word (every letter negated) is the mirror of the closure.
#[test]
fn mirror_word_closes_to_the_mirror() {
    for (strands, letters) in CASES {
        let diagram = closure(strands, letters);
        let mirrored = closure(strands, &negated(letters));
        assert_eq!(mirrored, mirror(&diagram), "{letters:?}");
    }
}

/// Route P: `(sigma_1 sigma_2^-1)^k` and `sigma_1^k` (`k = 1..=5`) are alternating, and
/// `(sigma_1 sigma_2)^4` is not.
#[test]
fn alternating_closures() {
    for k in 1..=5_usize {
        let positive = vec![1_i8; k];
        assert!(is_alternating(&closure(2, &positive)), "sigma_1^{k}");
        let alternating = [1_i8, -2].repeat(k);
        assert!(
            is_alternating(&closure(3, &alternating)),
            "(sigma_1 sigma_2^-1)^{k}"
        );
    }
    let non_alternating = [1_i8, 2].repeat(4);
    assert!(!is_alternating(&closure(3, &non_alternating)));
}

/// The unknot code has one Seifert circle and is alternating, and it is its own mirror.
#[test]
fn unknot_code() {
    let unknot = PdCode::unknot();
    assert_eq!(mirror(&unknot), unknot);
    assert_eq!(seifert_circle_count(&unknot), 1);
    assert!(is_alternating(&unknot));
}
