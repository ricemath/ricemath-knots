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

/// A chain of `n` kinks on one circle (see tests/kinks.rs).
fn kink_chain(n: u8) -> Vec<[u8; 4]> {
    (1..=n)
        .map(|k| {
            let next = if k == n { 1 } else { 2 * k + 1 };
            [2 * k - 1, 2 * k, 2 * k, next]
        })
        .collect()
}

#[test]
fn refused_diagrams_never_reach_adequacy_functions() {
    // Given a code above MAX_CROSSINGS or with a label used once, when PdCode::new runs,
    // then it refuses it with InvalidInput named `crossings`; the adequacy functions take a
    // valid PdCode only and return usize or bool (spec/adequacy.yaml: 0..=64 crossings).
    for bad in [kink_chain(65), vec![[1, 2, 3, 4]], vec![[0, 0, 1, 1]]] {
        match ricemath_knots::PdCode::new(&bad) {
            Err(ricemath_knots::Error::InvalidInput { name, .. }) => {
                assert_eq!(name, "crossings");
            }
            other => panic!("expected InvalidInput, got {other:?}"),
        }
    }
}

#[test]
fn above_bracket_limit_bracket_refuses_but_adequacy_answers() {
    // Given a diagram above MAX_BRACKET_CROSSINGS, when kauffman_bracket runs, then it returns
    // InvalidInput named `pd`; the adequacy functions still answer, consistent with the mirror.
    use ricemath_knots::MAX_BRACKET_CROSSINGS;
    let limit = u8::try_from(MAX_BRACKET_CROSSINGS).unwrap();
    for n in [limit + 1, 40, 64] {
        let pd = ricemath_knots::PdCode::new(&kink_chain(n)).unwrap();
        match kauffman_bracket(&pd) {
            Err(ricemath_knots::Error::InvalidInput { name, .. }) => assert_eq!(name, "pd"),
            other => panic!("expected InvalidInput, got {other:?}"),
        }
        let (sa, sb) = (all_a_state_circles(&pd), all_b_state_circles(&pd));
        assert!(sa >= 1 && sb >= 1, "n = {n}");
        assert!(sa + sb <= usize::from(n) + 2, "n = {n}");
        let m = mirror(&pd);
        assert_eq!(all_a_state_circles(&m), sb, "n = {n}");
        assert_eq!(all_b_state_circles(&m), sa, "n = {n}");
        assert_eq!(is_plus_adequate(&m), is_minus_adequate(&pd), "n = {n}");
        assert_eq!(is_minus_adequate(&m), is_plus_adequate(&pd), "n = {n}");
    }
}
