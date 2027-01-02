//! Rust values for the public functions of src/bracket.rs.
//! The PD inputs are copied mechanically from the bracket lines of exact.tsv; results come from Rust.
//! A polynomial is `0` (zero) or `len,low,coefficients...`.
use super::{code, error_fields, line, list};
use ricemath_knots::{
    BraidWord, Error, LaurentPoly, PdCode, all_a_state_circles, all_b_state_circles, braid_closure,
    is_minus_adequate, is_plus_adequate, jones_polynomial, kauffman_bracket,
};

// Case, crossings: fixture inputs only.
const FIXTURE_INPUTS: &[(&str, &[[u8; 4]])] = &[
    ("unknot", &[]),
    ("kink_1122", &[[1, 1, 2, 2]]),
    ("kink_1221", &[[1, 2, 2, 1]]),
    ("t2_3", &[[4, 2, 5, 1], [2, 6, 3, 5], [6, 4, 1, 3]]),
    ("t2_m3", &[[1, 4, 2, 5], [5, 2, 6, 3], [3, 6, 4, 1]]),
    ("t2_2", &[[3, 2, 4, 1], [2, 3, 1, 4]]),
    (
        "alt2",
        &[[4, 2, 5, 1], [2, 7, 3, 8], [8, 6, 1, 5], [6, 3, 7, 4]],
    ),
    (
        "chain3",
        &[[3, 2, 4, 1], [2, 5, 1, 4], [7, 6, 8, 5], [6, 7, 3, 8]],
    ),
    (
        "stab_t23",
        &[[6, 2, 7, 1], [2, 8, 3, 7], [8, 4, 1, 3], [5, 5, 6, 4]],
    ),
];

fn poly_fields(r: &Result<LaurentPoly, Error>) -> String {
    match r {
        Ok(p) => match p.low_exponent() {
            None => "Ok\t0".to_owned(),
            Some(low) => format!(
                "Ok\t{},{low},{}",
                p.coefficients().len(),
                list(p.coefficients().iter())
            ),
        },
        Err(e) => error_fields(e),
    }
}

fn record(o: &mut String, case: &str, pd: &PdCode) {
    let input = code(pd.crossings());
    line(
        o,
        "kauffman_bracket",
        case,
        &input,
        &poly_fields(&kauffman_bracket(pd)),
    );
    line(
        o,
        "jones_polynomial",
        case,
        &input,
        &poly_fields(&jones_polynomial(pd)),
    );
    line(
        o,
        "all_a_state_circles",
        case,
        &input,
        &all_a_state_circles(pd).to_string(),
    );
    line(
        o,
        "all_b_state_circles",
        case,
        &input,
        &all_b_state_circles(pd).to_string(),
    );
    line(
        o,
        "is_plus_adequate",
        case,
        &input,
        &u8::from(is_plus_adequate(pd)).to_string(),
    );
    line(
        o,
        "is_minus_adequate",
        case,
        &input,
        &u8::from(is_minus_adequate(pd)).to_string(),
    );
}

pub(super) fn cases(o: &mut String) -> Result<(), Error> {
    for (case, crossings) in FIXTURE_INPUTS {
        record(o, case, &PdCode::new(crossings)?);
    }
    // Edge values: one over the limit of 24 crossings, the limit itself, and a link (hopf).
    record(
        o,
        "too_many",
        &braid_closure(&BraidWord::new(2, &[1; 25])?)?,
    );
    record(
        o,
        "limit_two_strand",
        &braid_closure(&BraidWord::new(2, &[-1; 24])?)?,
    );
    record(o, "hopf", &braid_closure(&BraidWord::new(2, &[1; 2])?)?);
    Ok(())
}
