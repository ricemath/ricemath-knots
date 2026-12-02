//! Morton–Franks–Williams braid index bounds from exact HOMFLY fixtures.
#[cfg(test)]
mod common;

use ricemath_knots::Error;
use ricemath_knots::homfly::braid_index_lower_bound;
use ricemath_knots::moves::mirror;
use ricemath_knots::{BraidWord, PdCode, braid_closure, seifert_circle_count};
use std::fs;
use std::path::PathBuf;

fn rows() -> Vec<Vec<String>> {
    let path: PathBuf = [
        env!("CARGO_MANIFEST_DIR"),
        "tests",
        "data",
        "braid_index.tsv",
    ]
    .iter()
    .collect();
    fs::read_to_string(&path)
        .unwrap_or_else(|error| panic!("{}: {error}", path.display()))
        .lines()
        .filter(|line| !line.starts_with('#'))
        .map(|line| line.split('\t').map(str::to_string).collect())
        .collect()
}

fn pd_field(field: &str) -> Vec<[u8; 4]> {
    if field == "-" {
        return Vec::new();
    }
    field
        .split(';')
        .map(|c| {
            let values: Vec<u8> = c.split(',').map(|v| v.parse().unwrap()).collect();
            <[u8; 4]>::try_from(values).unwrap()
        })
        .collect()
}

#[test]
fn replay_braid_index_fixtures() {
    for fields in rows() {
        let case = &fields[1];
        let result = PdCode::new(&pd_field(&fields[2]))
            .and_then(|pd| braid_index_lower_bound(&pd).map(|v| i128::try_from(v).unwrap()));
        if fields[5] == "-" {
            let actual = common::one(result.unwrap());
            assert_eq!(actual, common::exact(&fields[6]), "case {case}");
            assert_eq!(actual, common::exact(&fields[7]), "route X case {case}");
        } else {
            assert!(
                matches!(result, Err(Error::InvalidInput { name: "pd", .. })),
                "case {case}"
            );
        }
    }
}

#[test]
fn route_p_bounds_and_mirror() {
    let values = rows();
    for fields in values.iter().filter(|row| row[5] == "-") {
        let pd = PdCode::new(&pd_field(&fields[2])).unwrap();
        let bound = braid_index_lower_bound(&pd).unwrap();
        assert!(bound <= seifert_circle_count(&pd), "case {}", fields[1]);
        assert_eq!(
            bound,
            braid_index_lower_bound(&mirror(&pd)).unwrap(),
            "mirror {}",
            fields[1]
        );
        if fields[1].starts_with("t2_") {
            assert_eq!(bound, 2, "case {}", fields[1]);
        }
    }
    assert_eq!(braid_index_lower_bound(&PdCode::unknot()), Ok(1));
    let t3_4 = braid_closure(&BraidWord::new(3, &[1, 2, 1, 2, 1, 2, 1, 2]).unwrap()).unwrap();
    assert_eq!(braid_index_lower_bound(&t3_4), Ok(3));
}
