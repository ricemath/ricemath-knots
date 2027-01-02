//! Rust values for the public functions of src/dehornoy.rs.
//! The braid words are copied mechanically from the dehornoy lines of exact.tsv, plus edge
//! values; every result comes from Rust. A pair function has the inputs `n1 l1 n2 l2`;
//! `burau_matrix` has `n letters out_len` and lists each entry as `0` (zero) or
//! `len,low,coefficients...`.
use super::{error_fields, line, list};
use core::cmp::Ordering;
use ricemath_knots::{
    BraidWord, Error, LaurentPoly, braids_equal, burau_matrix, handle_reduce, is_trivial_braid,
    sigma_compare,
};

// Case, strands, letters.
const SINGLE: &[(&str, usize, &[i8])] = &[
    ("empty3", 3, &[]),
    ("free", 3, &[1, -1]),
    ("t23", 2, &[1, 1, 1]),
    ("relation", 3, &[1, 2, 1, -2, -1, -2]),
    ("far", 4, &[1, 3, -1, -3]),
    ("near", 3, &[1, 2, -1, -2]),
    ("handle", 3, &[1, 2, -1]),
    ("neg", 3, &[-2, -1, 2]),
    ("pos", 4, &[3, -2, 1, 2]),
];

// Case, strands and letters of a, strands and letters of b.
type Pair = (&'static str, usize, &'static [i8], usize, &'static [i8]);
const PAIRS: &[Pair] = &[
    ("empty3|free", 3, &[], 3, &[1, -1]),
    ("t23|relation", 2, &[1, 1, 1], 3, &[1, 2, 1, -2, -1, -2]),
    (
        "relation_b|far",
        3,
        &[2, 1, 2, -1, -2, -1],
        4,
        &[1, 3, -1, -3],
    ),
    ("s1|empty", 2, &[1], 2, &[]),
    ("empty|s1", 2, &[], 2, &[1]),
    ("s1|s2", 3, &[1], 3, &[2]),
    ("s2|s1", 3, &[2], 3, &[1]),
    ("braid_relation", 3, &[1, 2, 1], 3, &[2, 1, 2]),
];

// Case, strands, letters, length of the output slice.
const BURAU: &[(&str, usize, &[i8], usize)] = &[
    ("empty3", 3, &[], 9),
    ("s1", 2, &[1], 4),
    ("s1_inverse", 2, &[-1], 4),
    ("handle", 3, &[1, 2, -1], 9),
    ("roomy", 2, &[1], 7),
    ("short", 2, &[1], 3),
];

fn word(n: usize, letters: &[i8]) -> Result<BraidWord, Error> {
    BraidWord::new(n, letters)
}

fn word_result(r: Result<BraidWord, Error>) -> String {
    match r {
        Ok(b) => format!("Ok\t{}\t{}", b.strands(), list(b.letters())),
        Err(e) => error_fields(&e),
    }
}

fn flag(r: Result<bool, Error>) -> String {
    r.map_or_else(|e| error_fields(&e), |v| u8::from(v).to_string())
}

fn order(r: Result<Ordering, Error>) -> String {
    r.map_or_else(|e| error_fields(&e), |v| (v as i8).to_string())
}

fn entry(p: &LaurentPoly) -> String {
    match p.low_exponent() {
        None => "0".to_owned(),
        Some(low) => format!(
            "{},{low},{}",
            p.coefficients().len(),
            list(p.coefficients())
        ),
    }
}

fn burau_result(n: usize, letters: &[i8], out_len: usize) -> String {
    let mut out = vec![LaurentPoly::zero(); out_len];
    match word(n, letters).and_then(|b| burau_matrix(&b, &mut out)) {
        Ok(count) => {
            let entries: Vec<String> = out.iter().take(count).map(entry).collect();
            format!("Ok\t{count}\t{}", entries.join(","))
        }
        Err(e) => error_fields(&e),
    }
}

pub(super) fn cases(o: &mut String) {
    for (case, n, letters) in SINGLE {
        let input = format!("{n}\t{}", list(letters.iter()));
        line(
            o,
            "handle_reduce",
            case,
            &input,
            &word_result(word(*n, letters).and_then(|b| handle_reduce(&b))),
        );
        line(
            o,
            "is_trivial_braid",
            case,
            &input,
            &flag(word(*n, letters).and_then(|b| is_trivial_braid(&b))),
        );
    }
    for (case, n, a, m, b) in PAIRS {
        let input = format!("{n}\t{}\t{m}\t{}", list(a.iter()), list(b.iter()));
        let both = word(*n, a).and_then(|x| word(*m, b).map(|y| (x, y)));
        let equal = both.and_then(|(x, y)| braids_equal(&x, &y));
        line(o, "braids_equal", case, &input, &flag(equal));
        line(
            o,
            "sigma_compare",
            case,
            &input,
            &order(both.and_then(|(x, y)| sigma_compare(&x, &y))),
        );
    }
    for (case, n, letters, out_len) in BURAU {
        let input = format!("{n}\t{}\t{out_len}", list(letters.iter()));
        line(
            o,
            "burau_matrix",
            case,
            &input,
            &burau_result(*n, letters, *out_len),
        );
    }
}
