//! Tests that pin the two-strand fast path of `src/bracket.rs` against the general state sum,
//! for the mutants listed in `docs/mutants/10-bracket.md`.

#[cfg(test)]
mod common;

use ricemath_knots::{BraidWord, Error, PdCode, braid_closure, kauffman_bracket};

/// The same diagram with its crossings listed in reverse order is not the canonical
/// two-strand closure, so `kauffman_bracket` takes the general state sum for it. The
/// bracket is a function of the diagram only, so both paths must give the same polynomial.
/// The words use positive letters, negative letters and both signs, so the shift of each
/// sign in the fast path is checked against the state sum.
#[test]
fn two_strand_fast_path_equals_state_sum() -> Result<(), Error> {
    let words: [&[i8]; 7] = [
        &[1, 1],
        &[-1, -1],
        &[1, -1],
        &[1, 1, 1],
        &[-1, -1, -1],
        &[1, -1, 1, 1, -1],
        &[-1, -1, -1, -1, 1, 1, 1],
    ];
    for letters in words {
        let canonical = braid_closure(&BraidWord::new(2, letters)?)?;
        let mut roles = (0..canonical.crossing_count())
            .map(|x| canonical.roles(x).ok_or(Error::NoValue { reason: "roles" }))
            .collect::<Result<Vec<_>, Error>>()?;
        roles.reverse();
        let general = PdCode::from_oriented(&roles)?;
        assert_ne!(
            general, canonical,
            "word {letters:?}: the order must differ"
        );
        assert_eq!(
            kauffman_bracket(&canonical)?,
            kauffman_bracket(&general)?,
            "word {letters:?}"
        );
    }
    Ok(())
}
