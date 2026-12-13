//! Pins the code fact behind the equivalent mutant of `two_strand_bracket` (`/` to `*`).

use ricemath_knots::{BraidWord, Error, braid_closure, kauffman_bracket};

/// Exact mathematics: the trefoil closure of `sigma_1^3` has bracket
/// `A^-7 - A^-3 - A^5`, and its mirror has the exponents negated.
#[test]
fn two_strand_trefoil_bracket_exponents() -> Result<(), Error> {
    for (letter, lo, hi) in [(1_i8, -7, 5), (-1, -5, 7)] {
        let pd = braid_closure(&BraidWord::new(2, &[letter, letter, letter])?)?;
        let p = kauffman_bracket(&pd)?;
        assert_eq!(p.low_exponent(), Some(lo));
        assert_eq!(p.high_exponent(), Some(hi));
    }
    Ok(())
}
