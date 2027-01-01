//! Rust values for the public functions of src/homfly.rs.
//! The PD inputs are copied mechanically from the homfly lines of exact.tsv; results come from Rust.
use super::{code, error_fields, line, list};
use ricemath_knots::{
    BraidWord, Error, POLY2_V_MAX, POLY2_V_MIN, POLY2_Z_MAX, POLY2_Z_MIN, PdCode, braid_closure,
    braid_index_lower_bound, homfly_polynomial,
};

// Case, crossings: fixture inputs only.
const FIXTURE_INPUTS: &[(&str, &[[u8; 4]])] = &[
    ("unknot", &[]),
    ("kink_1122", &[[1, 1, 2, 2]]),
    ("t2_3", &[[4, 2, 5, 1], [2, 6, 3, 5], [6, 4, 1, 3]]),
    ("t2_m3", &[[1, 4, 2, 5], [5, 2, 6, 3], [3, 6, 4, 1]]),
    ("t2_2", &[[3, 2, 4, 1], [2, 3, 1, 4]]),
    (
        "t2_5",
        &[
            [6, 2, 7, 1],
            [2, 8, 3, 7],
            [8, 4, 9, 3],
            [4, 10, 5, 9],
            [10, 6, 1, 5],
        ],
    ),
    (
        "alt2",
        &[[4, 2, 5, 1], [2, 7, 3, 8], [8, 6, 1, 5], [6, 3, 7, 4]],
    ),
    (
        "w6",
        &[
            [6, 2, 7, 1],
            [2, 8, 3, 7],
            [8, 4, 9, 3],
            [11, 5, 12, 4],
            [9, 12, 10, 1],
            [5, 11, 6, 10],
        ],
    ),
    (
        "split_t23_t23",
        &[
            [4, 2, 5, 1],
            [2, 6, 3, 5],
            [6, 4, 1, 3],
            [10, 8, 11, 7],
            [8, 12, 9, 11],
            [12, 10, 7, 9],
        ],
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

fn poly_fields(pd: &PdCode) -> String {
    match homfly_polynomial(pd) {
        Ok(p) => {
            let range = |r: Option<(i32, i32)>| {
                r.map_or_else(|| "None".to_owned(), |(a, b)| format!("Some\t{a}\t{b}"))
            };
            let mut terms: Vec<i64> = Vec::new();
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
        Err(e) => error_fields(&e),
    }
}

fn index_fields(pd: &PdCode) -> String {
    match braid_index_lower_bound(pd) {
        Ok(n) => format!("Ok\t{n}"),
        Err(e) => error_fields(&e),
    }
}

fn record(o: &mut String, case: &str, pd: &PdCode) {
    let input = code(pd.crossings());
    line(o, "homfly_polynomial", case, &input, &poly_fields(pd));
    line(
        o,
        "braid_index_lower_bound",
        case,
        &input,
        &index_fields(pd),
    );
}

pub(super) fn cases(o: &mut String) -> Result<(), Error> {
    for (case, crossings) in FIXTURE_INPUTS {
        record(o, case, &PdCode::new(crossings)?);
    }
    // Edge values: one over the limit of 20 crossings, and a link of two components (hopf).
    record(
        o,
        "too_many",
        &braid_closure(&BraidWord::new(2, &[1; 21])?)?,
    );
    record(o, "hopf", &braid_closure(&BraidWord::new(2, &[1; 2])?)?);
    Ok(())
}
