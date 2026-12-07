//! SVERIF-2: fresh oracle points (exact integers, no float) and edge checks of docs/sverif/dod.md.
#[cfg(test)]
mod common;

use std::fs;
use std::path::PathBuf;

use ricemath_knots::alexander::{
    alexander_polynomial, arf_invariant, conway_polynomial, knot_determinant,
};
use ricemath_knots::bracket::{
    all_a_state_circles, all_b_state_circles, is_minus_adequate, is_plus_adequate,
};
use ricemath_knots::colorings::{
    fox_coloring_count, fox_coloring_count_mod, is_fox_colorable, is_tricolorable,
};
use ricemath_knots::dehornoy::{
    braids_equal, burau_matrix, handle_reduce, is_trivial_braid, sigma_compare,
};
use ricemath_knots::homfly::braid_index_lower_bound;
use ricemath_knots::moves::{kink_count, remove_kinks};
use ricemath_knots::{
    BraidWord, Error, LaurentPoly, PdCode, Roles, braid_closure, component_count, exponent_sum,
    homfly_polynomial, is_alternating, jones_polynomial, kauffman_bracket, linking_number, mirror,
    seifert_circle_count, writhe,
};

/// The functions of the spec lists that have no fresh row (reported in docs/sverif/report.md).
/// Every spec function has a route O oracle in `tools/sverif/fresh_points.py` today.
const NOT_COVERED: [&str; 0] = [];

/// The unreduced Burau matrix as `n`, then per entry (row-major) the coefficient count and the
/// Laurent encoding (nothing more for zero).
fn burau(b: &BraidWord) -> Result<Vec<i128>, Error> {
    let n = b.strands();
    let mut out = vec![LaurentPoly::default(); n * n];
    let size = burau_matrix(b, &mut out)?;
    let mut v = vec![i128::try_from(n).unwrap()];
    for p in out.iter().take(size) {
        v.push(i128::try_from(p.coefficients().len()).unwrap());
        v.extend(common::laurent(p));
    }
    Ok(v)
}

/// The kink-free diagram as a PD code, then the count of split circles.
fn kinks_removed(pd: &PdCode) -> Result<Vec<i128>, Error> {
    let (r, circles) = remove_kinks(pd)?;
    let mut v = common::pd(&r);
    v.push(i128::try_from(circles).unwrap());
    Ok(v)
}

fn word(text: &str) -> BraidWord {
    let (n, letters) = text.split_once(':').unwrap();
    let letters: Vec<i8> = letters.split(',').map(|l| l.parse().unwrap()).collect();
    BraidWord::new(n.parse().unwrap(), &letters).unwrap()
}

/// The crate value of one fresh row.
fn crate_value(f: &str, braids: &str, ints: &str) -> Result<Vec<i128>, Error> {
    let mut words = braids.split('|').map(word);
    let b = words.next().unwrap();
    let pd = braid_closure(&b).unwrap();
    let k: Vec<u32> = ints
        .split(';')
        .filter(|v| *v != "-")
        .map(|v| v.parse().unwrap())
        .collect();
    let mut second = || words.next().unwrap();
    match f {
        "writhe" => Ok(common::one(writhe(&pd))),
        "component_count" => Ok(common::one(component_count(&pd))),
        "exponent_sum" => Ok(common::one(exponent_sum(&b))),
        "braid_closure" => Ok(common::pd(&pd)),
        "mirror" => Ok(common::pd(&mirror(&pd))),
        "seifert_circle_count" => Ok(common::one(seifert_circle_count(&pd))),
        "is_alternating" => Ok(common::flag(is_alternating(&pd))),
        "is_tricolorable" => Ok(common::flag(is_tricolorable(&pd))),
        "fox_coloring_count" => fox_coloring_count(&pd, k[0]).map(common::one),
        "fox_coloring_count_mod" => fox_coloring_count_mod(&pd, k[0]).map(common::one),
        "linking_number" => linking_number(
            &pd,
            usize::try_from(k[0]).unwrap(),
            usize::try_from(k[1]).unwrap(),
        )
        .map(common::one),
        "is_trivial_braid" => is_trivial_braid(&b).map(common::flag),
        "handle_reduce" => handle_reduce(&b).map(|r| common::braid(&r)),
        "sigma_compare" => sigma_compare(&b, &second()).map(common::order),
        "braids_equal" => braids_equal(&b, &second()).map(common::flag),
        "kauffman_bracket" => kauffman_bracket(&pd).map(|p| common::laurent(&p)),
        "jones_polynomial" => jones_polynomial(&pd).map(|p| common::laurent(&p)),
        "homfly_polynomial" => homfly_polynomial(&pd).map(|p| common::poly2(&p)),
        "alexander_polynomial" => alexander_polynomial(&pd).map(|p| common::laurent(&p)),
        "conway_polynomial" => conway_polynomial(&pd).map(|p| common::laurent(&p)),
        "knot_determinant" => knot_determinant(&pd).map(common::one),
        "arf_invariant" => arf_invariant(&pd).map(common::one),
        "all_a_state_circles" => Ok(common::one(all_a_state_circles(&pd))),
        "all_b_state_circles" => Ok(common::one(all_b_state_circles(&pd))),
        "is_plus_adequate" => Ok(common::flag(is_plus_adequate(&pd))),
        "is_minus_adequate" => Ok(common::flag(is_minus_adequate(&pd))),
        "is_fox_colorable" => is_fox_colorable(&pd, k[0]).map(common::flag),
        "burau_matrix" => burau(&b),
        "braid_index_lower_bound" => braid_index_lower_bound(&pd).map(common::one),
        "kink_count" => Ok(common::one(kink_count(&pd))),
        "remove_kinks" => kinks_removed(&pd),
        other => panic!("unknown function {other}"),
    }
}

fn fresh_rows() -> Vec<Vec<String>> {
    let path =
        PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("tests/sverif/generated/fresh_points.tsv");
    let text = fs::read_to_string(path).unwrap();
    assert!(text.starts_with("# generator: tools/sverif/fresh_points.py "));
    text.lines()
        .filter(|l| !l.starts_with('#') && !l.starts_with("function"))
        .map(|l| l.split('\t').map(str::to_owned).collect())
        .collect()
}

/// Done criterion 1: every function of the spec lists has at least 3 fresh rows, or is named in
/// `NOT_COVERED`; a spec function that is neither fails the test.
#[test]
fn fresh_points_cover_spec_functions() {
    let rows = fresh_rows();
    let spec_dir = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("spec");
    let mut missing = Vec::new();
    for entry in fs::read_dir(spec_dir).unwrap() {
        let text = fs::read_to_string(entry.unwrap().path()).unwrap();
        let Some(list) = text.lines().find_map(|l| l.strip_prefix("functions:")) else {
            continue;
        };
        for f in list
            .trim()
            .trim_matches(['[', ']'])
            .split(',')
            .map(str::trim)
        {
            let count = rows.iter().filter(|r| r[0] == f).count();
            if count < 3 && !NOT_COVERED.contains(&f) {
                missing.push(format!("{f}: {count} rows"));
            }
        }
    }
    assert!(missing.is_empty(), "{missing:#?}");
}

fn closure(n: usize, letters: &[i8]) -> PdCode {
    braid_closure(&BraidWord::new(n, letters).unwrap()).unwrap()
}

fn invalid_name<V: core::fmt::Debug>(r: Result<V, Error>) -> &'static str {
    match r {
        Err(Error::InvalidInput { name, .. }) => name,
        other => panic!("expected InvalidInput, got {other:?}"),
    }
}

/// D2 and D3.14: the crate equals the fresh oracle points (route O, exact equality).
#[test]
fn fresh_points_match_oracle() {
    let mut failures = Vec::new();
    let rows = fresh_rows();
    for c in &rows {
        let want: Vec<i128> = c[3].split(';').map(|v| v.parse().unwrap()).collect();
        let got = crate_value(&c[0], &c[1], &c[2]);
        if got.as_ref().ok() != Some(&want) {
            failures.push(format!(
                "{} {} {}: want {want:?} got {got:?}",
                c[0], c[1], c[2]
            ));
        }
    }
    assert!(rows.len() > 500, "too few rows: {}", rows.len());
    assert!(failures.is_empty(), "{failures:#?}");
}

/// D3.1: the unknot.
#[test]
fn unknot_values() {
    let pd = PdCode::new(&[]).unwrap();
    assert_eq!(component_count(&pd), 1);
    assert_eq!(writhe(&pd), 0);
    assert_eq!(knot_determinant(&pd).unwrap(), 1);
    assert_eq!(
        common::laurent(&alexander_polynomial(&pd).unwrap()),
        vec![0, 1]
    );
    assert_eq!(common::laurent(&jones_polynomial(&pd).unwrap()), vec![0, 1]);
    assert_eq!(common::laurent(&kauffman_bracket(&pd).unwrap()), vec![0, 1]);
}

/// D3.4: braid word limits.
#[test]
fn braid_word_limits() {
    assert!(BraidWord::new(1, &[]).is_err());
    assert!(BraidWord::new(17, &[1]).is_err());
    assert!(BraidWord::new(3, &[0]).is_err());
    assert!(BraidWord::new(3, &[3]).is_err());
    assert!(BraidWord::new(2, &[1; 65]).is_err());
    assert!(BraidWord::new(2, &[1; 64]).is_ok());
    let all: Vec<i8> = (1..16).collect();
    assert!(BraidWord::new(16, &all).is_ok());
}

/// D3.5, D3.6, D3.7: crossing limits and links.
#[test]
fn crossing_limits_and_links() {
    assert_eq!(invalid_name(kauffman_bracket(&closure(2, &[1; 25]))), "pd");
    assert_eq!(
        invalid_name(alexander_polynomial(&closure(2, &[1; 21]))),
        "pd"
    );
    for k in (3..=17).step_by(2) {
        let pd = closure(2, &vec![1; k]);
        assert_eq!(knot_determinant(&pd).unwrap(), u64::try_from(k).unwrap());
    }
    for f in [alexander_polynomial, conway_polynomial] {
        assert!(f(&closure(2, &[1; 2])).is_err(), "a link must be refused");
    }
    assert!(knot_determinant(&closure(2, &[1; 2])).is_err());
}

/// D3.11, D3.12, D3.13: argument checks.
#[test]
fn argument_checks() {
    let pd = closure(2, &[1; 3]);
    for p in [0, 1, 4, 65537, u32::MAX] {
        assert_eq!(invalid_name(fox_coloring_count(&pd, p)), "p", "p = {p}");
    }
    for p in [2, 3, 5, 7, 11, 13, 65521] {
        assert!(fox_coloring_count(&pd, p).is_ok(), "p = {p}");
    }
    for n in [0, 1, 65536, u32::MAX] {
        assert_eq!(invalid_name(fox_coloring_count_mod(&pd, n)), "n", "n = {n}");
    }
    let link = closure(2, &[1; 2]);
    assert_eq!(invalid_name(linking_number(&link, 2, 0)), "i");
    assert_eq!(invalid_name(linking_number(&link, 0, 2)), "j");
    assert_eq!(invalid_name(linking_number(&link, 1, 1)), "j");
    assert_eq!(
        linking_number(&link, 0, 1).unwrap(),
        linking_number(&link, 1, 0).unwrap()
    );
}

/// D3.6 at the range end: a knot of 19 crossings (within the 20-crossing range).
#[test]
fn alexander_range_end_t2_19() {
    let pd = closure(2, &[1; 19]);
    assert_eq!(knot_determinant(&pd).unwrap(), 19);
    let delta = alexander_polynomial(&pd).unwrap();
    // T(2,k) for odd k: Delta = sum of (-t)^i for i = -(k-1)/2 ..= (k-1)/2, so k = 19
    // terms (degree 18 = 2g; the `laurent` vector holds the low exponent first).
    assert_eq!(delta.low_exponent(), Some(-9));
    assert_eq!(delta.high_exponent(), Some(9));
    let terms = delta.coefficients();
    assert_eq!(terms.len(), 19);
    for (i, c) in terms.iter().enumerate() {
        assert_eq!(*c, if i % 2 == 0 { 1 } else { -1 }, "term {i}");
    }
    assert_eq!(delta.evaluate(1).unwrap(), 1);
    assert_eq!(conway_polynomial(&pd).unwrap().evaluate(0).unwrap(), 1);
}

/// D3.6 at the range end: T(3,10) has 20 crossings, the limit of the range note.
#[test]
fn alexander_range_end_t3_10() {
    let pd = closure(3, &[1, 2].repeat(10));
    let delta = alexander_polynomial(&pd).unwrap();
    assert_eq!(delta.evaluate(1).unwrap(), 1);
    assert_eq!(delta.low_exponent(), delta.high_exponent().map(|h| -h));
    assert!(knot_determinant(&pd).is_ok());
    assert!(conway_polynomial(&pd).is_ok());
}

/// D3.16: `Display` and the `core::error::Error` trait.
#[test]
fn error_display() {
    let e = fox_coloring_count(&closure(2, &[1; 3]), 4).unwrap_err();
    assert!(e.to_string().starts_with("invalid input p"));
    let _: &dyn core::error::Error = &e;
}

/// The distinct first braid words of the fresh rows (fresh diagrams for the property checks).
fn fresh_words() -> Vec<BraidWord> {
    let mut texts: Vec<String> = fresh_rows()
        .iter()
        .map(|r| r[1].split('|').next().unwrap().to_owned())
        .collect();
    texts.sort();
    texts.dedup();
    texts.iter().map(|t| word(t)).collect()
}

/// D3.2, D3.19, D3.20: 64 and 65 crossings, 16 strands and 64 letters.
#[test]
fn crossing_count_limits() {
    let all: Vec<i8> = (1..16).cycle().take(64).collect();
    let pd = closure(16, &all);
    assert_eq!(pd.crossings().len(), 64);
    assert!(PdCode::new(pd.crossings()).is_ok());
    let mut more = pd.crossings().to_vec();
    more.push([129, 130, 129, 130]);
    assert_eq!(invalid_name(PdCode::new(&more)), "crossings");
    let m = mirror(&pd);
    assert_eq!(m.crossings().len(), 64);
    assert!(seifert_circle_count(&pd) > 0);
    let _ = is_alternating(&pd);
    let _ = kink_count(&pd);
}

/// D4.2, D4.3, D4.12: Alexander symmetry, Delta(1) = 1, mirror identities on fresh diagrams.
#[test]
fn mirror_and_alexander_properties() {
    let mut knots = 0;
    for b in fresh_words() {
        let pd = braid_closure(&b).unwrap();
        let m = mirror(&pd);
        assert_eq!(writhe(&m), -writhe(&pd), "{:?}", b.letters());
        if component_count(&pd) != 1 {
            continue;
        }
        knots += 1;
        let d = alexander_polynomial(&pd).unwrap();
        assert_eq!(d.evaluate(1).unwrap(), 1);
        assert_eq!(d.low_exponent(), d.high_exponent().map(|h| -h));
        let c = d.coefficients();
        assert!(c.iter().eq(c.iter().rev()), "{:?}", b.letters());
        assert_eq!(alexander_polynomial(&m).unwrap(), d, "{:?}", b.letters());
    }
    assert!(knots >= 5, "too few knots: {knots}");
}

/// D4.7, D4.8: braid relations via `braids_equal`; `handle_reduce` idempotent and
/// `is_trivial_braid` iff the reduced word is empty.
#[test]
fn braid_relation_properties() {
    let eq = |n: usize, a: &[i8], b: &[i8]| {
        braids_equal(
            &BraidWord::new(n, a).unwrap(),
            &BraidWord::new(n, b).unwrap(),
        )
        .unwrap()
    };
    assert!(eq(4, &[1, 3], &[3, 1]));
    assert!(eq(3, &[1, 2, 1], &[2, 1, 2]));
    assert!(eq(4, &[2, 3, 2], &[3, 2, 3]));
    assert!(eq(3, &[1, -1], &[]));
    assert!(!eq(3, &[1, 2], &[2, 1]));
    for b in fresh_words() {
        let r = handle_reduce(&b).unwrap();
        assert_eq!(handle_reduce(&r).unwrap().letters(), r.letters());
        assert_eq!(is_trivial_braid(&b).unwrap(), r.letters().is_empty());
        let mut both = b.letters().to_vec();
        both.extend_from_slice(b.inverse().letters());
        let w = BraidWord::new(b.strands(), &both).unwrap();
        assert!(is_trivial_braid(&w).unwrap(), "{:?}", b.letters());
    }
}

/// D4.11, D4.14: the mod count equals the Fox count at primes; `remove_kinks` leaves no kink.
#[test]
fn coloring_and_kink_properties() {
    for b in fresh_words() {
        let pd = braid_closure(&b).unwrap();
        for p in [3, 5, 7] {
            assert_eq!(
                fox_coloring_count_mod(&pd, p).unwrap(),
                fox_coloring_count(&pd, p).unwrap(),
                "{:?} p {p}",
                b.letters()
            );
        }
        // The second value is the count of split circles (spec/kinks.yaml), not of kinks.
        let (r, _circles) = remove_kinks(&pd).unwrap();
        assert_eq!(kink_count(&r), 0);
        assert!(r.crossings().len() <= pd.crossings().len());
    }
}

/// `p(s)` with `s` replaced by `1/s`.
fn invert(p: &LaurentPoly) -> LaurentPoly {
    let Some(high) = p.high_exponent() else {
        return *p;
    };
    let c: Vec<i64> = p.coefficients().iter().rev().copied().collect();
    LaurentPoly::from_coefficients(-high, &c).unwrap()
}

/// The closure of `b` with one more strand and the letter `+-n` (a Markov stabilization, R1).
fn stabilized(b: &BraidWord, sign: i8) -> PdCode {
    let n = b.strands();
    let mut l = b.letters().to_vec();
    l.push(sign * i8::try_from(n).unwrap());
    braid_closure(&BraidWord::new(n + 1, &l).unwrap()).unwrap()
}

/// D4.1, D4.4: Jones of the mirror is Jones with `t -> 1/t`; Jones at 1 is `(-2)^(c-1)`.
#[test]
fn jones_mirror_and_value_at_one() {
    for b in fresh_words() {
        let pd = braid_closure(&b).unwrap();
        let j = jones_polynomial(&pd).unwrap();
        assert_eq!(
            jones_polynomial(&mirror(&pd)).unwrap(),
            invert(&j),
            "{:?}",
            b.letters()
        );
        let c = u32::try_from(component_count(&pd)).unwrap();
        assert_eq!(
            j.evaluate(1).unwrap(),
            (-2_i128).pow(c - 1),
            "{:?}",
            b.letters()
        );
    }
}

/// D4.5: the bracket is unchanged by R2 (`s s^-1` inserted) and R3 (`s1 s2 s1 -> s2 s1 s2`);
/// a stabilization (a kink) multiplies it by `-A^(+-3)`, opposite for the two signs.
#[test]
fn bracket_reidemeister_properties() {
    for b in fresh_words() {
        let n = b.strands();
        let pd = braid_closure(&b).unwrap();
        let k = kauffman_bracket(&pd).unwrap();
        let mut r2 = vec![1, -1];
        r2.extend_from_slice(b.letters());
        let w = BraidWord::new(n, &r2).unwrap();
        assert_eq!(kauffman_bracket(&braid_closure(&w).unwrap()).unwrap(), k);
        if n >= 3 {
            let mut a = vec![1, 2, 1];
            a.extend_from_slice(b.letters());
            let mut c = vec![2, 1, 2];
            c.extend_from_slice(b.letters());
            let ka = kauffman_bracket(&braid_closure(&BraidWord::new(n, &a).unwrap()).unwrap());
            let kc = kauffman_bracket(&braid_closure(&BraidWord::new(n, &c).unwrap()).unwrap());
            assert_eq!(ka.unwrap(), kc.unwrap(), "{:?}", b.letters());
        }
        let plus = kauffman_bracket(&stabilized(&b, 1)).unwrap();
        let minus = kauffman_bracket(&stabilized(&b, -1)).unwrap();
        let e = if plus == k.checked_mul(&LaurentPoly::monomial(-1, 3)).unwrap() {
            3
        } else {
            -3
        };
        assert_eq!(plus, k.checked_mul(&LaurentPoly::monomial(-1, e)).unwrap());
        assert_eq!(
            minus,
            k.checked_mul(&LaurentPoly::monomial(-1, -e)).unwrap()
        );
        assert_eq!(
            jones_polynomial(&stabilized(&b, 1)).unwrap(),
            jones_polynomial(&pd).unwrap()
        );
    }
}

/// D4.6: `braids_equal` is an equivalence; `sigma_compare` is antisymmetric, transitive and
/// gives `Equal` exactly when `braids_equal` is true.
#[test]
fn sigma_compare_order_properties() {
    use core::cmp::Ordering;
    let mut words: Vec<BraidWord> = Vec::new();
    for b in fresh_words() {
        let n = b.strands();
        let mut l = vec![1, -1];
        l.extend_from_slice(b.letters());
        words.push(BraidWord::new(n, &l).unwrap());
        words.push(BraidWord::new(n, &[]).unwrap());
        words.push(b);
    }
    let mut equal_pairs = 0;
    for a in &words {
        assert!(braids_equal(a, a).unwrap());
        assert_eq!(sigma_compare(a, a).unwrap(), Ordering::Equal);
        for b in words.iter().filter(|b| b.strands() == a.strands()) {
            let ab = sigma_compare(a, b).unwrap();
            assert_eq!(
                sigma_compare(b, a).unwrap(),
                ab.reverse(),
                "{:?} {:?}",
                a.letters(),
                b.letters()
            );
            let eq = braids_equal(a, b).unwrap();
            assert_eq!(braids_equal(b, a).unwrap(), eq);
            assert_eq!(
                ab == Ordering::Equal,
                eq,
                "{:?} {:?}",
                a.letters(),
                b.letters()
            );
            equal_pairs += usize::from(eq && a.letters() != b.letters());
            for c in words.iter().filter(|c| c.strands() == a.strands()) {
                let bc = sigma_compare(b, c).unwrap();
                if ab != Ordering::Greater && bc != Ordering::Greater {
                    assert_ne!(sigma_compare(a, c).unwrap(), Ordering::Greater);
                }
                if eq && bc == Ordering::Equal {
                    assert!(braids_equal(a, c).unwrap());
                }
            }
        }
    }
    assert!(equal_pairs > 0);
}

/// D4.9: the Burau matrix of a word is the product of its letter matrices, and a permutation
/// matrix at t = 1.
#[test]
fn burau_product_and_permutation() {
    for b in fresh_words() {
        let n = b.strands();
        let mut m = vec![LaurentPoly::zero(); 25];
        assert_eq!(burau_matrix(&b, &mut m).unwrap(), n * n);
        let mut p = vec![LaurentPoly::zero(); 25];
        for i in 0..n {
            p[i * n + i] = LaurentPoly::one();
        }
        for &l in b.letters() {
            let mut x = vec![LaurentPoly::zero(); 25];
            burau_matrix(&BraidWord::new(n, &[l]).unwrap(), &mut x).unwrap();
            let mut q = vec![LaurentPoly::zero(); 25];
            for i in 0..n {
                for j in 0..n {
                    for k in 0..n {
                        let t = p[i * n + k].checked_mul(&x[k * n + j]).unwrap();
                        q[i * n + j] = q[i * n + j].checked_add(&t).unwrap();
                    }
                }
            }
            p = q;
        }
        assert_eq!(m[..n * n], p[..n * n], "{:?}", b.letters());
        for i in 0..n {
            let row: Vec<i128> = (0..n).map(|j| m[i * n + j].evaluate(1).unwrap()).collect();
            assert_eq!(
                row.iter().filter(|v| **v == 1).count(),
                1,
                "{:?}",
                b.letters()
            );
            assert_eq!(
                row.iter().filter(|v| **v == 0).count(),
                n - 1,
                "{:?}",
                b.letters()
            );
            let col = (0..n)
                .filter(|&k| m[k * n + i].evaluate(1).unwrap() == 1)
                .count();
            assert_eq!(col, 1, "{:?}", b.letters());
        }
    }
}

/// The split union of two diagrams: the labels of `b` shifted past those of `a`.
fn split_union(a: &PdCode, b: &PdCode) -> PdCode {
    let shift = u8::try_from(2 * a.crossings().len()).unwrap();
    let mut all = a.crossings().to_vec();
    all.extend(b.crossings().iter().map(|t| t.map(|l| l + shift)));
    PdCode::new(&all).unwrap()
}

/// D4.10: the Fox count is a power of p and at least p; the count of a split union is the
/// product, and the count of a connected sum (braid words on strands that share one) is the
/// product over p.
#[test]
fn fox_count_power_and_split_union() {
    let words = fresh_words();
    for (i, b) in words.iter().enumerate() {
        let pd = braid_closure(b).unwrap();
        for p in [3_u32, 5, 7] {
            let c = fox_coloring_count(&pd, p).unwrap();
            assert!(c >= u128::from(p));
            let mut r = c;
            while r % u128::from(p) == 0 {
                r /= u128::from(p);
            }
            assert_eq!(r, 1, "{:?} p {p}", b.letters());
            let other = braid_closure(&words[(i + 1) % words.len()]).unwrap();
            if pd.crossings().len() + other.crossings().len() <= 64 {
                let u = split_union(&pd, &other);
                let d = fox_coloring_count(&other, p).unwrap();
                // The colorings of a split union are independent: the product, not c d / p.
                assert_eq!(fox_coloring_count(&u, p).unwrap(), c * d);
                assert_eq!(
                    component_count(&u),
                    component_count(&pd) + component_count(&other)
                );
            }
            let ob = &words[(i + 1) % words.len()];
            let shift = i8::try_from(b.strands() - 1).unwrap();
            let mut l = b.letters().to_vec();
            l.extend(ob.letters().iter().map(|x| x + x.signum() * shift));
            let sum = BraidWord::new(b.strands() + ob.strands() - 1, &l).unwrap();
            let d = fox_coloring_count(&other, p).unwrap();
            let got = fox_coloring_count(&braid_closure(&sum).unwrap(), p).unwrap();
            assert_eq!(
                got,
                c * d / u128::from(p),
                "{:?} {:?}",
                b.letters(),
                ob.letters()
            );
        }
    }
}

/// D4.13: Seifert circles minus crossings has the parity of the component count.
#[test]
fn seifert_parity() {
    for b in fresh_words() {
        let pd = braid_closure(&b).unwrap();
        let s = i64::try_from(seifert_circle_count(&pd)).unwrap();
        let n = i64::try_from(pd.crossings().len()).unwrap();
        let c = i64::try_from(component_count(&pd)).unwrap();
        assert_eq!((s - n - c).rem_euclid(2), 0, "{:?}", b.letters());
    }
}

/// D4.15, D4.16: an adequate side fixes the extreme bracket degree; a reduced alternating
/// connected closure has Jones span (in `s = t^(1/2)`) equal to twice the crossing count.
#[test]
fn adequacy_and_alternating_span() {
    let (mut plus, mut alt) = (0, 0);
    for b in fresh_words() {
        let pd = braid_closure(&b).unwrap();
        let n = i32::try_from(pd.crossings().len()).unwrap();
        let k = kauffman_bracket(&pd).unwrap();
        let sa = i32::try_from(all_a_state_circles(&pd)).unwrap();
        let sb = i32::try_from(all_b_state_circles(&pd)).unwrap();
        if is_plus_adequate(&pd) {
            plus += 1;
            assert_eq!(k.high_exponent(), Some(n + 2 * sa - 2), "{:?}", b.letters());
        }
        if is_minus_adequate(&pd) {
            assert_eq!(k.low_exponent(), Some(-n - 2 * sb + 2), "{:?}", b.letters());
        }
        let connected =
            (1..b.strands()).all(|i| b.letters().iter().any(|l| l.unsigned_abs() as usize == i));
        if connected && is_alternating(&pd) && is_plus_adequate(&pd) && is_minus_adequate(&pd) {
            alt += 1;
            let j = jones_polynomial(&pd).unwrap();
            let span = j.high_exponent().unwrap() - j.low_exponent().unwrap();
            assert_eq!(span, 2 * n, "{:?}", b.letters());
        }
    }
    assert!(plus > 0 && alt > 0, "plus {plus} alternating {alt}");
}

/// D4.17: a relabelled PD code (other edge ids, other crossing order) gives the same values.
#[test]
fn relabelled_pd_same_invariants() {
    for b in fresh_words() {
        let pd = braid_closure(&b).unwrap();
        let x = pd.crossings().len();
        let roles: Vec<Roles> = (0..x)
            .rev()
            .map(|i| {
                let r = pd.roles(i).unwrap();
                let f = |e: u8| 255 - e;
                Roles {
                    under_in: f(r.under_in),
                    under_out: f(r.under_out),
                    over_in: f(r.over_in),
                    over_out: f(r.over_out),
                    positive: r.positive,
                }
            })
            .collect();
        let q = PdCode::from_oriented(&roles).unwrap();
        let mut rev = pd.crossings().to_vec();
        rev.reverse();
        let r = PdCode::new(&rev).unwrap();
        for d in [&q, &r] {
            assert_eq!(component_count(d), component_count(&pd));
            assert_eq!(writhe(d), writhe(&pd));
            assert_eq!(seifert_circle_count(d), seifert_circle_count(&pd));
            assert_eq!(is_alternating(d), is_alternating(&pd));
            assert_eq!(kauffman_bracket(d).unwrap(), kauffman_bracket(&pd).unwrap());
            assert_eq!(jones_polynomial(d).unwrap(), jones_polynomial(&pd).unwrap());
            assert_eq!(
                homfly_polynomial(d).unwrap(),
                homfly_polynomial(&pd).unwrap()
            );
            assert_eq!(
                fox_coloring_count(d, 3).unwrap(),
                fox_coloring_count(&pd, 3).unwrap()
            );
            if component_count(&pd) == 1 {
                assert_eq!(
                    alexander_polynomial(d).unwrap(),
                    alexander_polynomial(&pd).unwrap()
                );
            }
        }
    }
}

fn no_value<V: core::fmt::Debug>(r: Result<V, Error>) {
    match r {
        Err(Error::NoValue { .. }) => {}
        other => panic!("expected NoValue, got {other:?}"),
    }
}

/// `k` split copies of the Hopf link closure, the labels of copy `c` moved up by `4 c`.
fn split_hopf(k: u8) -> PdCode {
    let hopf = closure(2, &[1; 2]);
    let mut all = Vec::new();
    for c in 0..k {
        all.extend(hopf.crossings().iter().map(|x| x.map(|l| l + 4 * c)));
    }
    PdCode::new(&all).unwrap()
}

/// D3.3: one malformed PD code per rule of `PdCode::new`.
#[test]
fn pd_code_malformed() {
    // The labels of the trefoil closure with 1 and 3 exchanged: not consecutive along the knot.
    let swap = |l: u8| match l {
        1 => 3,
        3 => 1,
        o => o,
    };
    let trefoil: Vec<[u8; 4]> = closure(2, &[1; 3])
        .crossings()
        .iter()
        .map(|x| x.map(swap))
        .collect();
    let cases: [(&str, Vec<[u8; 4]>); 6] = [
        ("label 0", vec![[0, 0, 1, 1]]),
        ("label above 2n", vec![[1, 1, 3, 3]]),
        ("label three times", vec![[1, 1, 1, 2]]),
        ("labels not consecutive", trefoil),
        ("not planar", vec![[1, 2, 1, 2]]),
        ("not planar, 2 crossings", vec![[1, 4, 2, 3], [3, 1, 4, 2]]),
    ];
    for (rule, code) in cases {
        let r = PdCode::new(&code);
        eprintln!("{rule}: {r:?}");
        assert_eq!(invalid_name(r), "crossings", "{rule}");
    }
}

/// D3.5: the bracket accepts a 24-crossing diagram and refuses 25.
#[test]
fn bracket_accepts_24_crossings() {
    assert_eq!(invalid_name(kauffman_bracket(&closure(2, &[1; 25]))), "pd");
    assert_eq!(invalid_name(jones_polynomial(&closure(2, &[1; 25]))), "pd");
    let start = std::time::Instant::now();
    assert!(kauffman_bracket(&closure(2, &[1; 24])).is_ok());
    eprintln!("bracket of 24 crossings: {:?}", start.elapsed());
}

/// D3.8: HOMFLY-PT and the braid index bound refuse 21 crossings; a result outside the
/// window of `Poly2` is `NoValue` (ten split Hopf links: z exponent below -12).
#[test]
fn homfly_limits() {
    let pd = closure(2, &[1; 21]);
    assert_eq!(invalid_name(homfly_polynomial(&pd)), "pd");
    assert_eq!(invalid_name(braid_index_lower_bound(&pd)), "pd");
    let ten = split_hopf(10);
    assert_eq!(ten.crossings().len(), 20);
    no_value(homfly_polynomial(&ten));
    no_value(braid_index_lower_bound(&ten));
}

/// D3.9: a fresh 64-letter word whose reduced word has more than 64 letters is `NoValue`.
#[test]
fn handle_reduce_long_result() {
    let mut letters = vec![2_i8];
    letters.extend([3_i8, 4].repeat(31));
    letters.push(-2);
    let b = BraidWord::new(5, &letters).unwrap();
    no_value(handle_reduce(&b));
}

/// D3.10: Burau refuses a short `out` buffer and the strand counts 1 and 17 (at `BraidWord::new`).
#[test]
fn burau_limits() {
    use ricemath_knots::LaurentPoly;
    use ricemath_knots::dehornoy::burau_matrix;
    assert!(BraidWord::new(1, &[]).is_err());
    assert!(BraidWord::new(17, &[]).is_err());
    let b = BraidWord::new(3, &[1, -2].repeat(32)).unwrap();
    let mut out = [LaurentPoly::zero(); 9];
    assert_eq!(invalid_name(burau_matrix(&b, &mut out[..8])), "out");
    assert_eq!(burau_matrix(&b, &mut out).unwrap(), 9);
    let b = BraidWord::new(2, &[1; 64]).unwrap();
    assert_eq!(burau_matrix(&b, &mut out).unwrap(), 4);
}

/// D3.11, D3.12, D3.15: a count above u128 is `NoValue`, never a wrapped value.
#[test]
fn coloring_count_overflow() {
    let nine = split_hopf(9);
    assert_eq!(component_count(&nine), 18);
    no_value(fox_coloring_count(&nine, 65521));
    no_value(fox_coloring_count_mod(&nine, 65535));
    // Fewer copies fit: one Hopf link at p = 65521 gives p colorings (determinant 2).
    assert_eq!(fox_coloring_count(&split_hopf(1), 65521).unwrap(), 65521);
}

/// D3.17: the `name` of every refusal collected here is in the list of PLAN.md C3 or is a
/// function argument name (`out` of `burau_matrix`, `roles` of `PdCode::from_oriented`).
#[test]
fn error_names_listed() {
    let allowed = [
        "crossings",
        "roles",
        "crossing",
        "strands",
        "letters",
        "pd",
        "b",
        "i",
        "j",
        "p",
        "t",
        "n",
        "out",
    ];
    let pd = closure(2, &[1; 3]);
    let link = closure(2, &[1; 2]);
    let big = closure(2, &[1; 25]);
    let names = [
        invalid_name(PdCode::new(&[[0, 0, 1, 1]])),
        invalid_name(BraidWord::new(1, &[])),
        invalid_name(BraidWord::new(2, &[1; 65])),
        invalid_name(pd.switched(9)),
        invalid_name(kauffman_bracket(&big)),
        invalid_name(homfly_polynomial(&big)),
        invalid_name(alexander_polynomial(&link)),
        invalid_name(braid_closure(&BraidWord::new(4, &[1]).unwrap())),
        invalid_name(braids_equal(&word("2:1"), &word("3:1"))),
        invalid_name(linking_number(&link, 2, 0)),
        invalid_name(linking_number(&link, 0, 2)),
        invalid_name(fox_coloring_count(&pd, 4)),
        invalid_name(fox_coloring_count_mod(&pd, 1)),
        invalid_name(alexander_polynomial(&pd).unwrap().evaluate(2)),
    ];
    for n in names {
        assert!(allowed.contains(&n), "name {n} is not in the list");
    }
}

/// D3.20: a word that does not touch every strand position is refused with name `b`.
#[test]
fn closure_needs_every_strand() {
    let b = BraidWord::new(4, &[1, 1]).unwrap();
    assert_eq!(invalid_name(braid_closure(&b)), "b");
    let b = BraidWord::new(4, &[2]).unwrap();
    assert_eq!(invalid_name(braid_closure(&b)), "b");
    // Letters 1 and 3 touch the positions 0, 1 and 2, 3: every position takes part.
    assert!(braid_closure(&BraidWord::new(4, &[1, 3]).unwrap()).is_ok());
    assert!(braid_closure(&BraidWord::new(4, &[1, 2, 3]).unwrap()).is_ok());
}

/// The 11 calls of D1.14 on one braid and its closure, as Debug text. The names resolve where the
/// macro is invoked, so one body serves the module path scope and the crate root scope.
macro_rules! d1_14_calls {
    ($b:expr) => {{
        let b: &BraidWord = $b;
        let pd = braid_closure(b).unwrap();
        let n = b.strands();
        let mut m = vec![LaurentPoly::zero(); n * n];
        let size = burau_matrix(b, &mut m);
        let mut v = vec![
            format!("{:?}", arf_invariant(&pd)),
            format!("{:?}", all_a_state_circles(&pd)),
            format!("{:?}", all_b_state_circles(&pd)),
            format!("{:?}", is_plus_adequate(&pd)),
            format!("{:?}", is_minus_adequate(&pd)),
            format!("{size:?} {m:?}"),
            format!("{:?}", braid_index_lower_bound(&pd)),
            format!("{:?}", kink_count(&pd)),
            format!("{:?}", remove_kinks(&pd)),
        ];
        for k in 2..8 {
            v.push(format!("{:?}", fox_coloring_count_mod(&pd, k)));
            v.push(format!("{:?}", is_fox_colorable(&pd, k)));
        }
        v
    }};
}

/// The calls through the crate root only: this module imports no function module.
mod via_root {
    use ricemath_knots::{
        BraidWord, LaurentPoly, all_a_state_circles, all_b_state_circles, arf_invariant,
        braid_closure, braid_index_lower_bound, burau_matrix, fox_coloring_count_mod,
        is_fox_colorable, is_minus_adequate, is_plus_adequate, kink_count, remove_kinks,
    };

    pub(super) fn calls(b: &BraidWord) -> Vec<String> {
        d1_14_calls!(b)
    }
}

/// D1.14 (F5, PLAN.md C9): the 11 functions that were reachable only by module path are also
/// exported at the crate root, and the root call returns the value of the module path call.
#[test]
fn root_reexports_equal_module_paths() {
    let words: [(usize, &[i8]); 4] = [
        (2, &[1, 1, 1]),
        (3, &[1, -2, 1, -2]),
        (2, &[1, 1]),
        (3, &[1, 1, 2]),
    ];
    for (n, letters) in words {
        let b = BraidWord::new(n, letters).unwrap();
        let module_path = d1_14_calls!(&b);
        assert_eq!(module_path.len(), 21);
        assert_eq!(via_root::calls(&b), module_path);
    }
}
