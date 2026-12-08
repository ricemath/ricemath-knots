//! Witnesses for the Alexander elimination mutants: the polynomial is a knot invariant, so every
//! diagram of one link must give the same value, whatever zeros the elimination meets.
#[cfg(test)]
mod common;

use ricemath_knots::{BraidWord, LaurentPoly, PdCode, alexander_polynomial, braid_closure};

fn closure(strands: usize, letters: &[i8]) -> Option<PdCode> {
    braid_closure(&BraidWord::new(strands, letters).ok()?).ok()
}

fn alexander(strands: usize, letters: &[i8]) -> Option<LaurentPoly> {
    alexander_polynomial(&closure(strands, letters)?).ok()
}

/// A fixed list of braid words from a linear congruential sequence (no table data).
fn words() -> Vec<(usize, Vec<i8>)> {
    let mut state = 0x2545_f491_u64;
    let mut out = Vec::new();
    for strands in 3..=5_usize {
        for len in 4..=9_usize {
            for _ in 0..12 {
                let mut letters = Vec::new();
                for _ in 0..len {
                    state = state
                        .wrapping_mul(6_364_136_223_846_793_005)
                        .wrapping_add(1);
                    let generator =
                        i8::try_from((state >> 33) % (u64::try_from(strands).unwrap() - 1))
                            .unwrap()
                            + 1;
                    let sign = if (state >> 40) & 1 == 0 { 1 } else { -1 };
                    letters.push(generator * sign);
                }
                out.push((strands, letters));
            }
        }
    }
    out
}

// Given a braid word w on n strands, when the Alexander polynomial of its closure is compared with
// that of a conjugate (a rotation of w) and of the Markov stabilization w σ_n on n + 1 strands, then
// all three are equal, because the closures are the same link.
#[test]
fn alexander_is_invariant_under_conjugation_and_stabilization() {
    let mut compared = 0;
    for (strands, letters) in words() {
        let Some(base) = alexander(strands, &letters) else {
            continue;
        };
        let mut rotated = letters.clone();
        rotated.rotate_left(1);
        assert_eq!(
            alexander(strands, &rotated),
            Some(base),
            "{letters:?} rotated"
        );
        let mut stabilized = letters.clone();
        stabilized.push(i8::try_from(strands).unwrap());
        assert_eq!(
            alexander(strands + 1, &stabilized),
            Some(base),
            "{letters:?} +"
        );
        stabilized.pop();
        stabilized.push(-i8::try_from(strands).unwrap());
        assert_eq!(
            alexander(strands + 1, &stabilized),
            Some(base),
            "{letters:?} -"
        );
        compared += 1;
    }
    assert!(compared >= 40, "only {compared} words compared");
}

// Given the closure of σ1 σ2 ... σ(n-1), with or without cancelling pairs, which is an unknot
// diagram, when its Alexander polynomial is computed, then it is the polynomial of the empty unknot
// code (the constant 1).
#[test]
fn unknot_diagrams_have_alexander_one() {
    let one = alexander_polynomial(&PdCode::new(&[]).unwrap()).unwrap();
    let words: [(usize, &[i8]); 8] = [
        (2, &[1]),
        (3, &[1, 2]),
        (3, &[1, -2]),
        (4, &[1, 2, 3]),
        (4, &[-1, 2, -3]),
        (3, &[1, 2, -1, 1]),
        (4, &[1, 2, 3, -3, 3]),
        (4, &[2, 1, 2, -2, 3]),
    ];
    let mut seen = 0;
    for (strands, letters) in words {
        if let Some(value) = alexander(strands, letters) {
            assert_eq!(value, one, "{letters:?}");
            seen += 1;
        }
    }
    assert!(seen >= 6, "only {seen} unknot words computed");
}
