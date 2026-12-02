//! State circles and adequacy: exact independent routes and bracket degree identities.
#[cfg(test)]
mod common;

use ricemath_knots::bracket::{
    all_a_state_circles, all_b_state_circles, is_minus_adequate, is_plus_adequate,
};
use ricemath_knots::{kauffman_bracket, mirror};

#[test]
fn replay_adequacy_degrees_and_mirror() {
    let table = common::Table::read_file("../data/adequacy.tsv");
    assert_eq!(table.rows.len(), 68);
    for fields in &table.rows {
        let field = |name| fields[table.col(name)].as_str();
        let pd = ricemath_knots::PdCode::new(&common::crossings(field("pd"))).unwrap();
        let actual = match field("function") {
            "all_a_state_circles" => common::one(all_a_state_circles(&pd)),
            "all_b_state_circles" => common::one(all_b_state_circles(&pd)),
            "is_plus_adequate" => common::flag(is_plus_adequate(&pd)),
            "is_minus_adequate" => common::flag(is_minus_adequate(&pd)),
            other => panic!("unexpected function {other}"),
        };
        let context = format!("{} {}", field("function"), field("case"));
        assert_eq!(actual, common::exact(field("o")), "{context}");
        assert_eq!(actual, common::exact(field("x")));
        if field("function") != "all_a_state_circles" {
            continue;
        }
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
        for (_, exponent, observed, circles) in [
            (is_plus_adequate(&pd), top, bracket.high_exponent(), sa),
            (is_minus_adequate(&pd), bottom, bracket.low_exponent(), sb),
        ]
        .into_iter()
        .filter(|(adequate, ..)| *adequate)
        {
            assert_eq!(observed, Some(exponent));
            let sign = 2 * i64::try_from(circles % 2).unwrap() - 1;
            assert_eq!(bracket.coefficient(exponent), sign);
        }
    }
}
