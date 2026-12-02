//! Kink count and removal: exact fixtures and route P identities.
#[cfg(test)]
mod common;

use ricemath_knots::moves::{kink_count, remove_kinks};
use ricemath_knots::{PdCode, jones_polynomial};

#[test]
fn replay_kinks() {
    let table = common::Table::read_file("../data/kinks.tsv");
    assert_eq!(table.rows.len(), 44);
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
