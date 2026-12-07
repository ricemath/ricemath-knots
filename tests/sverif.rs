//! SVERIF-2: fresh oracle points (exact integers, no float) and edge checks of docs/sverif/dod.md.
#[cfg(test)]
mod common;

use std::fs;
use std::path::PathBuf;

use ricemath_knots::alexander::{
    alexander_polynomial, arf_invariant, conway_polynomial, knot_determinant,
};
use ricemath_knots::colorings::{fox_coloring_count, fox_coloring_count_mod, is_tricolorable};
use ricemath_knots::dehornoy::{braids_equal, handle_reduce, is_trivial_braid, sigma_compare};
use ricemath_knots::{
    BraidWord, Error, PdCode, braid_closure, component_count, exponent_sum, homfly_polynomial,
    is_alternating, jones_polynomial, kauffman_bracket, linking_number, mirror,
    seifert_circle_count, writhe,
};

/// The functions of the spec lists that have no fresh row: no route O oracle in
/// tools/oracle/formulas.py for them (reported in docs/sverif/report.md).
const NOT_COVERED: [&str; 9] = [
    "all_a_state_circles",
    "all_b_state_circles",
    "is_plus_adequate",
    "is_minus_adequate",
    "is_fox_colorable",
    "burau_matrix",
    "braid_index_lower_bound",
    "kink_count",
    "remove_kinks",
];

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
    let _ = ricemath_knots::moves::kink_count(&pd);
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
        let (r, _circles) = ricemath_knots::moves::remove_kinks(&pd).unwrap();
        assert_eq!(ricemath_knots::moves::kink_count(&r), 0);
        assert!(r.crossings().len() <= pd.crossings().len());
    }
}

#[test]
fn zz_probe() {
    let t = closure(2, &[1; 3]);
    eprintln!("trefoil {:?}", t.crossings());
    let h = closure(2, &[1; 2]);
    eprintln!("hopf {:?}", h.crossings());
    for c in [
        vec![[0, 0, 1, 1]],
        vec![[1, 1, 3, 3]],
        vec![[1, 1, 1, 2]],
        vec![[2, 1, 1, 2]],
        vec![[1, 2, 1, 2]],
        vec![[1, 2, 2, 1]],
        vec![[1, 3, 2, 4], [3, 1, 4, 2]],
        vec![[1, 4, 2, 3], [3, 1, 4, 2]],
        vec![[1, 3, 2, 4], [4, 2, 3, 1]],
        vec![[1, 2, 2, 3], [3, 4, 4, 1]],
    ] {
        eprintln!("{c:?} -> {:?}", PdCode::new(&c));
    }
    let hopf = h.crossings();
    let mut nine = Vec::new();
    for k in 0..10u8 {
        nine.extend(hopf.iter().map(|x| x.map(|l| l + 4 * k)));
    }
    let split = PdCode::new(&nine);
    eprintln!("split10 {:?}", split.map(|p| p.component_count()));
    let s9 = PdCode::new(&nine[..18]).unwrap();
    eprintln!("fox9 {:?}", fox_coloring_count(&s9, 65521));
    eprintln!("mod9 {:?}", fox_coloring_count_mod(&s9, 65535));
    let s10 = PdCode::new(&nine).unwrap();
    eprintln!("homfly10 {:?}", homfly_polynomial(&s10).map(|_| ()));
    let start = std::time::Instant::now();
    eprintln!("bracket24 {:?}", kauffman_bracket(&closure(2, &[1; 24])).map(|_| ()));
    eprintln!("jones24 {:?}", jones_polynomial(&closure(3, &[1, -2].repeat(12))).map(|_| ()));
    eprintln!("time {:?}", start.elapsed());
    let mut long = vec![2_i8];
    long.extend([3_i8, 4].repeat(31));
    long.push(-2);
    eprintln!("hr {:?}", handle_reduce(&BraidWord::new(5, &long).unwrap()).map(|r| r.len()));
    let b = BraidWord::new(2, &[1; 64]).unwrap();
    let mut out = [ricemath_knots::LaurentPoly::zero(); 4];
    eprintln!("burau {:?}", ricemath_knots::dehornoy::burau_matrix(&b, &mut out));
    let b = BraidWord::new(3, &[1, -2].repeat(32)).unwrap();
    let mut out = [ricemath_knots::LaurentPoly::zero(); 9];
    eprintln!("burau3 {:?}", ricemath_knots::dehornoy::burau_matrix(&b, &mut out));
    eprintln!("burau short {:?}", ricemath_knots::dehornoy::burau_matrix(&b, &mut out[..8]));
    eprintln!("closure {:?}", braid_closure(&BraidWord::new(4, &[1, 1]).unwrap()));
    let d = alexander_polynomial(&closure(2, &[1; 19])).unwrap();
    eprintln!("eval {:?}", d.evaluate(i64::MAX));
    eprintln!("bi21 {:?}", ricemath_knots::homfly::braid_index_lower_bound(&closure(2, &[1; 21])));
}
