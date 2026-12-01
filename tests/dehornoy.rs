//! Tests of handle reduction, the braid word problem and the Dehornoy order.

#[cfg(test)]
mod common;

use core::cmp::Ordering;

use ricemath_knots::dehornoy::{
    MAX_WORK_LETTERS, braids_equal, handle_reduce, is_trivial_braid, sigma_compare,
};
use ricemath_knots::{BraidWord, Error};

fn word(strands: usize, letters: &[i8]) -> BraidWord {
    BraidWord::new(strands, letters).unwrap()
}

fn joined(strands: usize, left: &[i8], right: &[i8]) -> BraidWord {
    let mut letters = Vec::with_capacity(left.len() + right.len());
    letters.extend_from_slice(left);
    letters.extend_from_slice(right);
    word(strands, &letters)
}

/// A handle, as the module doc defines it: opposite letters of index `i` with no `i` or `i - 1` between.
fn has_handle(letters: &[i8]) -> bool {
    for (k, right) in letters.iter().enumerate() {
        let index = usize::from(right.unsigned_abs());
        for left in letters.iter().take(k).rev() {
            let abs = usize::from(left.unsigned_abs());
            if abs == index {
                return *left == -right;
            }
            if index > 0 && abs == index - 1 {
                break;
            }
        }
    }
    false
}

fn assert_reduced_clean(strands: usize, letters: &[i8]) {
    let reduced = handle_reduce(&word(strands, letters)).unwrap();
    assert!(reduced.len() <= MAX_WORK_LETTERS);
    assert!(!has_handle(reduced.letters()), "{letters:?}");
}

const INVERSE_WORDS: [(usize, &[i8]); 6] = [
    (3, &[]),
    (2, &[1]),
    (2, &[1, 1, 1]),
    (3, &[1, 2, -1]),
    (4, &[1, 3, 2, -2]),
    (5, &[1, 2, 3, 4, -4, -1]),
];

const RELATIONS: [(usize, &[i8], &[i8]); 2] = [
    (3, &[1, 2, 1], &[2, 1, 2]),
    (4, &[1, 3], &[3, 1]),
];

const PAIRS: [(usize, &[i8], &[i8]); 10] = [
    (2, &[1], &[]),
    (2, &[1, 1, 1], &[1]),
    (3, &[1, 2, 1], &[2, 1, 2]),
    (3, &[1], &[-2, -1]),
    (3, &[-1, -2], &[]),
    (3, &[1, -2], &[2, 1]),
    (4, &[1, 3], &[3, 1]),
    (4, &[1, 2, 3], &[-3, -2]),
    (4, &[2, 2], &[1, 3, 1]),
    (5, &[1, 2, 4], &[4, 1]),
];

const POSITIVE: [(usize, &[i8]); 3] = [
    (2, &[1, 1, 1]),
    (3, &[1, 2, 1]),
    (4, &[1, 2, 3, 1]),
];

#[test]
fn replay_handle_reduce() {
    let r = common::replay_exact("handle_reduce", |r| {
        handle_reduce(&r.braid(0)?).map(|w| common::braid(&w))
    });
    assert_eq!((r.rows, r.error_rows), (61, 2));
}

#[test]
fn replay_is_trivial_braid() {
    let r = common::replay_exact("is_trivial_braid", |r| {
        is_trivial_braid(&r.braid(0)?).map(common::flag)
    });
    assert_eq!((r.rows, r.error_rows), (61, 1));
}

#[test]
fn replay_braids_equal() {
    let r = common::replay_exact("braids_equal", |r| {
        braids_equal(&r.braid(0)?, &r.braid(1)?).map(common::flag)
    });
    assert_eq!((r.rows, r.error_rows), (59, 22));
}

#[test]
fn replay_sigma_compare() {
    let r = common::replay_exact("sigma_compare", |r| {
        sigma_compare(&r.braid(0)?, &r.braid(1)?).map(common::order)
    });
    assert_eq!((r.rows, r.error_rows), (59, 22));
}

/// Route P: a word times its inverse is the identity.
#[test]
fn inverse_is_trivial() {
    for (strands, letters) in INVERSE_WORDS {
        let braid = word(strands, letters);
        let product = joined(strands, letters, braid.inverse().letters());
        assert!(is_trivial_braid(&product).unwrap());
    }
}

/// Route P: the braid relation and far commutation.
#[test]
fn braid_relations_hold() {
    for (strands, left, right) in RELATIONS {
        assert!(braids_equal(&word(strands, left), &word(strands, right)).unwrap());
    }
}

/// Route P: comparison reverses when the arguments are swapped.
#[test]
fn compare_reverses() {
    for (strands, left, right) in PAIRS {
        let forward = sigma_compare(&word(strands, left), &word(strands, right)).unwrap();
        let backward = sigma_compare(&word(strands, right), &word(strands, left)).unwrap();
        assert_eq!(forward, backward.reverse());
    }
}

/// Route P: a positive word is above the empty word.
#[test]
fn positive_word_above_empty() {
    for (strands, letters) in POSITIVE {
        let above = sigma_compare(&word(strands, letters), &word(strands, &[])).unwrap();
        assert_eq!(above, Ordering::Greater);
    }
}

/// Route P: reduction removes every handle, including `sigma_1 sigma_2 sigma_1^-1`.
#[test]
fn reduced_words_have_no_handle() {
    let reduced = handle_reduce(&word(3, &[1, 2, -1])).unwrap();
    assert_eq!(reduced.letters(), &[-2, 1, 2]);
    for (strands, letters) in INVERSE_WORDS {
        assert_reduced_clean(strands, letters);
    }
    for (strands, left, right) in RELATIONS {
        assert_reduced_clean(strands, left);
        assert_reduced_clean(strands, right);
    }
    for (strands, left, right) in PAIRS {
        assert_reduced_clean(strands, left);
        assert_reduced_clean(strands, right);
    }
    for (strands, letters) in POSITIVE {
        assert_reduced_clean(strands, letters);
    }
    assert!(!has_handle(reduced.letters()));
}

/// Route P: different strand counts are `InvalidInput` named `b`.
#[test]
fn different_strand_counts_are_invalid() {
    let three = word(3, &[1, 2]);
    let four = word(4, &[1, 2, 3]);
    for (left, right) in [(&three, &four), (&four, &three)] {
        assert!(matches!(
            braids_equal(left, right),
            Err(Error::InvalidInput { name: "b", .. })
        ));
        assert!(matches!(
            sigma_compare(left, right),
            Err(Error::InvalidInput { name: "b", .. })
        ));
    }
}
