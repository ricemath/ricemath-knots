//! Tests that pin the code facts which make the mutants of `src/bracket.rs` and
//! `src/braids.rs` listed in `docs/mutants/6-bracket-braids.md` equivalent.

use ricemath_knots::{BraidWord, Error, braid_closure, writhe};

/// `braid_closure` tests `*l > 0`; `>=` is the same only because no letter is 0.
#[test]
fn braid_word_rejects_the_letter_zero() {
    assert!(matches!(
        BraidWord::new(2, &[1, 0, 1]),
        Err(Error::InvalidInput { .. })
    ));
    assert!(matches!(
        BraidWord::new(3, &[0]),
        Err(Error::InvalidInput { .. })
    ));
}

/// `two_strand_bracket` uses `-3 * sign`; `-3 / sign` is the same only because every
/// crossing sign is +1 or -1. The writhe of a closure equals the exponent sum, so each
/// letter gives a crossing of sign +1 or -1 and never 0.
#[test]
fn two_strand_closure_crossing_signs_are_unit() -> Result<(), Error> {
    for letters in [&[1_i8, 1, 1][..], &[-1, -1, -1], &[1, -1, 1, -1, -1]] {
        let pd = braid_closure(&BraidWord::new(2, letters)?)?;
        let expected: i32 = letters.iter().map(|l| i32::from(l.signum())).sum();
        assert_eq!(writhe(&pd), expected);
        for x in 0..pd.crossing_count() {
            let s = pd.sign(x);
            assert!(s == Some(1) || s == Some(-1), "crossing {x}: {s:?}");
        }
    }
    Ok(())
}
