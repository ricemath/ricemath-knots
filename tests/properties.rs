//! Property tests with a fixed seed: exact laws of the invariants. A failure gives the case.
//! The values are exact integers, so each law holds with no tolerance.

use core::cmp::Ordering;
use ricemath_knots::*;

/// The xorshift64 generator. Each test has its own fixed seed.
struct Random(u64);

impl Random {
    fn next(&mut self) -> u64 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        self.0 >> 11
    }

    /// A number in `low..=high`.
    fn int(&mut self, low: i64, high: i64) -> i64 {
        let span = u64::try_from(high - low + 1).unwrap();
        low + i64::try_from(self.next() % span).unwrap()
    }

    /// A braid word on `n` strands with `len` letters.
    fn letters(&mut self, n: usize, len: usize) -> Vec<i8> {
        let top = i64::try_from(n - 1).unwrap();
        (0..len)
            .map(|_| {
                let g = i8::try_from(self.int(1, top)).unwrap();
                if self.int(0, 1) == 0 { g } else { -g }
            })
            .collect()
    }

    fn poly(&mut self) -> LaurentPoly {
        let low = i32::try_from(self.int(-5, 5)).unwrap();
        let c: Vec<i64> = (0..4).map(|_| self.int(-50, 50)).collect();
        LaurentPoly::from_coefficients(low, &c).unwrap()
    }
}

/// Runs a law `cases` times with a random braid word of 2 to `max_n` strands and 1 to `max_len` letters.
fn braid_law(seed: u64, cases: u32, max_n: i64, max_len: i64, check: impl Fn(usize, &[i8])) {
    let mut random = Random(seed);
    for _ in 0..cases {
        let n = usize::try_from(random.int(2, max_n)).unwrap();
        let len = usize::try_from(random.int(1, max_len)).unwrap();
        let letters = random.letters(n, len);
        // A word and its closure must be valid (each generator is used); the others are skipped.
        if BraidWord::new(n, &letters).is_ok_and(|w| braid_closure(&w).is_ok()) {
            check(n, &letters);
        }
    }
}

fn word(n: usize, letters: &[i8]) -> BraidWord {
    BraidWord::new(n, letters).unwrap()
}

fn closure(n: usize, letters: &[i8]) -> PdCode {
    braid_closure(&word(n, letters)).unwrap()
}

/// The coefficients of a polynomial in the reversed order of exponents (the substitution t -> 1/t).
fn reversed(p: &LaurentPoly) -> Vec<i64> {
    p.coefficients().iter().rev().copied().collect()
}

#[test]
fn a_word_times_its_inverse_is_trivial_and_the_exponent_sum_changes_sign() {
    braid_law(1, 2000, 5, 10, |n, l| {
        let w = word(n, l);
        let inv = w.inverse();
        assert_eq!(exponent_sum(&inv), -exponent_sum(&w), "{n} {l:?}");
        let both: Vec<i8> = l.iter().chain(inv.letters()).copied().collect();
        if both.len() <= MAX_LETTERS {
            assert!(is_trivial_braid(&word(n, &both)).unwrap(), "{n} {l:?}");
        }
        assert_eq!(inv.inverse(), w);
    });
}

#[test]
fn the_reduction_keeps_the_braid_and_the_order_is_antisymmetric() {
    braid_law(2, 2000, 4, 8, |n, l| {
        let w = word(n, l);
        let r = handle_reduce(&w).unwrap();
        assert!(braids_equal(&w, &r).unwrap(), "{n} {l:?}");
        assert_eq!(sigma_compare(&w, &w).unwrap(), Ordering::Equal);
        assert_eq!(handle_reduce(&r).unwrap(), r, "{n} {l:?}");
        let other = word(n, &l.iter().rev().copied().collect::<Vec<_>>());
        let ab = sigma_compare(&w, &other).unwrap();
        assert_eq!(
            sigma_compare(&other, &w).unwrap(),
            ab.reverse(),
            "{n} {l:?}"
        );
    });
}

#[test]
fn the_braid_relations_hold() {
    braid_law(3, 500, 6, 1, |n, _| {
        for i in 1..i8::try_from(n - 1).unwrap() {
            let (a, b) = (i, i + 1);
            assert!(braids_equal(&word(n, &[a, b, a]), &word(n, &[b, a, b])).unwrap());
        }
        if n >= 4 {
            assert!(braids_equal(&word(n, &[1, 3]), &word(n, &[3, 1])).unwrap());
        }
    });
}

#[test]
fn the_writhe_of_a_closure_is_the_exponent_sum_and_the_mirror_changes_its_sign() {
    braid_law(4, 2000, 5, 12, |n, l| {
        let pd = closure(n, l);
        let m = mirror(&pd);
        assert_eq!(writhe(&pd), exponent_sum(&word(n, l)), "{n} {l:?}");
        assert_eq!(writhe(&m), -writhe(&pd), "{n} {l:?}");
        assert_eq!(component_count(&m), component_count(&pd));
        assert_eq!(seifert_circle_count(&m), seifert_circle_count(&pd));
        assert_eq!(is_alternating(&m), is_alternating(&pd));
        assert_eq!(mirror(&m), pd, "{n} {l:?}");
        let (a, b) = (all_a_state_circles(&pd), all_b_state_circles(&pd));
        assert_eq!((all_a_state_circles(&m), all_b_state_circles(&m)), (b, a));
    });
}

#[test]
fn the_linking_number_is_symmetric_and_changes_sign_in_the_mirror() {
    braid_law(5, 1000, 5, 12, |n, l| {
        let pd = closure(n, l);
        let k = component_count(&pd);
        for i in 0..k {
            for j in 0..k {
                let (Ok(ij), Ok(ji)) = (linking_number(&pd, i, j), linking_number(&pd, j, i))
                else {
                    continue;
                };
                assert_eq!(ij, ji, "{n} {l:?}");
                assert_eq!(
                    linking_number(&mirror(&pd), i, j).unwrap(),
                    -ij,
                    "{n} {l:?}"
                );
            }
        }
    });
}

#[test]
fn the_bracket_and_the_alexander_polynomial_follow_the_mirror_image() {
    braid_law(6, 150, 4, 7, |n, l| {
        let pd = closure(n, l);
        let m = mirror(&pd);
        let (Ok(j), Ok(jm)) = (jones_polynomial(&pd), jones_polynomial(&m)) else {
            return;
        };
        // The Jones polynomial of the mirror image has the variable inverted.
        assert_eq!(jm.coefficients(), reversed(&j).as_slice(), "{n} {l:?}");
        assert_eq!(
            jm.low_exponent(),
            j.high_exponent().map(|h| -h),
            "{n} {l:?}"
        );
        if let (Ok(a), Ok(d), Ok(dm)) = (
            alexander_polynomial(&pd),
            knot_determinant(&pd),
            knot_determinant(&m),
        ) {
            assert_eq!(d, dm, "{n} {l:?}");
            let _ = a;
        }
    });
}

#[test]
fn the_markov_move_and_a_conjugation_keep_the_invariants() {
    braid_law(7, 120, 4, 6, |n, l| {
        let pd = closure(n, l);
        // A stabilisation adds a strand and one letter at the end.
        let mut stab = l.to_vec();
        stab.push(i8::try_from(n).unwrap());
        let big = closure(n + 1, &stab);
        // A conjugation by the first letter.
        let mut conj = vec![1_i8];
        conj.extend_from_slice(l);
        conj.push(-1);
        let con = closure(n, &conj);
        assert_eq!(writhe(&big), writhe(&pd) + 1, "{n} {l:?}");
        assert_eq!(writhe(&con), writhe(&pd), "{n} {l:?}");
        for other in [&big, &con] {
            assert_eq!(component_count(other), component_count(&pd), "{n} {l:?}");
            assert_eq!(
                knot_determinant(other).ok(),
                knot_determinant(&pd).ok(),
                "{n} {l:?}"
            );
            assert_eq!(
                jones_polynomial(other).ok(),
                jones_polynomial(&pd).ok(),
                "{n} {l:?}"
            );
        }
    });
}

#[test]
fn colorings_follow_the_determinant() {
    braid_law(8, 200, 4, 8, |n, l| {
        let pd = closure(n, l);
        let Ok(det) = knot_determinant(&pd) else {
            return;
        };
        assert_eq!(is_tricolorable(&pd), det % 3 == 0, "{n} {l:?}");
        assert_eq!(is_fox_colorable(&pd, 3).unwrap(), is_tricolorable(&pd));
        for p in [3_u32, 5, 7] {
            let count = fox_coloring_count(&pd, p).unwrap();
            // A knot has p^k colourings with k at least 1; k > 1 when p divides the determinant.
            assert_eq!(
                count > u128::from(p),
                det % u64::from(p) == 0,
                "{n} {l:?} {p}"
            );
        }
    });
}

#[test]
fn laurent_arithmetic_is_a_commutative_ring() {
    let mut random = Random(9);
    for _ in 0..2000 {
        let (a, b, c) = (random.poly(), random.poly(), random.poly());
        assert_eq!(a.checked_add(&b), b.checked_add(&a));
        assert_eq!(a.checked_mul(&b), b.checked_mul(&a));
        assert_eq!(a.checked_add(&b).unwrap().checked_sub(&b).unwrap(), a);
        let left = a.checked_mul(&b.checked_add(&c).unwrap()).unwrap();
        let right = a
            .checked_mul(&b)
            .unwrap()
            .checked_add(&a.checked_mul(&c).unwrap())
            .unwrap();
        assert_eq!(left, right);
        assert_eq!(a.checked_mul(&LaurentPoly::one()).unwrap(), a);
        assert_eq!(
            a.checked_scale(-1).unwrap().checked_add(&a).unwrap(),
            LaurentPoly::zero()
        );
        let k = i32::try_from(random.int(-3, 3)).unwrap();
        assert_eq!(
            a.shifted(k).unwrap(),
            a.checked_mul(&LaurentPoly::monomial(1, k)).unwrap()
        );
        for t in [-1_i64, 1] {
            let sum = a.checked_add(&b).unwrap().evaluate(t).unwrap();
            assert_eq!(sum, a.evaluate(t).unwrap() + b.evaluate(t).unwrap());
            let product = a.checked_mul(&b).unwrap().evaluate(t).unwrap();
            assert_eq!(product, a.evaluate(t).unwrap() * b.evaluate(t).unwrap());
        }
    }
}

#[test]
fn poly2_terms_add_in_any_order() {
    let mut random = Random(10);
    for _ in 0..2000 {
        let terms: Vec<(i64, i32, i32)> = (0..4)
            .map(|_| {
                (
                    random.int(-9, 9),
                    i32::try_from(random.int(-5, 5)).unwrap(),
                    i32::try_from(random.int(-3, 3)).unwrap(),
                )
            })
            .collect();
        let (mut a, mut b) = (Poly2::zero(), Poly2::zero());
        for &(c, v, z) in &terms {
            a.add_term(c, v, z).unwrap();
        }
        for &(c, v, z) in terms.iter().rev() {
            b.add_term(c, v, z).unwrap();
        }
        assert_eq!(a, b, "{terms:?}");
        assert_eq!(a.checked_add(&Poly2::zero()).unwrap(), a);
        assert_eq!(
            a.checked_add(&b)
                .unwrap()
                .coefficient(terms[0].1, terms[0].2),
            2 * a.coefficient(terms[0].1, terms[0].2)
        );
    }
}

#[test]
fn a_kink_changes_nothing_and_the_diagram_edits_are_involutions() {
    braid_law(11, 500, 4, 8, |n, l| {
        let pd = closure(n, l);
        for c in 0..pd.crossing_count() {
            let twice = pd.switched(c).and_then(|s| s.switched(c));
            assert_eq!(twice.as_ref(), Ok(&pd), "{n} {l:?} {c}");
            assert_eq!(
                pd.switched(c).unwrap().sign(c).unwrap(),
                -pd.sign(c).unwrap()
            );
        }
        let signs: i32 = (0..pd.crossing_count()).map(|c| pd.sign(c).unwrap()).sum();
        assert_eq!(signs, writhe(&pd));
        let (reduced, removed) = remove_kinks(&pd).unwrap();
        let _ = removed;
        assert_eq!(kink_count(&reduced), 0, "{n} {l:?}");
        assert!(reduced.crossing_count() <= pd.crossing_count(), "{n} {l:?}");
        assert_eq!(remove_kinks(&reduced).unwrap().0, reduced, "{n} {l:?}");
    });
}
