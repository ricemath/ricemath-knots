//! Morton–Franks–Williams braid index bounds from exact HOMFLY fixtures.
#[cfg(test)]
mod common;

use ricemath_knots::Error;
use ricemath_knots::homfly::braid_index_lower_bound;
use ricemath_knots::moves::mirror;
use ricemath_knots::{BraidWord, PdCode, braid_closure, seifert_circle_count};
#[test]
fn replay_braid_index_fixtures() {
    let table = common::Table::read_file("../data/braid_index.tsv");
    for fields in &table.rows {
        let field = |name| fields[table.col(name)].as_str();
        let row = common::Row {
            pd: field("pd"),
            braid: field("braid"),
            ints: field("ints"),
        };
        let result = row
            .pd()
            .and_then(|pd| braid_index_lower_bound(&pd).map(|v| i128::try_from(v).unwrap()));
        match field("error") {
            "-" => {
                let actual = common::one(result.unwrap());
                assert_eq!(actual, common::exact(field("o")), "case {}", field("case"));
                assert_eq!(
                    actual,
                    common::exact(field("x")),
                    "route X case {}",
                    field("case")
                );
            }
            "InvalidInput:pd" => assert!(matches!(
                result,
                Err(Error::InvalidInput { name: "pd", .. })
            )),
            other => panic!("unexpected error {other}"),
        }
    }
}

#[test]
fn route_p_bounds_and_mirror() {
    let table = common::Table::read_file("../data/braid_index.tsv");
    for fields in &table.rows {
        if fields[table.col("error")] != "-" {
            continue;
        }
        let row = common::Row {
            pd: &fields[table.col("pd")],
            braid: &fields[table.col("braid")],
            ints: &fields[table.col("ints")],
        };
        let pd = row.pd().unwrap();
        let bound = braid_index_lower_bound(&pd).unwrap();
        assert!(
            bound <= seifert_circle_count(&pd),
            "case {}",
            fields[table.col("case")]
        );
        assert_eq!(
            bound,
            braid_index_lower_bound(&mirror(&pd)).unwrap(),
            "mirror {}",
            fields[table.col("case")]
        );
        if fields[table.col("case")].starts_with("t2_") {
            assert_eq!(bound, 2, "case {}", fields[table.col("case")]);
        }
    }
    assert_eq!(braid_index_lower_bound(&PdCode::unknot()), Ok(1));
    let t3_4 = braid_closure(&BraidWord::new(3, &[1, 2, 1, 2, 1, 2, 1, 2]).unwrap()).unwrap();
    assert_eq!(braid_index_lower_bound(&t3_4), Ok(3));
}
