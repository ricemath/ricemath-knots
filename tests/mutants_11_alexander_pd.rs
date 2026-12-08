//! Tests that kill mutants of `moves.rs` and `pd.rs` that the other tests did not catch.
//! Reference values are exact mathematics: the closure of a braid on `n` strands has `n`
//! Seifert circles, and in a PD code `[a, b, c, d]` the under strand enters at `a` and leaves at `c`.

use ricemath_knots::{BraidWord, MAX_CROSSINGS, PdCode, braid_closure, seifert_circle_count};

fn closure(strands: usize, letters: &[i8]) -> PdCode {
    let word = BraidWord::new(strands, letters).unwrap();
    braid_closure(&word).unwrap()
}

#[test]
fn seifert_circles_of_full_size_closures() {
    // Given closures with MAX_CROSSINGS crossings, the largest edge label is 2 * MAX_CROSSINGS.
    let positive = closure(2, &[1; MAX_CROSSINGS]);
    assert_eq!(positive.crossing_count(), MAX_CROSSINGS);
    assert_eq!(positive.edge_count(), 2 * MAX_CROSSINGS);
    assert_eq!(seifert_circle_count(&positive), 2);
    let negative = closure(2, &[-1; MAX_CROSSINGS]);
    assert_eq!(seifert_circle_count(&negative), 2);
    let mut mixed = [0_i8; MAX_CROSSINGS];
    for (i, l) in mixed.iter_mut().enumerate() {
        *l = if i % 2 == 0 { 1 } else { -2 };
    }
    let three = closure(3, &mixed);
    assert_eq!(three.edge_count(), 2 * MAX_CROSSINGS);
    assert_eq!(seifert_circle_count(&three), 3);
}

#[test]
fn seifert_circles_below_the_limit() {
    // One crossing less: the boundary of the label table is not reached.
    let pd = closure(2, &[1; MAX_CROSSINGS - 1]);
    assert_eq!(seifert_circle_count(&pd), 2);
}

fn assert_under_roles(pd: &PdCode) {
    for (x, c) in pd.crossings().iter().enumerate() {
        let r = pd.roles(x).unwrap();
        assert_eq!(r.under_in, c[0], "crossing {x}");
        assert_eq!(r.under_out, c[2], "crossing {x}");
    }
}

#[test]
fn two_edge_components_follow_the_under_strand() {
    // Given the Hopf link, each component has two edges, so the reversed walk also gives
    // consecutive labels; only the under-strand rule picks the direction.
    let hopf = PdCode::new(&[[4, 1, 3, 2], [2, 3, 1, 4]]).unwrap();
    assert_eq!(hopf.component_count(), 2);
    assert_under_roles(&hopf);
    let trefoil = PdCode::new(&[[4, 2, 5, 1], [2, 6, 3, 5], [6, 4, 1, 3]]).unwrap();
    assert_under_roles(&trefoil);
}
