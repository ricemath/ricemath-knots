//! Composite Fox colourings: independent exact fixtures and route P identities.
#[cfg(test)]
mod common;

use ricemath_knots::colorings::{fox_coloring_count, fox_coloring_count_mod, is_fox_colorable};
use ricemath_knots::{Error, PdCode, knot_determinant};

#[test]
fn replay_coloring_mod() {
    let table = common::Table::read_file("../data/coloring_mod.tsv");
    assert_eq!(table.rows.len(), 274);
    for fields in &table.rows {
        let field = |name| fields[table.col(name)].as_str();
        let row = common::Row {
            pd: field("pd"),
            braid: field("braid"),
            ints: field("ints"),
        };
        let pd = row.pd().unwrap();
        let n = u32::try_from(row.ints()[0]).unwrap();
        let actual = if field("function") == "fox_coloring_count_mod" {
            fox_coloring_count_mod(&pd, n)
        } else {
            is_fox_colorable(&pd, n).map(u128::from)
        };
        match field("error") {
            "-" => {
                let actual = i128::try_from(actual.unwrap()).unwrap();
                assert_eq!(
                    vec![actual],
                    common::exact(field("o")),
                    "{} n={n}",
                    field("case")
                );
                assert_eq!(vec![actual], common::exact(field("x")));
            }
            "NoValue" => assert!(matches!(actual, Err(Error::NoValue { .. }))),
            "InvalidInput:n" => {
                assert!(matches!(actual, Err(Error::InvalidInput { name: "n", .. })));
            }
            other => panic!("unexpected error {other}"),
        }
    }
}

#[test]
fn route_p_identities() {
    let table = common::Table::read_file("../data/coloring_mod.tsv");
    for fields in &table.rows {
        if fields[table.col("error")] != "-"
            || fields[table.col("ints")] != "2"
            || fields[table.col("function")] != "fox_coloring_count_mod"
        {
            continue;
        }
        let row = common::Row {
            pd: &fields[table.col("pd")],
            braid: "-",
            ints: "-",
        };
        let pd = row.pd().unwrap();
        for p in [2, 3, 5, 7, 65521] {
            assert_eq!(fox_coloring_count_mod(&pd, p), fox_coloring_count(&pd, p));
        }
        for n in [4, 6, 8, 9, 12, 15, 25, 27, 32768, 59049, 65534, 65535] {
            let count = fox_coloring_count_mod(&pd, n).unwrap();
            assert_eq!(count % u128::from(n), 0);
            assert_eq!(is_fox_colorable(&pd, n).unwrap(), count > u128::from(n));
            if let Ok(det) = knot_determinant(&pd) {
                let (mut a, mut b) = (u128::from(det), u128::from(n));
                while b != 0 {
                    (a, b) = (b, a % b);
                }
                if a == 1 {
                    assert_eq!(count, u128::from(n));
                }
            }
        }
        for (m, n) in [(3, 4), (8, 9), (25, 27), (255, 257)] {
            assert_eq!(
                fox_coloring_count_mod(&pd, m * n).unwrap(),
                fox_coloring_count_mod(&pd, m).unwrap() * fox_coloring_count_mod(&pd, n).unwrap()
            );
        }
    }
    for n in [2, 4, 27, 65535] {
        assert_eq!(
            fox_coloring_count_mod(&PdCode::unknot(), n).unwrap(),
            u128::from(n)
        );
        assert!(!is_fox_colorable(&PdCode::unknot(), n).unwrap());
    }
}
