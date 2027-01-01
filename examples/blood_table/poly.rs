//! Rust values for the first eleven public Laurent polynomial functions.
use super::{error_fields, line, list, opt};
use ricemath_knots::{Error, LaurentPoly};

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
