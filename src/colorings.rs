//! Fox colourings.
//!
//! Status: implemented. Row `FOX-COLORINGS` writes this module and its test file
//! `tests/colorings.rs`, and sets `status: implemented` in `spec/colorings.yaml`.
//!
//! Functions (keep the signatures exactly; the spec file holds the formula, the
//! citations and the routes):
//!
//! ```text
//! pub fn fox_coloring_count(pd: &PdCode, p: u32) -> Result<u128, Error>
//! pub fn is_tricolorable(pd: &PdCode) -> bool
//! ```
//!
//! Input rule: `p` is a prime below `2^16` (trial division), else `Error::InvalidInput` (`p`).
//!
//! Arcs: an arc starts at each edge that is the `under_out` of a crossing and runs along
//! `PdCode::next_edge` up to (not including) the next such edge; a component with no under
//! pass is one arc of its own. The colouring matrix has one row per crossing and one column
//! per arc:
//!
//! ```text
//! row x: + 2 in the column of the arc of over_in, - 1 in the column of the arc of under_in,
//!        - 1 in the column of the arc of under_out (entries add when arcs are the same)
//! count = p ^ (arcs - rank of the matrix over GF(p))
//! ```
//!
//! The rank comes from Gaussian elimination modulo `p`: entries are `u16` (residues below
//! `p < 2^16`), products are formed in `u32`; the inverse of a pivot is `pivot^(p-2) mod p`.
//! The unknot code gives `p`. A count above `u128::MAX` is `Error::NoValue`. The matrix is at
//! most 64 rows by 128 columns of `u16` (`[[u16; 128]; 64]`, 16384 bytes: the largest local
//! array that `clippy::large_stack_arrays` allows).
//!
//! `is_tricolorable`: true when `arcs - rank` over GF(3) is at least 2 (a colouring with more
//! than one colour exists); false for the unknot code. It does not compute `3^(...)`, so it
//! never overflows.

use crate::error::{Error, invalid, overflow};
use crate::pd::{MAX_CROSSINGS, PdCode};

const MAX_EDGES: usize = 2 * MAX_CROSSINGS;
const NO_ARC: u8 = u8::MAX;
const PRIME_LIMIT: u32 = 1 << 16;

/// The colouring matrix: 64 rows by 128 columns of `u16` (16384 bytes).
type Matrix = [[u16; MAX_EDGES]; MAX_CROSSINGS];

/// Tells you how many ways you can colour the edges with numbers modulo a prime so that the
/// colour rule holds at each crossing. You need it to tell knots apart.
///
/// The number of Fox `p`-colourings of `pd`.
///
/// An arc starts at each outgoing under edge and runs along the orientation until the next
/// one. The colouring matrix has one row per crossing and one column per arc: `2` on the over
/// arc and `-1` on each under arc (the entries add when two roles lie on the same arc). The
/// count is `p` raised to `arcs - rank` over `GF(p)`. The code with no crossing is the unknot
/// and has `p` colourings.
///
/// `p` must be a prime below `2^16`.
///
/// # Usage
///
/// Use this for the exact number of colourings, including constant ones,
/// of any validated `PdCode` (0..=64 crossings). `p` is a prime with
/// `2 <= p < 2^16`; composite moduli are not supported. The unknot has `p`
/// colourings. Use `is_tricolorable` for a nonconstant 3-colouring check.
///
/// # Errors
///
/// `Error::InvalidInput` (`p`) when `p` is not a prime below `2^16`.
/// `Error::NoValue` when the count does not fit in `u128`.
///
/// # Examples
///
/// ```
/// use ricemath_knots::{PdCode, fox_coloring_count};
/// fn main() -> Result<(), ricemath_knots::Error> {
///     assert_eq!(fox_coloring_count(&PdCode::unknot(), 3)?, 3);
///     Ok(())
/// }
/// ```
///
/// # How it fits
///
/// [`is_tricolorable`] is the quick test for `p = 3`.
/// [`fox_coloring_count_mod`] accepts a modulus that is not
/// prime. [`is_fox_colorable`] answers yes or no. Read more on
/// Wikipedia: [Fox n-coloring](https://en.wikipedia.org/wiki/Fox_n-coloring).
///
/// # See also
///
/// [`is_tricolorable`] tests for a nonconstant 3-colouring without count overflow;
/// [`crate::knot_determinant`] gives a related knot invariant.
///
/// # References
///
/// - Method: `docs/methods/colorings.md#fox_coloring_count`; kind derived.
/// - Przytycki, J. (1998). 3-coloring and other elementary invariants of knots. Banach Center Publications 42(1), 275-295. doi:10.4064/-42-1-275-295 Role: see-also; locator: missing; not read (publication data only).
/// - Complete: the register has no gap for this function.
pub fn fox_coloring_count(pd: &PdCode, p: u32) -> Result<u128, Error> {
    if !prime_below_limit(p) {
        return Err(invalid("p", "must be a prime below 2^16"));
    }
    let Ok(exponent) = u32::try_from(nullity(pd, p)) else {
        return Err(overflow());
    };
    checked_pow(p, exponent)
}

/// Tells you if a diagram can be coloured with three colours and at least two different
/// colours. You need it to prove that a knot is not the unknot.
///
/// Whether `pd` is tricolourable.
///
/// True when a Fox 3-colouring uses more than one colour: the nullity of the colouring matrix
/// over `GF(3)` is at least 2. False for the unknot code. The check uses that nullity and does
/// not form a power of 3.
///
/// # Usage
///
/// Use this for a nonconstant Fox 3-colouring check on any validated
/// `PdCode` (0..=64 crossings). Constant colourings do not qualify; the
/// unknot returns false. This avoids count overflow.
/// Use `fox_coloring_count` for a count or a different prime modulus.
///
/// # Examples
///
/// ```
/// use ricemath_knots::{PdCode, is_tricolorable};
/// assert!(!is_tricolorable(&PdCode::unknot()));
/// ```
///
/// # How it fits
///
/// It is the quick form of [`fox_coloring_count`] with `p = 3`, and
/// of [`is_fox_colorable`] with `n = 3`. Read more on Wikipedia:
/// [Tricolorability](https://en.wikipedia.org/wiki/Tricolorability).
///
/// # See also
///
/// [`fox_coloring_count`] counts all colourings for a chosen prime.
///
/// # References
///
/// - Method: `docs/methods/colorings.md#is_tricolorable`; kind derived.
/// - Przytycki, J. (1998). 3-coloring and other elementary invariants of knots. Banach Center Publications 42(1), 275-295. doi:10.4064/-42-1-275-295 Role: see-also; locator: missing; not read (publication data only).
/// - Complete: the register has no gap for this function.
#[must_use]
pub fn is_tricolorable(pd: &PdCode) -> bool {
    nullity(pd, 3) >= 2
}

fn nullity(pd: &PdCode, p: u32) -> usize {
    let height = pd.crossing_count();
    if height == 0 {
        return 1;
    }
    let (owner, width) = arc_columns(pd);
    let mut matrix = [[0_u16; MAX_EDGES]; MAX_CROSSINGS]; // 16384 bytes: the stack limit
    write_rows(pd, &owner, &mut matrix, p);
    let found = matrix_rank(&mut matrix, height, width, p);
    width.saturating_sub(found)
}

fn arc_columns(pd: &PdCode) -> ([u8; MAX_EDGES + 1], usize) {
    let mut owner = [NO_ARC; MAX_EDGES + 1];
    let mut opens = [false; MAX_EDGES + 1];
    mark_opens(pd, &mut opens);
    let mut count = 0_usize;
    for index in 0..pd.crossing_count() {
        let Some(roles) = pd.roles(index) else {
            continue;
        };
        let id = u8::try_from(count).unwrap_or_default();
        paint(pd, &opens, &mut owner, roles.under_out, id);
        count += 1;
    }
    (owner, paint_free(pd, &mut owner, count))
}

fn mark_opens(pd: &PdCode, opens: &mut [bool]) {
    for index in 0..pd.crossing_count() {
        if let Some(roles) = pd.roles(index) {
            if let Some(slot) = opens.get_mut(usize::from(roles.under_out)) {
                *slot = true;
            }
        }
    }
}

fn paint(pd: &PdCode, opens: &[bool], owner: &mut [u8], mut edge: u8, id: u8) {
    for _ in 0..MAX_EDGES {
        let at = usize::from(edge);
        if owner.get(at).is_some_and(|arc| *arc != NO_ARC) {
            return;
        }
        if let Some(slot) = owner.get_mut(at) {
            *slot = id;
        }
        let Some(next) = pd.next_edge(edge) else {
            return;
        };
        if opens.get(usize::from(next)).copied().unwrap_or(false) {
            return;
        }
        edge = next;
    }
}

fn paint_free(pd: &PdCode, owner: &mut [u8], mut count: usize) -> usize {
    for start in 1..=pd.edge_count() {
        if owner.get(start).is_some_and(|arc| *arc != NO_ARC) {
            continue;
        }
        let id = u8::try_from(count).unwrap_or_default();
        let mut edge = u8::try_from(start).unwrap_or_default();
        let first = edge;
        for _ in 0..MAX_EDGES {
            if let Some(slot) = owner.get_mut(usize::from(edge)) {
                *slot = id;
            }
            let Some(next) = pd.next_edge(edge) else {
                break;
            };
            if next == first {
                break;
            }
            edge = next;
        }
        count += 1;
    }
    count
}

fn write_rows(pd: &PdCode, owner: &[u8], matrix: &mut Matrix, p: u32) {
    let minus = p - 1;
    for index in 0..pd.crossing_count() {
        let Some(roles) = pd.roles(index) else {
            continue;
        };
        add_coeff(matrix, owner, index, roles.over_in, 2, p);
        add_coeff(matrix, owner, index, roles.under_in, minus, p);
        add_coeff(matrix, owner, index, roles.under_out, minus, p);
    }
}

fn add_coeff(matrix: &mut Matrix, owner: &[u8], index: usize, edge: u8, add: u32, p: u32) {
    let Some(&arc) = owner.get(usize::from(edge)) else {
        return;
    };
    if arc == NO_ARC {
        return;
    }
    let Some(slot) = matrix
        .get_mut(index)
        .and_then(|row| row.get_mut(usize::from(arc)))
    else {
        return;
    };
    *slot = mod_u16(u32::from(*slot) + add, p);
}

fn matrix_rank(matrix: &mut Matrix, height: usize, width: usize, p: u32) -> usize {
    let mut found = 0_usize;
    for column in 0..width {
        let Some(pivot_at) = (found..height).find(|&row| cell(matrix, row, column) != 0) else {
            continue;
        };
        matrix.swap(found, pivot_at);
        scale_row(matrix, found, width, column, p);
        clear_column(matrix, found, height, width, column, p);
        found += 1;
    }
    found
}

fn cell(matrix: &Matrix, row: usize, column: usize) -> u16 {
    matrix
        .get(row)
        .and_then(|line| line.get(column))
        .copied()
        .unwrap_or(0)
}

fn scale_row(matrix: &mut Matrix, index: usize, width: usize, column: usize, p: u32) {
    let Some(row) = matrix.get_mut(index) else {
        return;
    };
    let pivot = u32::from(row.get(column).copied().unwrap_or(0));
    if pivot == 0 {
        return;
    }
    let inverse = mod_pow(pivot, p - 2, p);
    for value in row.iter_mut().take(width) {
        *value = mod_u16(u32::from(*value) * inverse, p);
    }
}

fn clear_column(
    matrix: &mut Matrix,
    pivot_at: usize,
    height: usize,
    width: usize,
    column: usize,
    p: u32,
) {
    let mut pivot_row = [0_u16; MAX_EDGES];
    if let Some(row) = matrix.get(pivot_at) {
        for (dst, src) in pivot_row.iter_mut().zip(row.iter()) {
            *dst = *src;
        }
    }
    for (index, row) in matrix.iter_mut().enumerate().take(height) {
        if index == pivot_at {
            continue;
        }
        let factor = u32::from(row.get(column).copied().unwrap_or(0));
        if factor == 0 {
            continue;
        }
        for (value, pivot_value) in row.iter_mut().zip(pivot_row.iter()).take(width) {
            let product = (factor * u32::from(*pivot_value)) % p;
            *value = mod_u16(u32::from(*value) + p - product, p);
        }
    }
}

fn mod_u16(value: u32, p: u32) -> u16 {
    u16::try_from(value % p).unwrap_or_default()
}

fn mod_pow(mut base: u32, mut exp: u32, modulus: u32) -> u32 {
    let mut acc = 1_u32;
    while exp > 0 {
        if exp & 1 == 1 {
            acc = (acc * base) % modulus;
        }
        exp >>= 1;
        if exp > 0 {
            base = (base * base) % modulus;
        }
    }
    acc
}

fn checked_pow(base: u32, mut exp: u32) -> Result<u128, Error> {
    let mut acc = 1_u128;
    let mut factor = u128::from(base);
    while exp > 0 {
        if exp & 1 == 1 {
            acc = acc.checked_mul(factor).ok_or_else(overflow)?;
        }
        exp >>= 1;
        if exp == 0 {
            break;
        }
        factor = factor.checked_mul(factor).ok_or_else(overflow)?;
    }
    Ok(acc)
}

fn prime_below_limit(p: u32) -> bool {
    if !(2..PRIME_LIMIT).contains(&p) {
        return false;
    }
    if p == 2 {
        return true;
    }
    if p % 2 == 0 {
        return false;
    }
    let mut divisor = 3_u32;
    while divisor.saturating_mul(divisor) <= p {
        if p % divisor == 0 {
            return false;
        }
        divisor = divisor.saturating_add(2);
    }
    true
}

/// Tells you the same count for any modulus, not only a prime. You need it when you work modulo
/// 4, 6 or 9.
///
/// The number of Fox colourings modulo `n`, including constant colourings.
///
/// # Usage
///
/// Accepts every modulus `2 <= n < 2^16`. Prime-power elimination of the Fox
/// matrix gives each kernel size; the Chinese remainder theorem multiplies them.
/// The unknot has `n` colourings.
///
/// # Errors
///
/// Returns `Error::InvalidInput` (`n`) outside the range, or `Error::NoValue`
/// when the count exceeds `u128`.
///
/// # Examples
///
/// ```
/// use ricemath_knots::{PdCode, colorings::fox_coloring_count_mod};
/// assert_eq!(fox_coloring_count_mod(&PdCode::unknot(), 12)?, 12);
/// # Ok::<(), ricemath_knots::Error>(())
/// ```
///
/// # How it fits
///
/// For a prime `n`, it gives the same result as
/// [`fox_coloring_count`].
/// [`is_fox_colorable`] gives a yes or no and avoids a count that is
/// too large. Read more on Wikipedia: [Chinese remainder
/// theorem](https://en.wikipedia.org/wiki/Chinese_remainder_theorem).
///
/// # See also
///
/// [`is_fox_colorable`] avoids count overflow; [`fox_coloring_count`] accepts primes.
///
/// # References
///
/// - Method: `docs/methods/colorings.md#fox_coloring_count_mod`; kind algorithm.
/// - Przytycki, J. (1998). 3-coloring and other elementary invariants of knots. Banach Center Publications 42(1), 275-295. doi:10.4064/-42-1-275-295 Role: algorithm; locator: missing; not read (publication data only).
/// - Gap: source not read (read none, locator missing): przytycki1998.
pub fn fox_coloring_count_mod(pd: &PdCode, n: u32) -> Result<u128, Error> {
    coloring_mod(pd, n, true)
}

/// Tells you if a diagram has a colouring with at least two different colours modulo `n`. You
/// need it for a quick yes or no.
///
/// Whether a Fox colouring modulo `n` uses more than one colour.
///
/// # Usage
///
/// Accepts `2 <= n < 2^16`. Compares prime-power kernel exponents with the
/// constant-colouring exponent, without forming powers or the full count.
///
/// # Errors
///
/// Returns `Error::InvalidInput` (`n`) outside the range. Counts never overflow.
///
/// # Examples
///
/// ```
/// use ricemath_knots::{PdCode, colorings::is_fox_colorable};
/// assert!(!is_fox_colorable(&PdCode::unknot(), 12)?);
/// # Ok::<(), ricemath_knots::Error>(())
/// ```
///
/// # How it fits
///
/// Use [`is_tricolorable`] for `n = 3`. Use
/// [`fox_coloring_count_mod`] when you need the whole count.
///
/// # See also
///
/// [`fox_coloring_count_mod`] counts all colourings; [`is_tricolorable`] uses modulus 3.
///
/// # References
///
/// - Method: `docs/methods/colorings.md#is_fox_colorable`; kind algorithm.
/// - Przytycki, J. (1998). 3-coloring and other elementary invariants of knots. Banach Center Publications 42(1), 275-295. doi:10.4064/-42-1-275-295 Role: algorithm; locator: missing; not read (publication data only).
/// - Gap: source not read (read none, locator missing): przytycki1998.
pub fn is_fox_colorable(pd: &PdCode, n: u32) -> Result<bool, Error> {
    coloring_mod(pd, n, false).map(|flag| flag != 0)
}

fn coloring_mod(pd: &PdCode, n: u32, count: bool) -> Result<u128, Error> {
    if !(2..PRIME_LIMIT).contains(&n) {
        return Err(invalid("n", "must satisfy 2 <= n < 2^16"));
    }
    let (mut remaining, mut prime, mut result) = (n, 2_u32, u128::from(count));
    while remaining > 1 {
        if prime * prime > remaining {
            prime = remaining;
        }
        let (mut power, mut exponent) = (1, 0);
        while remaining % prime == 0 {
            remaining /= prime;
            power *= prime; // A divisor of n, hence below 2^16.
            exponent += 1;
        }
        if exponent != 0 {
            let kernel = kernel_exponent(pd, prime, power, exponent);
            if count {
                result = result
                    .checked_mul(checked_pow(prime, kernel)?)
                    .ok_or_else(overflow)?;
            } else if kernel > exponent {
                return Ok(1);
            }
        }
        prime += 1;
    }
    Ok(result)
}

// Minimum valuation ensures every remaining entry is divisible by the pivot's
// p-part. Unit normalization and elementary row/column operations preserve the
// kernel. A diagonal p^v contributes p^v choices; a free column contributes q.
fn kernel_exponent(pd: &PdCode, prime: u32, q: u32, exponent: u32) -> u32 {
    if pd.crossing_count() == 0 {
        return exponent;
    }
    let (owner, width) = arc_columns(pd);
    let mut matrix = [[0_u16; MAX_EDGES]; MAX_CROSSINGS];
    write_rows(pd, &owner, &mut matrix, q);
    let (mut rank, mut total) = (0, 0);
    while rank < pd.crossing_count().min(width) {
        let pivot = (rank..pd.crossing_count())
            .flat_map(|r| (rank..width).map(move |c| (r, c)))
            .filter(|&(r, c)| cell(&matrix, r, c) != 0)
            .min_by_key(|&(r, c)| valuation(u32::from(cell(&matrix, r, c)), prime));
        let Some((row, col)) = pivot else { break };
        matrix.swap(rank, row);
        for line in &mut matrix {
            line.swap(rank, col);
        }
        let v = valuation(u32::from(cell(&matrix, rank, rank)), prime);
        let divisor = prime.pow(v); // At most q; this power cannot overflow.
        let inverse = unit_inverse(u32::from(cell(&matrix, rank, rank)) / divisor, q);
        if let Some(line) = matrix.get_mut(rank) {
            for value in line.iter_mut().take(width).skip(rank) {
                *value = mod_u16(u32::from(*value) * inverse, q);
            }
        }
        let pivot_row = matrix.get(rank).copied().unwrap_or([0; MAX_EDGES]);
        for line in matrix.iter_mut().take(pd.crossing_count()).skip(rank + 1) {
            let factor = u32::from(line.get(rank).copied().unwrap_or(0)) / divisor;
            for (value, pivot_value) in line.iter_mut().zip(pivot_row).take(width).skip(rank) {
                *value = mod_u16(
                    u32::from(*value) + q - (factor * u32::from(pivot_value)) % q,
                    q,
                );
            }
        }
        // Clear the pivot row by column subtraction. Its column is already zero
        // below the pivot, so these operations leave the unused block unchanged.
        if let Some(line) = matrix.get_mut(rank) {
            for value in line.iter_mut().take(width).skip(rank + 1) {
                *value = 0;
            }
        }
        total += v;
        rank += 1;
    }
    total + exponent * u32::try_from(width - rank).unwrap_or_default()
}

fn valuation(mut value: u32, prime: u32) -> u32 {
    let mut exponent = 0;
    while value != 0 && value % prime == 0 {
        value /= prime;
        exponent += 1;
    }
    exponent
}

fn unit_inverse(value: u32, q: u32) -> u32 {
    let (mut a, mut b, mut x, mut y) = (i64::from(value), i64::from(q), 1_i64, 0_i64);
    while b != 0 {
        let quotient = a / b;
        (a, b) = (b, a % b);
        (x, y) = (y, x - quotient * y);
    }
    u32::try_from(x.rem_euclid(i64::from(q))).unwrap_or_default()
}

#[cfg(test)]
mod mutant_tests {
    use super::{NO_ARC, checked_pow, mod_pow, paint_free, prime_below_limit, valuation};
    use crate::PdCode;

    #[test]
    fn free_component_is_painted_once() {
        let pd = PdCode::new(&[[1, 1, 2, 2]]).unwrap();
        let mut owner = [NO_ARC; 3];
        assert_eq!(paint_free(&pd, &mut owner, 2), 3);
        assert_eq!(owner, [NO_ARC, 2, 2]);
    }

    #[test]
    fn prime_powers_and_valuations() {
        assert_eq!(checked_pow(0, 0).unwrap(), 1);
        assert_eq!(checked_pow(2, 127).unwrap(), 1_u128 << 127);
        assert!(checked_pow(2, 128).is_err());
        assert_eq!(mod_pow(3, 0, 7), 1);
        assert_eq!(mod_pow(3, 6, 7), 1);
        // No square follows the last exponent bit, so 2^16 does not overflow; 2^16 = 2 mod 7.
        assert_eq!(mod_pow(1 << 16, 1, 7), 2);
        for composite in [6, 10, 14, 22, 26, 65534] {
            assert!(!prime_below_limit(composite));
        }
        assert_eq!(valuation(81, 3), 4);
        assert_eq!(valuation(72, 2), 3);
        assert_eq!(valuation(0, 3), 0);
    }
}
