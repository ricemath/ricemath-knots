//! Rust values for the public functions of src/poly.rs.
use super::{error_fields, line, list, opt};
use ricemath_knots::{
    Error, LaurentPoly, POLY2_V_MAX, POLY2_V_MIN, POLY2_Z_MAX, POLY2_Z_MIN, Poly2,
};

fn fields(p: &LaurentPoly) -> String {
    format!("Ok\t{}\t{}", opt(p.low_exponent()), list(p.coefficients()))
}

fn result(r: &Result<LaurentPoly, Error>) -> String {
    match r {
        Ok(p) => fields(p),
        Err(e) => error_fields(e),
    }
}

fn query(o: &mut String, case: &str, low: i32, c: &[i64], exponent: i32) -> Result<(), Error> {
    let p = LaurentPoly::from_coefficients(low, c)?;
    let input = format!("{low}\t{}", list(c));
    line(
        o,
        "LaurentPoly.is_zero",
        case,
        &input,
        &u8::from(p.is_zero()).to_string(),
    );
    line(
        o,
        "LaurentPoly.low_exponent",
        case,
        &input,
        &opt(p.low_exponent()),
    );
    line(
        o,
        "LaurentPoly.high_exponent",
        case,
        &input,
        &opt(p.high_exponent()),
    );
    line(
        o,
        "LaurentPoly.coefficients",
        case,
        &input,
        &list(p.coefficients()),
    );
    line(
        o,
        "LaurentPoly.coefficient",
        case,
        &format!("{input}\t{exponent}"),
        &p.coefficient(exponent).to_string(),
    );
    Ok(())
}

fn binary(o: &mut String, case: &str, a: (i32, &[i64]), b: (i32, &[i64])) -> Result<(), Error> {
    let p = LaurentPoly::from_coefficients(a.0, a.1)?;
    let q = LaurentPoly::from_coefficients(b.0, b.1)?;
    let input = format!("{}\t{}\t{}\t{}", a.0, list(a.1), b.0, list(b.1));
    line(
        o,
        "LaurentPoly.checked_add",
        case,
        &input,
        &result(&p.checked_add(&q)),
    );
    line(
        o,
        "LaurentPoly.checked_sub",
        case,
        &input,
        &result(&p.checked_sub(&q)),
    );
    Ok(())
}

pub(super) fn cases(o: &mut String) -> Result<(), Error> {
    for case in ["empty", "identity", "canonical"] {
        line(
            o,
            "LaurentPoly.zero",
            case,
            "-",
            &fields(&LaurentPoly::zero()),
        );
        line(
            o,
            "LaurentPoly.one",
            case,
            "-",
            &fields(&LaurentPoly::one()),
        );
    }
    for (case, c, e) in [
        ("normal", 3_i64, -2_i32),
        ("zero", 0, 9),
        ("min", i64::MIN, i32::MIN),
        ("max", i64::MAX, i32::MAX),
    ] {
        line(
            o,
            "LaurentPoly.monomial",
            case,
            &format!("{c}\t{e}"),
            &fields(&LaurentPoly::monomial(c, e)),
        );
    }
    for (case, low, c) in [
        ("normal", -1_i32, vec![1_i64, -1, 1]),
        ("empty", 0, vec![]),
        ("trim", 3, vec![0, 0, 5, 0]),
        ("zeros", i32::MAX, vec![0; 129]),
        ("capacity", 0, vec![1; 128]),
        ("too_long", 0, vec![1; 129]),
        ("high", i32::MAX, vec![1, 1]),
        ("trim_high", i32::MAX, vec![0, 1]),
        ("trim_fits", i32::MAX, vec![1, 0]),
        ("low", i32::MIN, vec![i64::MIN]),
    ] {
        line(
            o,
            "LaurentPoly.from_coefficients",
            case,
            &format!("{low}\t{}", list(&c)),
            &result(&LaurentPoly::from_coefficients(low, &c)),
        );
    }
    for (case, low, c, exponent) in [
        ("normal", -1_i32, vec![1_i64, -1, 1], 0_i32),
        ("empty", 0, vec![], i32::MIN),
        ("absent", -1, vec![1, -1, 1], 7),
        ("one", 0, vec![1], 0),
        ("trim", 3, vec![0, 0, 5, 0], 5),
        ("min", i32::MIN, vec![i64::MIN], i32::MIN),
        ("max", i32::MAX, vec![i64::MAX], i32::MAX),
        ("far", i32::MIN, vec![1], i32::MAX),
        ("capacity", 0, vec![1; 128], 127),
    ] {
        query(o, case, low, &c, exponent)?;
    }
    arithmetic_cases(o)?;
    more_cases(o)?;
    poly2_cases(o);
    Ok(())
}

fn arithmetic_cases(o: &mut String) -> Result<(), Error> {
    for (case, a, b) in [
        ("normal", (-1, &[1_i64, -1, 1][..]), (0, &[0_i64, 2][..])),
        ("cancel", (-1, &[1, -1, 1]), (-1, &[1, -1, 1])),
        ("right_zero", (-1, &[1, -1, 1]), (0, &[])),
        ("left_zero", (0, &[]), (-1, &[1, -1, 1])),
        ("overflow", (0, &[i64::MAX]), (0, &[i64::MAX])),
        ("underflow", (0, &[i64::MIN]), (0, &[-1])),
        ("negation", (0, &[i64::MIN]), (0, &[i64::MIN])),
        ("zero_negation", (0, &[]), (0, &[i64::MIN])),
        ("sub_overflow", (0, &[i64::MAX]), (0, &[-1])),
        (
            "edge_cancel",
            (i32::MAX, &[i64::MAX]),
            (i32::MAX, &[-i64::MAX]),
        ),
        ("span_128", (0, &[1]), (127, &[1])),
        ("span_129", (0, &[1]), (128, &[1])),
        ("span_201", (0, &[1]), (200, &[1])),
        ("span_257", (0, &[1]), (256, &[1])),
        ("max_gap", (0, &[1]), (i32::MAX, &[1])),
        ("min_gap", (0, &[1]), (i32::MIN, &[1])),
        ("slot_before_negation", (0, &[1]), (256, &[i64::MIN])),
        ("negation_before_span", (0, &[1]), (200, &[i64::MIN])),
    ] {
        binary(o, case, a, b)?;
    }
    Ok(())
}

type Input<'a> = (i32, &'a [i64]);

fn lp(a: Input<'_>) -> Result<LaurentPoly, Error> {
    LaurentPoly::from_coefficients(a.0, a.1)
}

fn text(a: Input<'_>) -> String {
    format!("{}\t{}", a.0, list(a.1))
}

fn more_cases(o: &mut String) -> Result<(), Error> {
    let scale: [(&str, Input<'_>, i64); 7] = [
        ("normal", (-1, &[1, -1, 1]), -3),
        ("zero_factor", (-1, &[1, -1, 1]), 0),
        ("zero_poly", (0, &[]), i64::MIN),
        ("min_negation", (0, &[i64::MIN]), -1),
        ("overflow", (0, &[1 << 62]), 2),
        ("fits", (0, &[-(1 << 62)]), 2),
        ("second_term", (5, &[1, i64::MAX]), 2),
    ];
    for (case, a, c) in scale {
        let input = format!("{}\t{c}", text(a));
        line(
            o,
            "LaurentPoly.checked_scale",
            case,
            &input,
            &result(&lp(a)?.checked_scale(c)),
        );
    }
    let mul: [(&str, Input<'_>, Input<'_>); 7] = [
        ("normal", (-1, &[1, -1, 1]), (0, &[0, 2])),
        ("square", (0, &[1, 1]), (0, &[1, 1])),
        ("zero_left", (0, &[]), (3, &[1])),
        ("zero_right", (3, &[1]), (0, &[])),
        ("span", (0, &[1; 100]), (0, &[1; 100])),
        (
            "product_overflow",
            (0, &[3_037_000_500]),
            (0, &[3_037_000_500]),
        ),
        ("exponent_high", (i32::MAX, &[1]), (1, &[1])),
    ];
    for (case, a, b) in mul {
        let input = format!("{}\t{}", text(a), text(b));
        line(
            o,
            "LaurentPoly.checked_mul",
            case,
            &input,
            &result(&lp(a)?.checked_mul(&lp(b)?)),
        );
    }
    let sum: [(&str, Input<'_>, Input<'_>); 2] = [
        ("sum_overflow", (0, &[i64::MAX, i64::MAX]), (0, &[1, 1])),
        ("cancel_product", (0, &[1, 1]), (0, &[1, -1])),
    ];
    for (case, a, b) in sum {
        let input = format!("{}\t{}", text(a), text(b));
        line(
            o,
            "LaurentPoly.checked_mul",
            case,
            &input,
            &result(&lp(a)?.checked_mul(&lp(b)?)),
        );
    }
    more_cases_tail(o)
}

fn more_cases_tail(o: &mut String) -> Result<(), Error> {
    let shift: [(&str, Input<'_>, i32); 6] = [
        ("normal", (-1, &[1, -1, 1]), 2),
        ("zero", (0, &[]), i32::MAX),
        ("high", (i32::MAX, &[1]), 1),
        ("low", (i32::MIN, &[1]), -1),
        ("to_min", (i32::MAX, &[1]), i32::MIN),
        ("gap_high", (i32::MAX - 2, &[1, 0, 1]), 0),
    ];
    for (case, a, k) in shift {
        let input = format!("{}\t{k}", text(a));
        line(
            o,
            "LaurentPoly.shifted",
            case,
            &input,
            &result(&lp(a)?.shifted(k)),
        );
    }
    let eval: [(&str, Input<'_>, i64); 13] = [
        ("normal_minus", (-1, &[1, -1, 1]), -1),
        ("normal_three", (0, &[0, 2]), 3),
        ("square_two", (0, &[1, 2, 1]), 2),
        ("negative_exponent", (-1, &[1, -1, 1]), 2),
        ("zero_poly", (0, &[]), 5),
        ("high_zero", (i32::MAX, &[1]), 0),
        ("high_one", (i32::MAX, &[1]), 1),
        ("min_coefficient", (0, &[i64::MIN]), 1),
        ("odd_power", (3, &[1]), -2),
        ("pow_min", (127, &[1]), -2),
        ("pow_overflow", (127, &[1]), 2),
        (
            "horner_overflow",
            (0, &[i64::MAX, i64::MAX, i64::MAX]),
            i64::MAX,
        ),
        ("factor_overflow", (2, &[i64::MAX]), i64::MAX),
    ];
    for (case, a, t) in eval {
        let input = format!("{}\t{t}", text(a));
        let r = match lp(a)?.evaluate(t) {
            Ok(v) => format!("Ok\t{v}"),
            Err(e) => error_fields(&e),
        };
        line(o, "LaurentPoly.evaluate", case, &input, &r);
    }
    Ok(())
}

/// Terms `c,v,z` in a list; the polynomial is built with `add_term` in order.
fn build2(terms: &[i64]) -> Result<Poly2, Error> {
    let mut p = Poly2::zero();
    for t in terms.chunks_exact(3) {
        if let [c, v, z] = *t {
            p.add_term(
                c,
                i32::try_from(v).unwrap_or(i32::MAX),
                i32::try_from(z).unwrap_or(i32::MAX),
            )?;
        }
    }
    Ok(p)
}

fn range(r: Option<(i32, i32)>) -> String {
    r.map_or_else(|| "None".to_owned(), |(a, b)| format!("Some\t{a}\t{b}"))
}

fn fields2(p: &Poly2) -> String {
    let mut terms = Vec::new();
    for v in POLY2_V_MIN..=POLY2_V_MAX {
        for z in POLY2_Z_MIN..=POLY2_Z_MAX {
            let c = p.coefficient(v, z);
            if c != 0 {
                terms.extend([c, i64::from(v), i64::from(z)]);
            }
        }
    }
    format!(
        "Ok\t{}\t{}\t{}",
        range(p.v_range()),
        range(p.z_range()),
        list(terms)
    )
}

fn result2(r: &Result<Poly2, Error>) -> String {
    match r {
        Ok(p) => fields2(p),
        Err(e) => error_fields(e),
    }
}

fn poly2_cases(o: &mut String) {
    for case in ["empty", "identity", "canonical"] {
        line(o, "Poly2.zero", case, "-", &fields2(&Poly2::zero()));
        line(o, "Poly2.one", case, "-", &fields2(&Poly2::one()));
    }
    let big = i64::MAX;
    let adds: [(&str, &[i64]); 9] = [
        ("normal", &[2, 3, -1, -1, -2, 4]),
        ("zero_coefficient", &[0, 1000, 1000]),
        ("accumulate", &[5, 1, 1, 6, 1, 1]),
        ("cancel", &[5, 1, 1, -5, 1, 1]),
        ("v_high", &[1, i64::from(POLY2_V_MAX) + 1, 0]),
        ("z_low", &[1, 0, i64::from(POLY2_Z_MIN) - 1]),
        ("z_high", &[1, 0, i64::from(POLY2_Z_MAX) + 1]),
        ("overflow", &[big, 3, -1, 1, 3, -1]),
        (
            "corners",
            &[
                5,
                i64::from(POLY2_V_MAX),
                i64::from(POLY2_Z_MAX),
                6,
                i64::from(POLY2_V_MIN),
                i64::from(POLY2_Z_MIN),
            ],
        ),
    ];
    for (case, t) in adds {
        line(o, "Poly2.add_term", case, &list(t), &result2(&build2(t)));
    }
    let pairs: [(&str, &[i64], &[i64]); 4] = [
        ("normal", &[2, 3, -1, -1, -2, 4], &[1, 0, 0]),
        ("zero_left", &[], &[1, 0, 0]),
        ("overflow", &[big, 0, 0], &[big, 0, 0]),
        ("cancel", &[big, 0, 0], &[-big, 0, 0]),
    ];
    for (case, a, b) in pairs {
        let (pa, pb) = (build2(a).unwrap_or_default(), build2(b).unwrap_or_default());
        line(
            o,
            "Poly2.checked_add",
            case,
            &format!("{}\t{}", list(a), list(b)),
            &result2(&pa.checked_add(&pb)),
        );
    }
    poly2_cases_tail(o);
}

fn poly2_cases_tail(o: &mut String) {
    let queries: [(&str, &[i64], i32, i32); 6] = [
        ("present", &[2, 3, -1], 3, -1),
        ("absent", &[2, 3, -1], 0, 0),
        ("outside_v", &[2, 3, -1], POLY2_V_MAX + 1, 0),
        ("outside_z", &[2, 3, -1], 0, POLY2_Z_MAX + 1),
        ("far", &[2, 3, -1], i32::MIN, i32::MAX),
        (
            "corner",
            &[7, i64::from(POLY2_V_MIN), i64::from(POLY2_Z_MIN)],
            POLY2_V_MIN,
            POLY2_Z_MIN,
        ),
    ];
    for (case, t, v, z) in queries {
        let p = build2(t).unwrap_or_default();
        line(
            o,
            "Poly2.coefficient",
            case,
            &format!("{}\t{v}\t{z}", list(t)),
            &p.coefficient(v, z).to_string(),
        );
    }
    let shapes: [(&str, &[i64]); 4] = [
        ("empty", &[]),
        ("normal", &[2, 3, -1, -1, -2, 4]),
        ("cancel", &[5, 1, 1, -5, 1, 1]),
        (
            "corners",
            &[
                5,
                i64::from(POLY2_V_MAX),
                i64::from(POLY2_Z_MAX),
                6,
                i64::from(POLY2_V_MIN),
                i64::from(POLY2_Z_MIN),
            ],
        ),
    ];
    for (case, t) in shapes {
        let p = build2(t).unwrap_or_default();
        line(
            o,
            "Poly2.is_zero",
            case,
            &list(t),
            &u8::from(p.is_zero()).to_string(),
        );
        line(o, "Poly2.v_range", case, &list(t), &range(p.v_range()));
        line(o, "Poly2.z_range", case, &list(t), &range(p.z_range()));
    }
}
