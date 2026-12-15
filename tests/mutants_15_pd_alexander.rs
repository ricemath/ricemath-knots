//! Witnesses for mutants of `pd`, `alexander`, `colorings`, `moves`, `dehornoy` and `poly`.
//! Reference values come from exact mathematics (determinant, braid permutation, gcd), never typed
//! from a table.
#[cfg(test)]
mod common;

use core::cmp::Ordering;
use ricemath_knots::colorings::{fox_coloring_count_mod, is_fox_colorable};
use ricemath_knots::{
    BraidWord, LaurentPoly, PdCode, Roles, alexander_polynomial, braid_closure, component_count,
    is_alternating, knot_determinant, mirror, seifert_circle_count, sigma_compare, writhe,
};

fn closure(strands: usize, letters: &[i8]) -> PdCode {
    braid_closure(&BraidWord::new(strands, letters).unwrap()).unwrap()
}

fn gcd(a: u64, b: u64) -> u64 {
    if b == 0 { a } else { gcd(b, a % b) }
}

fn words() -> Vec<(usize, Vec<i8>)> {
    let mut state = 0x9e37_79b9_u64;
    let mut out = Vec::new();
    for strands in 2..=5_usize {
        for len in 2..=11_usize {
            for _ in 0..6 {
                let mut letters = Vec::new();
                for _ in 0..len {
                    state = state
                        .wrapping_mul(6_364_136_223_846_793_005)
                        .wrapping_add(1_442_695_040_888_963_407);
                    let g = i8::try_from((state >> 33) % (u64::try_from(strands).unwrap() - 1))
                        .unwrap()
                        + 1;
                    letters.push(if (state >> 41) & 1 == 0 { g } else { -g });
                }
                out.push((strands, letters));
            }
        }
    }
    out
}

// Given torus-knot closures sigma_1^k, when Fox colourings are counted for many n, then the count
// is n * gcd(n, det) and colourability is gcd(n, det) > 1.
#[test]
fn fox_counts_follow_the_determinant() {
    let mut cases: Vec<(usize, Vec<i8>)> = vec![
        (2, vec![1; 3]),
        (2, vec![1; 5]),
        (2, vec![1; 9]),
        (2, vec![1; 15]),
        (3, vec![1, -2, 1, -2]),
        (2, vec![-1; 7]),
    ];
    cases.push((3, vec![1, 2, 1, 2]));
    let mut ns: Vec<u32> = (2..130).collect();
    ns.extend([
        255, 256, 1000, 4096, 9801, 32768, 46656, 65521, 65534, 65535,
    ]);
    for (strands, letters) in cases {
        let pd = closure(strands, &letters);
        if component_count(&pd) != 1 {
            continue;
        }
        let det = knot_determinant(&pd).unwrap();
        for &n in &ns {
            let g = gcd(u64::from(n), det);
            assert_eq!(
                fox_coloring_count_mod(&pd, n).unwrap(),
                u128::from(n) * u128::from(g),
                "{letters:?} n={n}"
            );
            assert_eq!(
                is_fox_colorable(&pd, n).unwrap(),
                g > 1,
                "{letters:?} n={n}"
            );
        }
    }
}

// Given an unknot diagram, when counted modulo n, then the count is n, and n outside 2..2^16 fails.
#[test]
fn fox_unknot_and_limits() {
    let pd = closure(2, &[1, -1]);
    for n in [2_u32, 4, 6, 9, 25, 49, 60, 65535] {
        let expected = u128::from(n) * u128::from(n);
        assert_eq!(fox_coloring_count_mod(&pd, n).unwrap(), expected, "n={n}");
    }
    assert!(fox_coloring_count_mod(&pd, 1).is_err());
    assert!(fox_coloring_count_mod(&pd, 65536).is_err());
    assert!(is_fox_colorable(&pd, 65535).unwrap());
}

// Given a 64-crossing closure (the largest label), then Seifert circles equal the strand count.
#[test]
fn largest_diagram_counts() {
    let pd = closure(2, &[1; 64]);
    assert_eq!(seifert_circle_count(&pd), 2);
    assert!(is_alternating(&pd));
    assert_eq!(component_count(&pd), 2);
}

// Given braid closures, then Seifert circles equal the strand count, and alternating and
// non-alternating words are told apart.
#[test]
fn seifert_and_alternating_on_braids() {
    for (strands, letters) in words() {
        let Ok(word) = BraidWord::new(strands, &letters) else {
            continue;
        };
        let Ok(pd) = braid_closure(&word) else {
            continue;
        };
        assert_eq!(seifert_circle_count(&pd), strands);
    }
    assert!(is_alternating(&closure(3, &[1, -2])));
    assert!(is_alternating(&closure(3, &[1, -2, 1, -2])));
    assert!(is_alternating(&closure(2, &[1, 1, 1])));
    for (n, w) in [
        (3, vec![1, 2]),
        (3, vec![1, 2, 1, 2]),
        (3, vec![-1, -2]),
        (4, vec![1, 2, 3]),
        (3, vec![1, 1, 2]),
        (3, vec![1, -1, 2]),
    ] {
        assert!(!is_alternating(&closure(n, &w)), "{w:?}");
    }
}

// Given multi-component closures, when next_edge walks, then it cycles inside one component and
// the cycle lengths add to the edge count.
#[test]
fn next_edge_walks_components() {
    for (strands, letters) in [
        (2, vec![1_i8; 4]),
        (3, vec![1, 1, 2, 2]),
        (3, vec![1, 1, 1, 1, 2, 2, 2, 2]),
        (4, vec![1, 1, 3, 3, 2, 2, 2, 2, 1, 1]),
        (2, vec![1; 40]),
        (2, vec![1; 64]),
    ] {
        let pd = closure(strands, &letters);
        let edges = u8::try_from(pd.edge_count()).unwrap();
        let mut visited = 0_usize;
        let mut seen = vec![false; usize::from(edges) + 1];
        for start in 1..=edges {
            if seen[usize::from(start)] {
                continue;
            }
            let comp = pd.component_of(start).unwrap();
            let mut e = start;
            loop {
                assert!(!seen[usize::from(e)]);
                seen[usize::from(e)] = true;
                visited += 1;
                assert_eq!(pd.component_of(e), Some(comp));
                e = pd.next_edge(e).unwrap();
                if e == start {
                    break;
                }
            }
        }
        assert_eq!(visited, usize::from(edges));
    }
}

// Given a braid closure, when its crossing list is read back through PdCode::new, then planarity
// and orientation rules accept it and give the same invariants.
#[test]
fn pd_new_round_trip() {
    let mut accepted = 0;
    for (strands, letters) in words() {
        let Ok(word) = BraidWord::new(strands, &letters) else {
            continue;
        };
        let Ok(pd) = braid_closure(&word) else {
            continue;
        };
        let Ok(again) = PdCode::new(pd.crossings()) else {
            continue;
        };
        accepted += 1;
        assert_eq!(again.crossing_count(), pd.crossing_count());
        assert_eq!(component_count(&again), component_count(&pd));
        assert_eq!(again.component_count(), pd.component_count());
        if component_count(&pd) == 1 && pd.crossing_count() <= 12 {
            assert_eq!(writhe(&again), writhe(&pd));
            assert_eq!(
                alexander_polynomial(&again).ok(),
                alexander_polynomial(&pd).ok()
            );
            assert_eq!(knot_determinant(&again).ok(), knot_determinant(&pd).ok());
        }
    }
    assert!(accepted > 20, "{accepted}");
}

// Given role lists with a zero label or a repeated edge, when from_oriented runs, then it fails.
#[test]
fn from_oriented_rejects_bad_roles() {
    let ok = Roles {
        under_in: 1,
        under_out: 2,
        over_in: 2,
        over_out: 1,
        positive: true,
    };
    for r in [
        Roles { under_in: 0, ..ok },
        Roles { under_out: 0, ..ok },
        Roles { over_in: 0, ..ok },
        Roles { over_out: 0, ..ok },
        Roles { over_in: 1, ..ok },
        Roles { over_out: 2, ..ok },
    ] {
        assert!(PdCode::from_oriented(&[r]).is_err(), "{r:?}");
    }
}

// Given braid words, when sigma_compare runs, then the sign follows the lowest generator.
#[test]
fn sigma_compare_signs() {
    let w = |s, l: &[i8]| BraidWord::new(s, l).unwrap();
    assert_eq!(
        sigma_compare(&w(3, &[1]), &w(3, &[])).unwrap(),
        Ordering::Greater
    );
    assert_eq!(
        sigma_compare(&w(3, &[-1]), &w(3, &[])).unwrap(),
        Ordering::Less
    );
    assert_eq!(
        sigma_compare(&w(3, &[2]), &w(3, &[])).unwrap(),
        Ordering::Greater
    );
    assert_eq!(
        sigma_compare(&w(3, &[2]), &w(3, &[1])).unwrap(),
        Ordering::Less
    );
    assert_eq!(
        sigma_compare(&w(3, &[1]), &w(3, &[1, 1])).unwrap(),
        Ordering::Less
    );
    assert_eq!(
        sigma_compare(&w(3, &[1, 2]), &w(3, &[1, 2])).unwrap(),
        Ordering::Equal
    );
}

// Given a zero factor, when checked_mul runs, then the product is zero; low exponents add.
#[test]
fn laurent_mul_edges() {
    let p = LaurentPoly::from_coefficients(-3, &[1, 2]).unwrap();
    let z = LaurentPoly::zero();
    assert!(p.checked_mul(&z).unwrap().is_zero());
    assert!(z.checked_mul(&p).unwrap().is_zero());
    assert!(z.checked_mul(&z).unwrap().is_zero());
    let q = LaurentPoly::from_coefficients(5, &[3]).unwrap();
    let r = p.checked_mul(&q).unwrap();
    assert_eq!(r.coefficients(), &[3, 6]);
    let one = LaurentPoly::from_coefficients(0, &[1]).unwrap();
    assert_eq!(one.checked_mul(&one).unwrap().coefficients(), &[1]);
}

// Given 64-crossing closures of many shapes (labels up to 128), when Seifert circles are counted,
// then they equal the strand count.
#[test]
fn seifert_count_at_the_label_limit() {
    let mut state = 0x1234_5679_u64;
    let mut checked = 0;
    for strands in 2..=6_usize {
        for _ in 0..40 {
            let mut letters = Vec::new();
            for _ in 0..64 {
                state = state
                    .wrapping_mul(6_364_136_223_846_793_005)
                    .wrapping_add(1_442_695_040_888_963_407);
                let g = i8::try_from((state >> 33) % (u64::try_from(strands).unwrap() - 1))
                    .unwrap()
                    + 1;
                letters.push(if (state >> 41) & 1 == 0 { g } else { -g });
            }
            let Ok(word) = BraidWord::new(strands, &letters) else {
                continue;
            };
            let Ok(pd) = braid_closure(&word) else {
                continue;
            };
            assert_eq!(seifert_circle_count(&pd), strands);
            assert_eq!(seifert_circle_count(&mirror(&pd)), strands);
            assert_eq!(is_alternating(&mirror(&pd)), is_alternating(&pd));
            checked += 1;
        }
    }
    assert!(checked > 100, "{checked}");
}

// Given closures of 15 to 20 crossings, when the Alexander polynomial is computed, then it is
// symmetric, equals its value on a rotated word, and its value at -1 gives the determinant.
#[test]
fn alexander_at_the_crossing_limit() {
    let mut done = 0;
    for len in 14..=20_usize {
        for shift in 0..2_usize {
            let mut letters: Vec<i8> = (0..len).map(|i| if i % 2 == 0 { 1 } else { -2 }).collect();
            if shift == 1 {
                letters.rotate_left(1);
            }
            letters[len - 1] = if len % 3 == 0 { 2 } else { letters[len - 1] };
            let pd = closure(3, &letters);
            let Ok(poly) = alexander_polynomial(&pd) else {
                continue;
            };
            done += 1;
            let c = poly.coefficients();
            assert!(
                c.iter().eq(c.iter().rev()) || c.iter().zip(c.iter().rev()).all(|(a, b)| a == &-b)
            );
            if let Ok(det) = knot_determinant(&pd) {
                let value = poly.evaluate(-1).unwrap_or(0).unsigned_abs();
                assert_eq!(value, u128::from(det));
            }
        }
    }
    assert!(done >= 6, "{done}");
}

// Given a closure whose components are renumbered (the order of components and the start edge of
// each one changed), when the crossing list is read back through PdCode::new, then the orientation
// is recovered: components, writhe and, for knots, the Alexander polynomial do not change.
#[test]
fn pd_new_recovers_orientation_after_relabelling() {
    let mut state = 0x0bad_cafe_u64;
    let mut next = move |m: usize| {
        state = state
            .wrapping_mul(6_364_136_223_846_793_005)
            .wrapping_add(1_442_695_040_888_963_407);
        usize::try_from(state >> 33).unwrap() % m
    };
    let mut tried = 0;
    for (strands, letters) in words() {
        let Ok(word) = BraidWord::new(strands, &letters) else {
            continue;
        };
        let Ok(pd) = braid_closure(&word) else {
            continue;
        };
        let edges = pd.edge_count();
        // Ranges of the components: contiguous labels with the same component index.
        let mut ranges: Vec<(usize, usize)> = Vec::new();
        for e in 1..=edges {
            let e8 = u8::try_from(e).unwrap();
            let same = e > 1 && pd.component_of(e8) == pd.component_of(e8 - 1);
            match ranges.last_mut() {
                Some(r) if same => r.1 = e,
                _ => ranges.push((e, e)),
            }
        }
        for _ in 0..4 {
            let mut order: Vec<usize> = (0..ranges.len()).collect();
            for i in (1..order.len()).rev() {
                order.swap(i, next(i + 1));
            }
            let mut map = vec![0_u8; edges + 1];
            let mut base = 1_usize;
            for &ci in &order {
                let (lo, hi) = ranges[ci];
                let len = hi - lo + 1;
                let off = next(len);
                for (e, slot) in map.iter_mut().enumerate().take(hi + 1).skip(lo) {
                    *slot = u8::try_from(base + (e - lo + off) % len).unwrap();
                }
                base += len;
            }
            let crossings: Vec<[u8; 4]> = pd
                .crossings()
                .iter()
                .map(|c| {
                    [
                        map[usize::from(c[0])],
                        map[usize::from(c[1])],
                        map[usize::from(c[2])],
                        map[usize::from(c[3])],
                    ]
                })
                .collect();
            let Ok(again) = PdCode::new(&crossings) else {
                continue;
            };
            tried += 1;
            assert_eq!(again.component_count(), pd.component_count());
            assert_eq!(writhe(&again), writhe(&pd), "{letters:?}");
            if component_count(&pd) == 1 && pd.crossing_count() <= 12 {
                assert_eq!(
                    alexander_polynomial(&again).ok(),
                    alexander_polynomial(&pd).ok()
                );
            }
        }
    }
    assert!(tried > 50, "{tried}");
}

// Given a zero letter, when a braid word is built, then it is refused (so no stored letter is 0).
#[test]
fn zero_letter_is_refused() {
    assert!(BraidWord::new(3, &[1, 0]).is_err());
    assert!(BraidWord::new(3, &[0]).is_err());
}
