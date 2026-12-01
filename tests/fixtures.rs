//! Checks of the fixture file itself: it holds every function of the plan, value rows and
//! error rows have the right fields, every PD field of a value row passes `PdCode::new`, and the
//! hard cases of `PLAN.md` have rows.

#[cfg(test)]
mod common;

use common::{Row, Table, exact};

const FUNCTIONS: [&str; 20] = [
    "alexander_polynomial",
    "braid_closure",
    "braids_equal",
    "component_count",
    "conway_polynomial",
    "exponent_sum",
    "fox_coloring_count",
    "handle_reduce",
    "homfly_polynomial",
    "is_alternating",
    "is_tricolorable",
    "is_trivial_braid",
    "jones_polynomial",
    "kauffman_bracket",
    "knot_determinant",
    "linking_number",
    "mirror",
    "seifert_circle_count",
    "sigma_compare",
    "writhe",
];

#[test]
fn the_file_holds_the_plan() {
    let t = Table::read_file("exact.tsv");
    let c = t.col("function");
    let mut v: Vec<String> = t.rows.iter().map(|r| r[c].clone()).collect();
    v.sort();
    v.dedup();
    assert_eq!(v, FUNCTIONS);
}

#[test]
fn value_rows_have_values_and_error_rows_have_none() {
    let t = Table::read_file("exact.tsv");
    let (e, o, x) = (t.col("error"), t.col("o"), t.col("x"));
    for r in &t.rows {
        if r[e] == "-" {
            assert!(!exact(&r[o]).is_empty(), "{r:?}");
            assert!(r[x] == "-" || r[x] == r[o], "{r:?}");
        } else {
            assert!(r[o] == "-" && r[x] == "-", "{r:?}");
            assert!(
                r[e] == "NoValue" || r[e].starts_with("InvalidInput:"),
                "{r:?}"
            );
        }
    }
}

/// Every PD field of a value row is a valid code; every row with the error
/// `InvalidInput:crossings` has a code that `PdCode::new` refuses.
#[test]
fn pd_fields_follow_the_rules() {
    let t = Table::read_file("exact.tsv");
    let (p, b, i, e) = (t.col("pd"), t.col("braid"), t.col("ints"), t.col("error"));
    for r in t.rows.iter().filter(|r| r[p] != "-") {
        let row = Row {
            pd: &r[p],
            braid: &r[b],
            ints: &r[i],
        };
        let refused = r[e] == "InvalidInput:crossings";
        assert_eq!(row.pd().is_err(), refused, "{r:?}");
    }
}

/// True when `function` has a row of `case` with the error field `error`.
fn has(t: &Table, function: &str, case: &str, error: &str) -> bool {
    let (f, c, e) = (t.col("function"), t.col("case"), t.col("error"));
    t.rows
        .iter()
        .any(|r| r[f] == function && r[c] == case && r[e] == error)
}

/// The hard cases of `PLAN.md` have rows.
#[test]
fn the_hard_cases_have_rows() {
    let t = Table::read_file("exact.tsv");
    let braid_fns = [
        "braid_closure",
        "exponent_sum",
        "handle_reduce",
        "is_trivial_braid",
        "braids_equal",
        "sigma_compare",
    ];
    for f in FUNCTIONS.iter().filter(|f| !braid_fns.contains(f)) {
        for case in [
            "over64",
            "nonplanar",
            "ambiguous",
            "labels",
            "range",
            "thrice",
        ] {
            assert!(has(&t, f, case, "InvalidInput:crossings"), "{f} {case}");
        }
        if *f != "linking_number" {
            assert!(has(&t, f, "unknot", "-"), "{f}");
            assert!(has(&t, f, "kink_1122", "-"), "{f}");
        }
    }
    assert!(has(&t, "component_count", "max64", "-"));
    assert!(has(&t, "kauffman_bracket", "t2_25", "InvalidInput:pd"));
    assert!(has(&t, "alexander_polynomial", "t2_21", "InvalidInput:pd"));
    assert!(has(&t, "alexander_polynomial", "t2_2", "InvalidInput:pd"));
    assert!(has(&t, "homfly_polynomial", "t2_21", "InvalidInput:pd"));
    assert!(has(&t, "fox_coloring_count", "hopf9_big_p", "NoValue"));
    assert!(has(&t, "fox_coloring_count", "p4", "InvalidInput:p"));
    assert!(has(&t, "fox_coloring_count", "p65537", "InvalidInput:p"));
    assert!(has(&t, "handle_reduce", "long_result", "NoValue"));
    assert!(has(&t, "braid_closure", "len64_s16", "-"));
    assert!(has(&t, "braid_closure", "long", "InvalidInput:letters"));
    assert!(has(&t, "braid_closure", "untouched", "InvalidInput:b"));
}
