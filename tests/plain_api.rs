//! The plain calls and their results do not change: `tests/data/plain_api.tsv` has each call and its result.
//! Every result is an exact integer or a list of integers, so the text of `{:?}` has the same bits on each
//! computer. The gate runs this test on each processor it uses. After a wanted change run it with `WRITE_PINS=1`.

use core::fmt::Debug;
use ricemath_knots::*;
use std::collections::BTreeMap;

/// The call as text, and its result. A buffer that the call fills is a part of the result.
macro_rules! pins {
    ($($call:expr;)+) => { [$((stringify!($call), text(&$call))),+] };
}

fn text(value: &impl Debug) -> String {
    format!("{value:?}")
}

/// Runs a call that fills `out`, and returns both.
fn with<T: Clone, R>(out: &[T], call: impl FnOnce(&mut [T]) -> R) -> (R, Vec<T>) {
    let mut out = out.to_vec();
    (call(&mut out), out)
}

fn table(text: &str) -> BTreeMap<String, String> {
    text.lines()
        .filter_map(|line| line.split_once('\t'))
        .map(|(call, result)| (call.to_string(), result.to_string()))
        .collect()
}

/// The calls of `old` that are absent or have another result in `new`. A new call is not a change.
fn changes(old: &str, new: &str) -> Vec<String> {
    let new = table(new);
    table(old)
        .into_iter()
        .filter(|(call, result)| new.get(call) != Some(result))
        .map(|(call, result)| format!("{call}: was {result}, is {:?}", new.get(&call)))
        .collect()
}

fn word(n: usize, letters: &[i8]) -> BraidWord {
    BraidWord::new(n, letters).unwrap()
}

fn closure(n: usize, letters: &[i8]) -> PdCode {
    braid_closure(&word(n, letters)).unwrap()
}

fn trefoil() -> PdCode {
    PdCode::new(&[[4, 2, 5, 1], [2, 6, 3, 5], [6, 4, 1, 3]]).unwrap()
}

fn hopf() -> PdCode {
    PdCode::new(&[[3, 2, 4, 1], [2, 3, 1, 4]]).unwrap()
}

fn poly(low: i32, c: &[i64]) -> LaurentPoly {
    LaurentPoly::from_coefficients(low, c).unwrap()
}

fn role(a: u8, b: u8, c: u8, d: u8, positive: bool) -> Roles {
    Roles {
        under_in: a,
        under_out: b,
        over_in: c,
        over_out: d,
        positive,
    }
}

fn diagram_calls() -> Vec<(&'static str, String)> {
    pins! {
        component_count(&trefoil());
        component_count(&hopf());
        component_count(&closure(3, &[1, -2, 1, -2]));
        component_count(&PdCode::unknot());
        writhe(&trefoil());
        writhe(&hopf());
        writhe(&closure(3, &[1, -2, 1, -2]));
        writhe(&closure(4, &[1, 2, -3, 1, 2, 2]));
        linking_number(&hopf(), 0, 1);
        linking_number(&closure(4, &[1, 1, 3, 3, -2, -2]), 0, 1);
        linking_number(&hopf(), 1, 0);
        linking_number(&hopf(), 0, 5);
        linking_number(&trefoil(), 0, 0);
        braid_closure(&word(3, &[1, -2, 1, -2, 2]));
        braid_closure(&word(2, &[1, 1, 1]));
        braid_closure(&word(2, &[]));
        exponent_sum(&word(3, &[1, -2, 1, -2, 2, 2]));
        exponent_sum(&word(5, &[4, 3, -2, 1, 1, 1]));
        exponent_sum(&word(2, &[]));
        mirror(&trefoil());
        mirror(&closure(3, &[1, -2, 1, 1, -2]));
        seifert_circle_count(&trefoil());
        seifert_circle_count(&closure(4, &[1, 2, -3, 1, 2, 2]));
        is_alternating(&trefoil());
        is_alternating(&closure(3, &[1, -2, 1, -2]));
        is_alternating(&closure(3, &[1, 1, 2, 2]));
        kink_count(&closure(3, &[1, 1, 2]));
        kink_count(&trefoil());
        remove_kinks(&closure(3, &[1, 1, 2]));
        remove_kinks(&closure(3, &[1, -2, 1, -2, 2, 2]));
        remove_kinks(&trefoil());
    }
    .to_vec()
}

fn invariant_calls() -> Vec<(&'static str, String)> {
    pins! {
        kauffman_bracket(&trefoil());
        kauffman_bracket(&hopf());
        kauffman_bracket(&closure(3, &[1, -2, 1, -2]));
        jones_polynomial(&trefoil());
        jones_polynomial(&mirror(&trefoil()));
        jones_polynomial(&closure(3, &[1, -2, 1, -2]));
        jones_polynomial(&closure(4, &[1, 2, 3, 1, 2]));
        all_a_state_circles(&trefoil());
        all_a_state_circles(&closure(3, &[1, -2, 1, -2]));
        all_b_state_circles(&trefoil());
        all_b_state_circles(&closure(3, &[1, -2, 1, -2]));
        is_plus_adequate(&trefoil());
        is_plus_adequate(&closure(3, &[1, -2, 1, -2]));
        is_minus_adequate(&trefoil());
        is_minus_adequate(&closure(3, &[1, -2, 1, -2]));
        alexander_polynomial(&trefoil());
        alexander_polynomial(&closure(3, &[1, -2, 1, -2]));
        alexander_polynomial(&closure(4, &[1, 2, 3, 1, 2]));
        alexander_polynomial(&hopf());
        conway_polynomial(&trefoil());
        conway_polynomial(&closure(3, &[1, -2, 1, -2]));
        knot_determinant(&trefoil());
        knot_determinant(&closure(3, &[1, -2, 1, -2]));
        knot_determinant(&closure(4, &[1, 2, 3, 1, 2]));
        knot_determinant(&hopf());
        arf_invariant(&trefoil());
        arf_invariant(&closure(3, &[1, -2, 1, -2]));
        arf_invariant(&closure(4, &[1, 2, 3, 1, 2]));
        homfly_polynomial(&trefoil());
        homfly_polynomial(&closure(3, &[1, -2, 1, -2]));
        homfly_polynomial(&hopf());
        braid_index_lower_bound(&trefoil());
        braid_index_lower_bound(&closure(4, &[1, 2, 3, 1, 2]));
        fox_coloring_count(&trefoil(), 3);
        fox_coloring_count(&closure(3, &[1, -2, 1, -2]), 5);
        fox_coloring_count(&closure(3, &[1, -2, 1, -2]), 7);
        fox_coloring_count(&trefoil(), 4);
        fox_coloring_count_mod(&trefoil(), 4);
        fox_coloring_count_mod(&closure(3, &[1, -2, 1, -2]), 6);
        fox_coloring_count_mod(&hopf(), 2);
        is_fox_colorable(&trefoil(), 3);
        is_fox_colorable(&closure(3, &[1, -2, 1, -2]), 3);
        is_fox_colorable(&closure(3, &[1, -2, 1, -2]), 5);
        is_tricolorable(&trefoil());
        is_tricolorable(&closure(3, &[1, -2, 1, -2]));
        is_tricolorable(&closure(4, &[1, 2, 3, 1, 2]));
    }
    .to_vec()
}

fn braid_calls() -> Vec<(&'static str, String)> {
    pins! {
        handle_reduce(&word(3, &[1, 2, -2, -1, 1, 1]));
        handle_reduce(&word(4, &[2, 1, -2, 3, -1, 3, -3]));
        handle_reduce(&word(2, &[]));
        is_trivial_braid(&word(3, &[1, 2, -2, -1]));
        is_trivial_braid(&word(3, &[1, 2, 1]));
        is_trivial_braid(&word(2, &[]));
        braids_equal(&word(3, &[1, 2, 1]), &word(3, &[2, 1, 2]));
        braids_equal(&word(3, &[1, 2, 1]), &word(3, &[1, 2]));
        braids_equal(&word(3, &[1, 2]), &word(4, &[1, 2]));
        sigma_compare(&word(3, &[1, 2]), &word(3, &[2, 1]));
        sigma_compare(&word(3, &[2, 1]), &word(3, &[1, 2]));
        sigma_compare(&word(3, &[1, -2, 1]), &word(3, &[1, -2, 1]));
        sigma_compare(&word(3, &[1]), &word(4, &[1]));
        with(&vec![LaurentPoly::zero(); 9], |out| burau_matrix(&word(3, &[1, -2, 1]), out));
        with(&vec![LaurentPoly::zero(); 4], |out| burau_matrix(&word(2, &[1, 1, 1]), out));
        with(&vec![LaurentPoly::zero(); 4], |out| burau_matrix(&word(3, &[1]), out));
        word(4, &[1, -3, 2]).strands();
        word(4, &[1, -3, 2]).letters().to_vec();
        word(4, &[1, -3, 2]).len();
        word(4, &[]).is_empty();
        word(4, &[1, -3, 2]).inverse();
        BraidWord::new(1, &[1]);
        BraidWord::new(0, &[]);
        BraidWord::new(3, &[0]);
        BraidWord::new(3, &[-3, 4]);
        BraidWord::new(17, &[1]);
    }
    .to_vec()
}

fn pd_calls() -> Vec<(&'static str, String)> {
    pins! {
        PdCode::unknot();
        PdCode::new(&[[4, 2, 5, 1], [2, 6, 3, 5], [6, 4, 1, 3]]);
        PdCode::new(&[[1, 1, 2, 2]]);
        PdCode::new(&[[1, 2, 3, 4]]);
        PdCode::new(&[[4, 2, 5, 1]]);
        PdCode::new(&[]);
        PdCode::from_oriented(&[role(1, 2, 3, 4, true)]);
        PdCode::from_oriented(&[role(4, 2, 5, 1, true), role(2, 6, 3, 5, true)]);
        PdCode::from_oriented(&[]);
        trefoil().crossings().to_vec();
        trefoil().crossing_count();
        trefoil().edge_count();
        trefoil().component_count();
        hopf().component_of(1);
        hopf().component_of(4);
        hopf().component_of(200);
        hopf().next_edge(1);
        hopf().next_edge(3);
        hopf().next_edge(0);
        trefoil().roles(0);
        trefoil().roles(2);
        trefoil().roles(3);
        trefoil().sign(0);
        trefoil().sign(1);
        trefoil().sign(9);
        trefoil().switched(0);
        trefoil().switched(1);
        trefoil().switched(3);
        trefoil().smoothed(0);
        hopf().smoothed(1);
        trefoil().smoothed(7);
        role(1, 2, 3, 4, true).tuple();
        role(1, 2, 3, 4, false).tuple();
        role(1, 2, 3, 4, true).switched();
        role(9, 8, 7, 6, false).switched();
    }
    .to_vec()
}

fn poly_calls() -> Vec<(&'static str, String)> {
    pins! {
        LaurentPoly::zero();
        LaurentPoly::one();
        LaurentPoly::monomial(-7, 3);
        LaurentPoly::monomial(0, 3);
        LaurentPoly::monomial(i64::MIN, -2);
        poly(-2, &[1, 0, -3, 5]);
        LaurentPoly::from_coefficients(0, &[0, 0]);
        LaurentPoly::from_coefficients(i32::MAX, &[1, 1]);
        LaurentPoly::from_coefficients(0, &[1; 129]);
        poly(-2, &[1, 0, -3, 5]).is_zero();
        poly(-2, &[1, 0, -3, 5]).low_exponent();
        poly(-2, &[1, 0, -3, 5]).high_exponent();
        LaurentPoly::zero().low_exponent();
        LaurentPoly::zero().high_exponent();
        poly(-2, &[1, 0, -3, 5]).coefficients().to_vec();
        poly(-2, &[1, 0, -3, 5]).coefficient(0);
        poly(-2, &[1, 0, -3, 5]).coefficient(9);
        poly(-2, &[1, 0, -3, 5]).coefficient(i32::MIN);
        poly(-2, &[1, 0, -3, 5]).checked_add(&poly(0, &[7, 3]));
        poly(-2, &[1, 0, -3, 5]).checked_sub(&poly(0, &[7, 3]));
        poly(0, &[i64::MAX]).checked_add(&poly(0, &[1]));
        poly(0, &[i64::MIN]).checked_sub(&poly(0, &[1]));
        poly(-2, &[1, 0, -3, 5]).checked_scale(-4);
        poly(0, &[i64::MAX]).checked_scale(2);
        poly(-2, &[1, 0, -3, 5]).checked_mul(&poly(1, &[2, -1, 4]));
        poly(0, &[i64::MAX, 1]).checked_mul(&poly(0, &[2, 1]));
        poly(-2, &[1, 0, -3, 5]).shifted(5);
        poly(-2, &[1, 0, -3, 5]).shifted(i32::MAX);
        poly(-2, &[1, 0, -3, 5]).evaluate(3);
        poly(-2, &[1, 0, -3, 5]).evaluate(-2);
        poly(-2, &[1, 0, -3, 5]).evaluate(0);
        poly(0, &[1, 1, 1]).evaluate(i64::MAX);
        Poly2::zero();
        Poly2::one();
        with_terms(&[(3, 1, 2), (-5, -1, 0), (2, 1, 2)]);
        with_terms(&[(1, 32, 0)]);
        with_terms(&[(1, 0, -13)]);
        with_terms(&[(i64::MAX, 0, 0), (1, 0, 0)]);
        two_terms().coefficient(1, 2);
        two_terms().coefficient(7, 7);
        two_terms().is_zero();
        Poly2::zero().is_zero();
        two_terms().v_range();
        two_terms().z_range();
        Poly2::zero().v_range();
        two_terms().checked_add(&with_terms(&[(-3, 1, 2), (4, 0, 0)]).unwrap());
    }
    .to_vec()
}

fn two_terms() -> Poly2 {
    with_terms(&[(3, 1, 2), (-5, -1, 0)]).unwrap()
}

/// A `Poly2` made of the given terms `(coefficient, v exponent, z exponent)`, or the error.
fn with_terms(terms: &[(i64, i32, i32)]) -> Result<Poly2, Error> {
    let mut p = Poly2::zero();
    for &(c, v, z) in terms {
        p.add_term(c, v, z)?;
    }
    Ok(p)
}

fn calls() -> String {
    let mut out = String::new();
    for (call, result) in [
        diagram_calls(),
        invariant_calls(),
        braid_calls(),
        pd_calls(),
        poly_calls(),
    ]
    .concat()
    {
        let call: Vec<&str> = call.split_whitespace().collect();
        out += &(call.join(" ") + "\t" + &result + "\n");
    }
    out
}

#[test]
fn the_plain_calls_and_their_bits_are_unchanged() {
    let path = concat!(env!("CARGO_MANIFEST_DIR"), "/tests/data/plain_api.tsv");
    if std::env::var_os("WRITE_PINS").is_some() {
        std::fs::write(path, calls()).unwrap();
    }
    let changed = changes(&std::fs::read_to_string(path).unwrap(), &calls());
    assert!(changed.is_empty(), "{}", changed.join("\n"));
}

#[test]
fn a_changed_or_absent_call_is_named() {
    assert_eq!(changes("f(1)\t2\n", "f(1)\t2\ng(1)\t3\n"), [""; 0]);
    for new in ["f(1)\t3\n", ""] {
        assert!(changes("f(1)\t2\n", new)[0].starts_with("f(1): was 2"));
    }
}

// not here: error_kind: a function of the C interface only; it reads an error code and has no Rust form
// not here: error_kind_name: a function of the C interface only; it gives a text
// not here: error_detail: a function of the C interface only; it gives a text
// not here: version: a function of the C interface only; it gives a text, and `VERSION` is a constant
