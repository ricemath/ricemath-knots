//! Edge inputs: 0, -1, the smallest and the largest value of each integer type in each argument of each
//! plain function, empty lists and lists of a wrong length. The result is an error or a value, never a
//! panic. The message names the function. The inputs are whole numbers, so no NaN can occur.

use core::fmt::Debug;
use core::panic::AssertUnwindSafe;
use ricemath_knots::*;
use std::panic::catch_unwind;

/// The special values; each argument takes them through the clamp of its own type.
const SPECIAL: [i128; 11] = [
    0,
    1,
    -1,
    2,
    127,
    128,
    255,
    i32::MIN as i128,
    i32::MAX as i128,
    i64::MIN as i128,
    i64::MAX as i128,
];

fn u8c(x: i128) -> u8 {
    u8::try_from(x.clamp(0, 255)).unwrap()
}
fn i8c(x: i128) -> i8 {
    i8::try_from(x.clamp(-128, 127)).unwrap()
}
fn small(x: i128) -> usize {
    // A size for strands and indices: the large values stay large (above any limit).
    usize::try_from(x.clamp(0, i128::from(u32::MAX))).unwrap()
}
fn i32c(x: i128) -> i32 {
    i32::try_from(x.clamp(i128::from(i32::MIN), i128::from(i32::MAX))).unwrap()
}
fn i64c(x: i128) -> i64 {
    i64::try_from(x).unwrap()
}
/// A prime or modulus argument: the very large values are cut, so that a valid call stays fast.
fn modulus(x: i128) -> u32 {
    u32::try_from(x.clamp(0, 1000)).unwrap()
}

/// Runs the call; a panic gives the name of the function.
fn run<R, E>(name: &str, a: &[i128], call: impl FnOnce() -> Result<R, E>) {
    let result = catch_unwind(AssertUnwindSafe(call));
    result
        .unwrap_or_else(|_| panic!("panic in {name}{a:?}"))
        .ok();
}

/// Puts each special value in each argument, alone and in two arguments at the same time.
fn sweep<const N: usize, R, E: Debug>(
    name: &str,
    good: [i128; N],
    call: impl Fn([i128; N]) -> Result<R, E>,
) {
    assert!(call(good).is_ok(), "{name}: the good input fails");
    for i in 0..N {
        for j in i..N {
            for x in SPECIAL {
                for y in SPECIAL {
                    let mut a = good;
                    a[j] = y;
                    a[i] = x;
                    run(name, &a, || call(a));
                }
            }
        }
    }
}

macro_rules! sweeps {
    ($($name:ident($($a:ident = $good:expr),+) => $call:expr;)+) => {
        $(sweep(stringify!($name), [$($good),+], |[$($a),+]| $call);)+
    };
}

fn trefoil() -> PdCode {
    PdCode::new(&[[4, 2, 5, 1], [2, 6, 3, 5], [6, 4, 1, 3]]).unwrap()
}

fn hopf() -> PdCode {
    PdCode::new(&[[3, 2, 4, 1], [2, 3, 1, 4]]).unwrap()
}

fn words(n: i128, a: i128, b: i128, c: i128) -> Result<BraidWord, Error> {
    BraidWord::new(small(n), &[i8c(a), i8c(b), i8c(c)])
}

fn poly(low: i128, a: i128, b: i128) -> Result<LaurentPoly, Error> {
    LaurentPoly::from_coefficients(i32c(low), &[i64c(a), i64c(b)])
}

#[test]
fn pd_and_braid_constructors() {
    sweeps! {
        PdCode_new(a = 4, b = 2, c = 5, d = 1, e = 2, f = 6, g = 3, h = 5, i = 6, j = 4, k = 1, l = 3) => {
            let t = |x, y, z, w| [u8c(x), u8c(y), u8c(z), u8c(w)];
            PdCode::new(&[t(a, b, c, d), t(e, f, g, h), t(i, j, k, l)])
        };
        from_oriented(a = 4, b = 5, c = 1, d = 2, e = 6, f = 1, g = 3, h = 4) => {
            let r = |p, q, s, t, pos| Roles { under_in: u8c(p), under_out: u8c(q), over_in: u8c(s), over_out: u8c(t), positive: pos };
            PdCode::from_oriented(&[r(a, b, c, d, true), r(e, f, g, h, true), r(2, 3, 5, 6, true)])
        };
        BraidWord_new(n = 2, a = 1, b = 1, c = 1) => words(n, a, b, c);
        inverse(n = 2, a = 1, b = 1, c = 1) => words(n, a, b, c).map(|w| w.inverse());
        strands(n = 2, a = 1, b = 1, c = 1) => words(n, a, b, c).map(|w| (w.strands(), w.letters().to_vec(), w.len(), w.is_empty()));
        Roles_tuple(a = 1, b = 2, c = 3, d = 4) => {
            let r = Roles { under_in: u8c(a), under_out: u8c(b), over_in: u8c(c), over_out: u8c(d), positive: true };
            Ok::<_, Error>((r.tuple(), r.switched().tuple()))
        };
    }
}

#[test]
fn pd_methods_take_edges_and_crossings() {
    sweeps! {
        component_of(e = 1) => Ok::<_, Error>(trefoil().component_of(u8c(e)));
        next_edge(e = 1) => Ok::<_, Error>(hopf().next_edge(u8c(e)));
        roles(c = 0) => Ok::<_, Error>(trefoil().roles(small(c)));
        sign(c = 0) => Ok::<_, Error>(trefoil().sign(small(c)));
        switched(c = 0) => trefoil().switched(small(c));
        smoothed(c = 0) => trefoil().smoothed(small(c));
        linking_number(i = 0, j = 1) => linking_number(&hopf(), small(i), small(j));
        fox_coloring_count(p = 3) => fox_coloring_count(&trefoil(), modulus(p));
        fox_coloring_count_mod(n = 3) => fox_coloring_count_mod(&trefoil(), modulus(n));
        is_fox_colorable(n = 3) => is_fox_colorable(&trefoil(), modulus(n));
    }
}

#[test]
fn the_functions_of_a_diagram_take_the_braid_closure_of_each_edge_word() {
    sweeps! {
        braid_closure(n = 2, a = 1, b = 1, c = 1) => words(n, a, b, c).and_then(|w| braid_closure(&w));
        exponent_sum(n = 2, a = 1, b = 1, c = 1) => words(n, a, b, c).map(|w| exponent_sum(&w));
        handle_reduce(n = 2, a = 1, b = 1, c = 1) => words(n, a, b, c).and_then(|w| handle_reduce(&w));
        is_trivial_braid(n = 2, a = 1, b = 1, c = 1) => words(n, a, b, c).and_then(|w| is_trivial_braid(&w));
        braids_equal(n = 2, a = 1, b = 1, c = 1) => words(n, a, b, c).and_then(|w| braids_equal(&w, &w.inverse()));
        sigma_compare(n = 2, a = 1, b = 1, c = 1) => words(n, a, b, c).and_then(|w| sigma_compare(&w, &w.inverse()));
        burau_matrix(n = 2, a = 1, b = 1, c = 1) => words(n, a, b, c).and_then(|w| {
            let mut out = vec![LaurentPoly::zero(); 9];
            burau_matrix(&w, &mut out).map(|k| (k, out))
        });
        closure_functions(n = 2, a = 1, b = 1, c = 1) => words(n, a, b, c).and_then(|w| {
            let pd = braid_closure(&w)?;
            Ok::<_, Error>((
                component_count(&pd), writhe(&pd), mirror(&pd), seifert_circle_count(&pd),
                is_alternating(&pd), kink_count(&pd), is_tricolorable(&pd),
                all_a_state_circles(&pd), all_b_state_circles(&pd),
                is_plus_adequate(&pd), is_minus_adequate(&pd),
            ))
        });
        remove_kinks(n = 2, a = 1, b = 1, c = 1) => words(n, a, b, c).and_then(|w| remove_kinks(&braid_closure(&w)?));
        kauffman_bracket(n = 2, a = 1, b = 1, c = 1) => words(n, a, b, c).and_then(|w| kauffman_bracket(&braid_closure(&w)?));
        jones_polynomial(n = 2, a = 1, b = 1, c = 1) => words(n, a, b, c).and_then(|w| jones_polynomial(&braid_closure(&w)?));
        alexander_polynomial(n = 2, a = 1, b = 1, c = 1) => words(n, a, b, c).and_then(|w| alexander_polynomial(&braid_closure(&w)?));
        conway_polynomial(n = 2, a = 1, b = 1, c = 1) => words(n, a, b, c).and_then(|w| conway_polynomial(&braid_closure(&w)?));
        knot_determinant(n = 2, a = 1, b = 1, c = 1) => words(n, a, b, c).and_then(|w| knot_determinant(&braid_closure(&w)?));
        arf_invariant(n = 2, a = 1, b = 1, c = 1) => words(n, a, b, c).and_then(|w| arf_invariant(&braid_closure(&w)?));
        homfly_polynomial(n = 2, a = 1, b = 1, c = 1) => words(n, a, b, c).and_then(|w| homfly_polynomial(&braid_closure(&w)?));
        braid_index_lower_bound(n = 2, a = 1, b = 1, c = 1) => words(n, a, b, c).and_then(|w| braid_index_lower_bound(&braid_closure(&w)?));
    }
}

#[test]
fn polynomial_methods_take_exponents_and_coefficients() {
    sweeps! {
        from_coefficients(low = 0, a = 1, b = 1) => poly(low, a, b);
        monomial(c = 1, e = 2) => Ok::<_, Error>(LaurentPoly::monomial(i64c(c), i32c(e)));
        coefficient(low = -1, a = 1, b = 2, e = 0) => poly(low, a, b).map(|p| (p.coefficient(i32c(e)), p.low_exponent(), p.high_exponent(), p.coefficients().to_vec(), p.is_zero()));
        checked_add(low = 0, a = 1, b = 2, e = 1) => poly(low, a, b).and_then(|p| p.checked_add(&poly(e, a, b)?));
        checked_sub(low = 0, a = 1, b = 2, e = 1) => poly(low, a, b).and_then(|p| p.checked_sub(&poly(e, b, a)?));
        checked_scale(low = 0, a = 1, b = 2, c = 3) => poly(low, a, b).and_then(|p| p.checked_scale(i64c(c)));
        checked_mul(low = 0, a = 1, b = 2, e = 1) => poly(low, a, b).and_then(|p| p.checked_mul(&poly(e, b, a)?));
        shifted(low = 0, a = 1, b = 2, k = 3) => poly(low, a, b).and_then(|p| p.shifted(i32c(k)));
        evaluate(low = 0, a = 1, b = 2, t = 3) => poly(low, a, b).and_then(|p| p.evaluate(i64c(t)));
        add_term(c = 1, v = 2, z = 3) => {
            let mut p = Poly2::zero();
            p.add_term(i64c(c), i32c(v), i32c(z))?;
            p.add_term(i64c(c), i32c(v), i32c(z))?;
            Ok::<_, Error>((p.coefficient(i32c(v), i32c(z)), p.is_zero(), p.v_range(), p.z_range(), p.checked_add(&p)?))
        };
    }
}

#[test]
fn a_diagram_function_of_a_pd_code_only_does_not_panic() {
    for pd in [PdCode::unknot(), PdCode::default(), trefoil(), hopf()] {
        run("pd functions", &[], || {
            Ok::<_, Error>((
                component_count(&pd),
                writhe(&pd),
                mirror(&pd),
                seifert_circle_count(&pd),
                is_alternating(&pd),
                kink_count(&pd),
                is_tricolorable(&pd),
                all_a_state_circles(&pd),
                all_b_state_circles(&pd),
                is_plus_adequate(&pd),
                is_minus_adequate(&pd),
                pd.crossings().to_vec(),
                pd.crossing_count(),
                pd.edge_count(),
                pd.component_count(),
                kauffman_bracket(&pd),
                jones_polynomial(&pd),
                alexander_polynomial(&pd),
                conway_polynomial(&pd),
                knot_determinant(&pd),
                arf_invariant(&pd),
                homfly_polynomial(&pd),
                braid_index_lower_bound(&pd),
                remove_kinks(&pd),
                LaurentPoly::one(),
                Poly2::one(),
            ))
        });
    }
}

#[test]
fn empty_lists_and_lists_of_a_wrong_length_give_an_error_or_a_value() {
    let word = BraidWord::new(3, &[1, -2, 1]).unwrap();
    for len in [0_usize, 1, 2, 8, 9, 10, 100] {
        run("burau_matrix", &[len as i128], || {
            let mut out = vec![LaurentPoly::zero(); len];
            burau_matrix(&word, &mut out)
        });
    }
    for len in [0usize, 1, 2, 3, 4, 5, 64, 65, 200] {
        run("BraidWord::new", &[len as i128], || {
            BraidWord::new(3, &vec![1i8; len])
        });
        run("BraidWord::new", &[len as i128], || {
            BraidWord::new(len, &[1])
        });
        run("PdCode::new", &[len as i128], || {
            PdCode::new(&vec![[1u8, 1, 2, 2]; len])
        });
        run("PdCode::new", &[len as i128], || {
            PdCode::new(&vec![[4u8, 2, 5, 1]; len])
        });
        run("from_oriented", &[len as i128], || {
            PdCode::from_oriented(&vec![Roles::default(); len])
        });
        run("from_coefficients", &[len as i128], || {
            LaurentPoly::from_coefficients(0, &vec![1i64; len * 2])
        });
    }
    // A wrong list of letters: a letter outside the strands.
    assert!(BraidWord::new(3, &[i8::MIN]).is_err());
    assert!(BraidWord::new(3, &[i8::MAX]).is_err());
    assert!(BraidWord::new(3, &[0]).is_err());
}

// not here: error_kind: a function of the C interface only; it reads an error code and has no Rust form
// not here: error_kind_name: a function of the C interface only; it gives a text
// not here: error_detail: a function of the C interface only; it gives a text
// not here: version: a function of the C interface only; it gives a text, and `VERSION` is a constant
