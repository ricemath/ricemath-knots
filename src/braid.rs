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
    /// Checks a braid word.
    ///
    /// # Errors
    ///
    /// `Error::InvalidInput` (`strands`) when `strands` is not in `2..=MAX_STRANDS`;
    /// `Error::InvalidInput` (`letters`) when there are more than [`MAX_LETTERS`] letters, or
    /// a letter is 0 or its absolute value is not below `strands`.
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
    #[must_use]
    pub fn strands(&self) -> usize {
        usize::from(self.strands)
    }

    /// The letters.
    #[must_use]
    pub fn letters(&self) -> &[i8] {
        self.letters.get(..self.len).unwrap_or(&[])
    }

    /// The number of letters.
    #[must_use]
    pub const fn len(&self) -> usize {
        self.len
    }

    /// True for the empty word (the identity braid).
    #[must_use]
    pub const fn is_empty(&self) -> bool {
        self.len == 0
    }

    /// The inverse word: the letters in reverse order, each negated.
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
