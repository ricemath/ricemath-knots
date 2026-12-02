//! Exact Arf fixtures and Levine and knot identity checks.
#[cfg(test)]
mod common;

use ricemath_knots::alexander::arf_invariant;
use ricemath_knots::braids::braid_closure;
use ricemath_knots::{BraidWord, Error, PdCode};
use std::fs;
use std::path::PathBuf;

fn rows() -> Vec<Vec<String>> {
    let path: PathBuf = [env!("CARGO_MANIFEST_DIR"), "tests", "data", "arf.tsv"]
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
        .map(|crossing| {
            let values: Vec<u8> = crossing
                .split(',')
                .map(|value| value.parse().unwrap())
                .collect();
            <[u8; 4]>::try_from(values).unwrap()
        })
        .collect()
}

fn mirror(pd: &PdCode) -> PdCode {
    (0..pd.crossing_count()).fold(pd.clone(), |image, crossing| {
        image.switched(crossing).unwrap()
    })
}

fn knot(strands: usize, letters: &[i8]) -> PdCode {
    braid_closure(&BraidWord::new(strands, letters).unwrap()).unwrap()
}

#[test]
fn replay_arf_fixtures() {
    let values = rows();
    assert_eq!(values.first().map(Vec::len), Some(8));
    for fields in values.iter().skip(2) {
        let case = &fields[1];
        let pd = PdCode::new(&pd_field(&fields[2]));
        let expected_error = &fields[5];
        let result = pd.and_then(|diagram| arf_invariant(&diagram).map(i128::from));
        if expected_error == "-" {
            let expected = common::exact(&fields[6]);
            let actual = result.map(common::one);
            assert_eq!(actual.unwrap(), expected, "case {case}");
            assert_eq!(expected, common::exact(&fields[7]), "route X case {case}");
        } else {
            assert!(
                matches!(result, Err(Error::InvalidInput { name: "pd", .. })),
                "case {case}"
            );
        }
    }
}

#[test]
fn arf_identities() {
    let unknot = PdCode::unknot();
    let trefoil = knot(2, &[1, 1, 1]);
    let figure_eight = knot(3, &[1, -2, 1, -2]);
    assert_eq!(arf_invariant(&unknot).unwrap(), 0);
    assert_eq!(arf_invariant(&trefoil).unwrap(), 1);
    assert_eq!(arf_invariant(&figure_eight).unwrap(), 1);
    for pd in [unknot, trefoil, figure_eight, knot(2, &[1, 1, 1, 1, 1])] {
        assert_eq!(
            arf_invariant(&mirror(&pd)).unwrap(),
            arf_invariant(&pd).unwrap()
        );
        assert_eq!(
            arf_invariant(&pd).unwrap(),
            u8::from(matches!(
                ricemath_knots::alexander::knot_determinant(&pd).unwrap() % 8,
                3 | 5
            ))
        );
    }
    let connected_trefoil = knot(3, &[1, 1, 1, 2, 2, 2]);
    assert_eq!(arf_invariant(&connected_trefoil).unwrap(), 0);
}
