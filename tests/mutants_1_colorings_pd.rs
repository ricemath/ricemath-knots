//! Boundary and validation regressions for coloring, PD and Alexander mutations.
#[cfg(test)]
mod common;

use ricemath_knots::colorings::{fox_coloring_count, fox_coloring_count_mod};
use ricemath_knots::{BraidWord, PdCode, Roles, alexander_polynomial, braid_closure};

#[test]
fn alexander_accepts_twenty_crossing_unknot() {
    // A single strand stabilized successively remains the unknot; cancelling
    // pairs add crossings without changing its knot type.
    let mut letters = vec![1, 2];
    for _ in 0..9 {
        letters.extend([1, -1]);
    }
    let pd = braid_closure(&BraidWord::new(3, &letters).unwrap()).unwrap();
    assert_eq!(pd.crossing_count(), 20);
    assert_eq!(
        alexander_polynomial(&pd).unwrap(),
        ricemath_knots::LaurentPoly::one()
    );
}

#[test]
fn edge_walk_rejects_labels_outside_the_diagram() {
    let pd = PdCode::new(&[[1, 1, 2, 2]]).unwrap();
    for edge in [0, 3, 128, 255] {
        assert_eq!(pd.next_edge(edge), None);
    }
    assert_eq!(pd.next_edge(1), Some(2));
    assert_eq!(pd.next_edge(2), Some(1));
}

#[test]
fn oriented_ids_must_be_nonzero_and_unique() {
    let valid = Roles {
        under_in: 1,
        under_out: 2,
        over_in: 2,
        over_out: 1,
        positive: true,
    };
    assert!(PdCode::from_oriented(&[valid]).is_ok());
    for role in [
        Roles {
            under_in: 0,
            ..valid
        },
        Roles {
            over_out: 0,
            ..valid
        },
        Roles {
            over_in: 1,
            ..valid
        },
    ] {
        assert!(PdCode::from_oriented(&[role]).is_err());
    }
}

#[test]
fn composites_are_not_prime_moduli() {
    for n in [6, 9, 10, 15, 21, 25, 49, 121, 65534] {
        assert!(fox_coloring_count(&PdCode::unknot(), n).is_err());
        assert_eq!(
            fox_coloring_count_mod(&PdCode::unknot(), n).unwrap(),
            u128::from(n)
        );
    }
}

#[test]
fn component_without_underpasses_has_an_independent_color() {
    let hopf = braid_closure(&BraidWord::new(2, &[1, 1]).unwrap()).unwrap();
    let unlink = hopf.switched(0).unwrap();
    for n in [2, 3, 4, 9, 25] {
        // Switching one crossing cancels the pair: two independent circles.
        assert_eq!(
            fox_coloring_count_mod(&unlink, n).unwrap(),
            u128::from(n).pow(2)
        );
    }
}

#[test]
fn coloring_includes_the_last_edge_at_capacity() {
    let pd = braid_closure(&BraidWord::new(2, &[1; 64]).unwrap()).unwrap();
    assert_eq!(pd.edge_count(), 128);
    // Modulo two the crossing relation identifies the two under colors;
    // each component therefore carries one independently chosen bit.
    assert_eq!(fox_coloring_count(&pd, 2).unwrap(), 4);
}
