//! State circles and adequacy: exact independent routes and bracket degree identities.
#[cfg(test)]
mod common;

use ricemath_knots::bracket::{
    all_a_state_circles, all_b_state_circles, is_minus_adequate, is_plus_adequate,
};
use ricemath_knots::{kauffman_bracket, mirror};

#[test]
fn replay_adequacy() {
    let table = common::Table::read_file("../data/adequacy.tsv");
    assert_eq!(table.rows.len(), 68);
    for fields in &table.rows {
        let field = |name| fields[table.col(name)].as_str();
        let pd = common::Row {
            pd: field("pd"),
            braid: "-",
            ints: "-",
        }
        .pd()
        .unwrap();
        let actual = match field("function") {
            "all_a_state_circles" => common::one(all_a_state_circles(&pd)),
            "all_b_state_circles" => common::one(all_b_state_circles(&pd)),
            "is_plus_adequate" => common::flag(is_plus_adequate(&pd)),
            "is_minus_adequate" => common::flag(is_minus_adequate(&pd)),
            other => panic!("unexpected function {other}"),
        };
        assert_eq!(
            actual,
            common::exact(field("o")),
            "{} {}",
            field("function"),
            field("case")
        );
        assert_eq!(actual, common::exact(field("x")));
    }
}

#[test]
fn bracket_degrees_and_mirror() {
    let table = common::Table::read_file("../data/adequacy.tsv");
    for fields in &table.rows {
        let field = |name| fields[table.col(name)].as_str();
        if field("function") != "all_a_state_circles" {
            continue;
        }
        let pd = common::Row {
            pd: field("pd"),
            braid: "-",
            ints: "-",
        }
        .pd()
        .unwrap();
        let (sa, sb) = (all_a_state_circles(&pd), all_b_state_circles(&pd));
        let image = mirror(&pd);
        assert_eq!(all_a_state_circles(&image), sb);
        assert_eq!(all_b_state_circles(&image), sa);
        assert_eq!(is_plus_adequate(&image), is_minus_adequate(&pd));
        assert_eq!(is_minus_adequate(&image), is_plus_adequate(&pd));
        if field("case").starts_with("t2_") {
            assert!(is_plus_adequate(&pd) && is_minus_adequate(&pd));
        }
        if pd.crossing_count() > 15 {
            continue;
        }
        let n = i32::try_from(pd.crossing_count()).unwrap();
        let top = n + 2 * i32::try_from(sa).unwrap() - 2;
        let bottom = -n - 2 * i32::try_from(sb).unwrap() + 2;
        let bracket = kauffman_bracket(&pd).unwrap();
        assert!(bracket.high_exponent().unwrap() <= top);
        assert!(bracket.low_exponent().unwrap() >= bottom);
        if is_plus_adequate(&pd) {
            assert_eq!(bracket.high_exponent(), Some(top));
            assert_eq!(bracket.coefficient(top), if sa % 2 == 1 { 1 } else { -1 });
        }
        if is_minus_adequate(&pd) {
            assert_eq!(bracket.low_exponent(), Some(bottom));
            assert_eq!(
                bracket.coefficient(bottom),
                if sb % 2 == 1 { 1 } else { -1 }
            );
        }
    }
}
