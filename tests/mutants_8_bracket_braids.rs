//! Tests that pin the code facts which make the mutants of `src/bracket.rs` and
//! `src/braids.rs` listed in `docs/mutants/8-bracket-braids.md` equivalent.

#[cfg(test)]
mod common;

use ricemath_knots::{BraidWord, Error, braid_closure, kauffman_bracket};

/// `braid_closure` tests `*l > 0`; `>=` gives the same result only because no letter
/// is 0. Check the boundary on both sides of 0 and at the largest letter.
#[test]
fn braid_word_letters_are_never_zero() -> Result<(), Error> {
    for strands in [2_usize, 3, 16] {
        assert!(matches!(
            BraidWord::new(strands, &[0]),
            Err(Error::InvalidInput { .. })
        ));
        let top = i8::try_from(strands - 1).map_err(|_| Error::InvalidInput {
            name: "strands",
            reason: "too many",
        })?;
        let b = BraidWord::new(strands, &[1, -1, top, -top])?;
        assert!(b.letters().iter().all(|l| *l != 0));
    }
    Ok(())
}

/// `two_strand_bracket` uses `-3 * sign`; `-3 / sign` is the same only because every
/// crossing sign is +1 or -1. Every sign of a two-strand closure is a unit, and it
/// follows the sign of its letter.
#[test]
fn two_strand_closure_signs_follow_letters() -> Result<(), Error> {
    let words: [&[i8]; 4] = [&[1, 1], &[-1, -1, -1, -1], &[1, -1, -1, 1, 1], &[-1, 1, 1, 1]];
    for letters in words {
        let pd = braid_closure(&BraidWord::new(2, letters)?)?;
        let mut signs: Vec<i32> = (0..pd.crossing_count())
            .map(|x| pd.sign(x).unwrap_or(0))
            .collect();
        let mut expected: Vec<i32> = letters.iter().map(|l| i32::from(l.signum())).collect();
        signs.sort_unstable();
        expected.sort_unstable();
        assert_eq!(signs, expected, "word {letters:?}");
    }
    Ok(())
}

/// Exact mathematics: the mirror image (every letter negated) maps the bracket
/// `<D>(A)` to `<D>(A^-1)`. This checks the two-strand path for each sign.
#[test]
fn two_strand_bracket_mirror_reverses_exponents() -> Result<(), Error> {
    let words: [&[i8]; 4] = [&[1, 1, 1], &[1, 1, 1, 1, 1], &[1, -1, 1, 1], &[-1, -1, 1]];
    for letters in words {
        let mirrored: Vec<i8> = letters.iter().map(|l| -l).collect();
        let p = kauffman_bracket(&braid_closure(&BraidWord::new(2, letters)?)?)?;
        let q = kauffman_bracket(&braid_closure(&BraidWord::new(2, &mirrored)?)?)?;
        let lo = p.low_exponent().unwrap_or(0);
        let hi = p.high_exponent().unwrap_or(0);
        assert_eq!(q.low_exponent(), Some(-hi), "word {letters:?}");
        assert_eq!(q.high_exponent(), Some(-lo), "word {letters:?}");
        for k in lo..=hi {
            assert_eq!(p.coefficient(k), q.coefficient(-k), "word {letters:?}, A^{k}");
        }
    }
    Ok(())
}
