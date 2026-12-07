//! Kink count and removal: exact fixtures and route P identities.
#[cfg(test)]
mod common;

use ricemath_knots::moves::{kink_count, remove_kinks};
use ricemath_knots::{PdCode, jones_polynomial};

#[test]
fn replay_kinks() {
    let table = common::Table::read_file("../data/kinks.tsv");
    assert_eq!(table.rows.len(), 46);
    for fields in &table.rows {
        let field = |name| fields[table.col(name)].as_str();
        let row = common::Row {
            pd: field("pd"),
            braid: field("braid"),
            ints: field("ints"),
        };
        let pd = row.pd().unwrap();
        let actual = if field("function") == "kink_count" {
            common::one(kink_count(&pd))
        } else {
            let (result, circles) = remove_kinks(&pd).unwrap();
            let mut values = common::pd(&result);
            values.push(i128::try_from(circles).unwrap());
            values
        };
        assert_eq!(actual, common::exact(field("o")), "case {}", field("case"));
        assert_eq!(
            actual,
            common::exact(field("x")),
            "route X {}",
            field("case")
        );
    }
}

#[test]
fn route_p_identities() {
    let table = common::Table::read_file("../data/kinks.tsv");
    for fields in &table.rows {
        if fields[table.col("function")] != "remove_kinks" {
            continue;
        }
        let case = fields[table.col("case")].as_str();
        let row = common::Row {
            pd: &fields[table.col("pd")],
            braid: "-",
            ints: "-",
        };
        let pd = row.pd().unwrap();
        let (result, circles) = remove_kinks(&pd).unwrap();
        assert_eq!(kink_count(&result), 0, "{case}");
        assert_eq!(remove_kinks(&result).unwrap(), (result, 0), "{case}");
        if case.starts_with("unknot_s") {
            assert_eq!((result, circles), (PdCode::unknot(), 0), "{case}");
        }
        if kink_count(&pd) == 0 {
            assert_eq!(result, pd, "{case}");
            assert_eq!(circles, 0, "{case}");
        }
        if pd.crossing_count() <= 15 && circles == 0 {
            assert_eq!(
                jones_polynomial(&result).unwrap(),
                jones_polynomial(&pd).unwrap(),
                "{case}"
            );
            assert_eq!(result.component_count(), pd.component_count(), "{case}");
        }
    }
}

/// A chain of `n` kinks on one circle: crossing `k` carries the through edge `2k - 1`,
/// the loop edge `2k` and the next through edge (edge 1 after the last crossing).
fn kink_chain(n: u8) -> Vec<[u8; 4]> {
    (1..=n)
        .map(|k| {
            let next = if k == n { 1 } else { 2 * k + 1 };
            [2 * k - 1, 2 * k, 2 * k, next]
        })
        .collect()
}

#[test]
fn refused_diagrams_never_reach_kink_functions() {
    // Given a code above MAX_CROSSINGS or with a label used once, when PdCode::new runs,
    // then it refuses it with InvalidInput named `crossings` (spec/kinks.yaml: "every valid PdCode").
    for bad in [kink_chain(65), vec![[1, 2, 3, 4]], vec![[0, 0, 1, 1]]] {
        match PdCode::new(&bad) {
            Err(ricemath_knots::Error::InvalidInput { name, .. }) => {
                assert_eq!(name, "crossings");
            }
            other => panic!("expected InvalidInput, got {other:?}"),
        }
    }
}

#[test]
fn remove_kinks_accepts_every_valid_size() {
    // Given valid kink chains up to MAX_CROSSINGS, when remove_kinks runs, then it is never an Err:
    // the only error source, PdCode::smoothed, is called with a crossing below the count.
    for n in [1_u8, 2, 24, 25, 63, 64] {
        let pd = PdCode::new(&kink_chain(n)).unwrap();
        assert_eq!(kink_count(&pd), usize::from(n));
        let result = remove_kinks(&pd);
        assert!(result.is_ok(), "n = {n}: {result:?}");
        let (reduced, _) = result.unwrap();
        assert_eq!(kink_count(&reduced), 0, "n = {n}");
        assert_eq!(reduced.crossing_count(), 0, "n = {n}");
    }
}

#[test]
fn smoothed_error_is_the_one_remove_kinks_passes_on() {
    // Given a crossing index at or above the count, when PdCode::smoothed runs, then it returns
    // InvalidInput named `crossing`; remove_kinks never asks for such an index.
    let pd = PdCode::new(&kink_chain(3)).unwrap();
    for x in [3_usize, 64, usize::MAX] {
        match pd.smoothed(x) {
            Err(ricemath_knots::Error::InvalidInput { name, .. }) => assert_eq!(name, "crossing"),
            other => panic!("expected InvalidInput, got {other:?}"),
        }
    }
    assert!(remove_kinks(&pd).is_ok());
}
