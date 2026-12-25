//! The braid word type [`BraidWord`].
//!
//! Design point C2 (`PLAN.md`). A braid word is `Copy` and needs no allocation.

use crate::error::{Error, invalid};

/// The most strands of a [`BraidWord`].
pub const MAX_STRANDS: usize = 16;

/// The most letters of a [`BraidWord`] (equal to [`MAX_CROSSINGS`](crate::MAX_CROSSINGS), so
/// that the closure of every braid word fits a [`PdCode`](crate::PdCode)).
pub const MAX_LETTERS: usize = 64;

/// A word in the Artin generators of the braid group on `strands` strands.
///
/// The letter `i` (`1 <= i < strands`) is the generator `sigma_i`: the strands at positions
/// `i` and `i + 1` cross, and the crossing is positive (in the closure, where the strands go
/// up, the strand from position `i` goes over). The letter `-i` is its inverse.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct BraidWord {
    strands: u8,
    len: usize,
    letters: [i8; MAX_LETTERS],
}

impl BraidWord {
    /// Builds a braid word. You need it as the first step for the functions on braids.
    ///
    /// Checks a braid word.
    ///
    /// # Usage
    ///
    /// Use this to validate and store Artin generators: 2..=16 strands and
    /// 0..=64 letters. A letter is a signed generator index with
    /// `1 <= |letter| < strands`; zero is invalid. Empty input stores identity.
    /// Use `inverse` on an existing word to reverse its braid action.
    ///
    /// # Errors
    ///
    /// `Error::InvalidInput` (`strands`) when `strands` is not in `2..=MAX_STRANDS`;
    /// `Error::InvalidInput` (`letters`) when there are more than [`MAX_LETTERS`] letters, or
    /// a letter is 0 or its absolute value is not below `strands`.
    ///
    /// # Examples
    ///
    /// ```
    /// use ricemath_knots::BraidWord;
    /// let b = BraidWord::new(3, &[1, -2]).unwrap();
    /// assert_eq!(b.letters(), &[1, -2]);
    /// ```
    ///
    /// # How it fits
    ///
    /// Build the word here, then call [`braid_closure`](crate::braid_closure) to get a diagram, or
    /// use the braid functions: [`handle_reduce`](crate::handle_reduce),
    /// [`braids_equal`](crate::braids_equal), [`sigma_compare`](crate::sigma_compare),
    /// [`burau_matrix`](crate::burau_matrix) and [`exponent_sum`](crate::exponent_sum). Read more
    /// on Wikipedia: [Braid group](https://en.wikipedia.org/wiki/Braid_group).
    ///
    /// # See also
    ///
    /// [`Self::inverse`] reverses the braid action; [`Self::letters`] borrows the stored generators.
    ///
    /// # References
    ///
    /// - Method: `docs/methods/braid.md#braidwordnew`; kind definition.
    /// - Complete: the register has no gap for this function.
    pub fn new(strands: usize, letters: &[i8]) -> Result<Self, Error> {
        if !(2..=MAX_STRANDS).contains(&strands) {
            return Err(invalid("strands", "must be in 2..=MAX_STRANDS"));
        }
        if letters.len() > MAX_LETTERS {
            return Err(invalid("letters", "more than MAX_LETTERS letters"));
        }
        let ok = |l: &i8| *l != 0 && usize::from(l.unsigned_abs()) < strands;
        if !letters.iter().all(ok) {
            return Err(invalid("letters", "each letter is +-1 ..= +-(strands - 1)"));
        }
        let mut w = Self {
            strands: u8::try_from(strands).map_err(|_| invalid("strands", "too many"))?,
            len: letters.len(),
            letters: [0; MAX_LETTERS],
        };
        for (slot, l) in w.letters.iter_mut().zip(letters) {
            *slot = *l;
        }
        Ok(w)
    }

    /// The number of strands.
    ///
    /// # Usage
    ///
    /// Use this for the strand count (2..=16), including strands untouched
    /// by letters. An empty word still has strands. Use `len` for the letter count.
    ///
    /// # Examples
    ///
    /// ```
    /// use ricemath_knots::BraidWord;
    /// let b = BraidWord::new(3, &[]).unwrap();
    /// assert_eq!(b.strands(), 3);
    /// ```
    ///
    /// # See also
    ///
    /// [`Self::len`] counts letters; [`Self::new`] validates the strand count.
    ///
    /// # References
    ///
    /// - Method: `docs/methods/braid.md#braidword-accessors`; kind definition.
    /// - Complete: the register has no gap for this function.
    #[must_use]
    pub fn strands(&self) -> usize {
        usize::from(self.strands)
    }

    /// The letters.
    ///
    /// # Usage
    ///
    /// Use this to borrow the 0..=64 signed generator indices in input order.
    /// Each has `1 <= |letter| < strands`, with sign indicating crossing sign.
    /// An empty slice denotes the stored empty word. Use `inverse` to reverse
    /// the action; reversing this slice alone does not negate its letters.
    ///
    /// # Examples
    ///
    /// ```
    /// use ricemath_knots::BraidWord;
    /// let b = BraidWord::new(3, &[1, -2]).unwrap();
    /// assert_eq!(b.letters(), &[1, -2]);
    /// ```
    ///
    /// # See also
    ///
    /// [`Self::inverse`] reverses and negates letters; [`Self::len`] counts them.
    ///
    /// # References
    ///
    /// - Method: `docs/methods/braid.md#braidword-accessors`; kind definition.
    /// - Complete: the register has no gap for this function.
    #[must_use]
    pub fn letters(&self) -> &[i8] {
        self.letters.get(..self.len).unwrap_or(&[])
    }

    /// The number of letters.
    ///
    /// # Usage
    ///
    /// Use this for the stored letter count (0..=64), not a minimal braid
    /// length. Cancellation can make a nonempty word represent identity.
    /// Use `is_empty` for a stored-length check or `is_trivial_braid` for identity.
    ///
    /// # Examples
    ///
    /// ```
    /// use ricemath_knots::BraidWord;
    /// let b = BraidWord::new(2, &[1, -1]).unwrap();
    /// assert_eq!(b.len(), 2);
    /// ```
    ///
    /// # See also
    ///
    /// [`Self::is_empty`] checks zero length;
    /// [`crate::is_trivial_braid`] checks algebraic identity.
    ///
    /// # References
    ///
    /// - Method: `docs/methods/braid.md#braidword-accessors`; kind definition.
    /// - Complete: the register has no gap for this function.
    #[must_use]
    pub const fn len(&self) -> usize {
        self.len
    }

    /// True for the empty word (the identity braid).
    ///
    /// # Usage
    ///
    /// Use this to check whether there are zero stored letters (length range
    /// 0..=64). False does not prove a nonidentity braid: letters may cancel.
    /// Use `is_trivial_braid` to decide algebraic identity.
    ///
    /// # Examples
    ///
    /// ```
    /// use ricemath_knots::BraidWord;
    /// let b = BraidWord::new(3, &[]).unwrap();
    /// assert!(b.is_empty());
    /// ```
    ///
    /// # See also
    ///
    /// [`Self::len`] returns the stored count;
    /// [`crate::is_trivial_braid`] decides algebraic identity.
    ///
    /// # References
    ///
    /// - Method: `docs/methods/braid.md#braidword-accessors`; kind definition.
    /// - Complete: the register has no gap for this function.
    #[must_use]
    pub const fn is_empty(&self) -> bool {
        self.len == 0
    }

    /// The inverse word: the letters in reverse order, each negated.
    ///
    /// # Usage
    ///
    /// Use this to undo a validated braid word (2..=16 strands, 0..=64 letters).
    /// It preserves the strand and letter counts; an empty word stays empty.
    /// Negating without reversing letter order is not generally an inverse.
    /// Use `letters` to inspect the word without transforming it.
    ///
    /// # Examples
    ///
    /// ```
    /// use ricemath_knots::BraidWord;
    /// let b = BraidWord::new(3, &[1, -2]).unwrap();
    /// assert_eq!(b.inverse().letters(), &[2, -1]);
    /// ```
    ///
    /// # See also
    ///
    /// [`Self::letters`] borrows the original word;
    /// [`crate::braids_equal`] compares braid elements.
    ///
    /// # References
    ///
    /// - Method: `docs/methods/braid.md#braidwordinverse`; kind derived.
    /// - Artin, E. (1925). Theorie der Zöpfe. Abhandlungen aus dem Mathematischen Seminar der Universität Hamburg 4(1), 47-72. doi:10.1007/bf02950718 Role: see-also; locator: missing; not read (publication data only).
    /// - Complete: the register has no gap for this function.
    #[must_use]
    pub fn inverse(&self) -> Self {
        let mut w = *self;
        for (slot, l) in w.letters.iter_mut().zip(self.letters().iter().rev()) {
            *slot = -*l;
        }
        w
    }
}

#[cfg(test)]
mod tests {
    use super::BraidWord;
    use crate::Error;

    #[test]
    fn words() {
        let w = BraidWord::new(3, &[1, -2, 2]).unwrap();
        assert_eq!((w.strands(), w.len(), w.is_empty()), (3, 3, false));
        assert_eq!(w.inverse().letters(), &[-2, 2, -1]);
        assert!(BraidWord::new(4, &[]).unwrap().is_empty());
        let name = |r: Result<BraidWord, Error>| match r {
            Err(Error::InvalidInput { name, .. }) => name,
            _ => "",
        };
        assert_eq!(name(BraidWord::new(1, &[])), "strands");
        assert_eq!(name(BraidWord::new(17, &[1])), "strands");
        assert_eq!(name(BraidWord::new(3, &[0])), "letters");
        assert_eq!(name(BraidWord::new(3, &[-3])), "letters");
        assert_eq!(name(BraidWord::new(3, &[1; 65])), "letters");
    }
}
