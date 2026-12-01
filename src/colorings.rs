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

/// Columns of the colouring matrix: one per edge, the most a diagram holds.
const MAX_EDGES: usize = 2 * MAX_CROSSINGS;

/// Sentinel: this edge has not been given an arc yet.
const NO_ARC: u8 = u8::MAX;

/// `p` must be strictly below this (`2^16`).
const PRIME_LIMIT: u32 = 1 << 16;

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
/// # Errors
///
/// `Error::InvalidInput` (`p`) when `p` is not a prime below `2^16`.
/// `Error::NoValue` when the count does not fit in `u128`.
///
/// # Example
///
/// ```
/// use ricemath_knots::{BraidWord, braid_closure};
/// let trefoil = braid_closure(&BraidWord::new(2, &[1, 1, 1]).unwrap()).unwrap();
/// assert_eq!(ricemath_knots::colorings::fox_coloring_count(&trefoil, 3), Ok(9));
/// ```
pub fn fox_coloring_count(pd: &PdCode, p: u32) -> Result<u128, Error> {
    if !prime_below_limit(p) {
        return Err(invalid("p", "must be a prime below 2^16"));
    }
    let Ok(exponent) = u32::try_from(nullity(pd, p)) else {
        return Err(overflow());
    };
    checked_pow(p, exponent)
}

/// Whether `pd` is tricolourable.
///
/// True when a Fox 3-colouring uses more than one colour: the nullity of the colouring matrix
/// over `GF(3)` is at least 2. False for the unknot code. The check uses that nullity and does
/// not form a power of 3.
///
/// # Example
///
/// ```
/// use ricemath_knots::{BraidWord, PdCode, braid_closure};
/// let trefoil = braid_closure(&BraidWord::new(2, &[1, 1, 1]).unwrap()).unwrap();
/// assert!(ricemath_knots::colorings::is_tricolorable(&trefoil));
/// assert!(!ricemath_knots::colorings::is_tricolorable(&PdCode::unknot()));
/// ```
#[must_use]
pub fn is_tricolorable(pd: &PdCode) -> bool {
    nullity(pd, 3) >= 2
}

/// `arcs - rank` of the colouring matrix over `GF(p)`. The unknot has nullity 1 (`p^1 = p`).
fn nullity(pd: &PdCode, p: u32) -> usize {
    let height = pd.crossing_count();
    if height == 0 {
        return 1;
    }
    let (owner, width) = arc_columns(pd);
    let mut matrix = [[0_u16; MAX_EDGES]; MAX_CROSSINGS];
    write_rows(pd, &owner, &mut matrix, p);
    let found = matrix_rank(&mut matrix, height, width, p);
    width.saturating_sub(found)
}

/// The arc of each edge (`NO_ARC` at index 0) and the number of arcs.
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

/// Marks every outgoing under edge: each one opens an arc.
fn mark_opens(pd: &PdCode, opens: &mut [bool]) {
    for index in 0..pd.crossing_count() {
        if let Some(roles) = pd.roles(index) {
            if let Some(slot) = opens.get_mut(usize::from(roles.under_out)) {
                *slot = true;
            }
        }
    }
}

/// Writes `id` on the edges from `edge` up to, not including, the next arc opening.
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

/// One arc for each component that has no under pass. Returns the new arc count.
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

/// Fills one row per crossing: `2` on the over arc, `-1` on each under arc.
fn write_rows(pd: &PdCode, owner: &[u8], matrix: &mut [[u16; MAX_EDGES]; MAX_CROSSINGS], p: u32) {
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

/// Adds `add` (mod `p`) into the column of the arc of `edge`.
fn add_coeff(
    matrix: &mut [[u16; MAX_EDGES]; MAX_CROSSINGS],
    owner: &[u8],
    index: usize,
    edge: u8,
    add: u32,
    p: u32,
) {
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

/// Rank of `matrix` over `GF(p)` (`height` rows, `width` columns).
fn matrix_rank(
    matrix: &mut [[u16; MAX_EDGES]; MAX_CROSSINGS],
    height: usize,
    width: usize,
    p: u32,
) -> usize {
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

/// The entry at `row`, `column`, or 0 when that place is outside the matrix.
fn cell(matrix: &[[u16; MAX_EDGES]; MAX_CROSSINGS], row: usize, column: usize) -> u16 {
    matrix
        .get(row)
        .and_then(|line| line.get(column))
        .copied()
        .unwrap_or(0)
}

/// Scales the pivot row so its pivot entry becomes 1. The inverse is `pivot^(p-2) mod p`.
fn scale_row(
    matrix: &mut [[u16; MAX_EDGES]; MAX_CROSSINGS],
    index: usize,
    width: usize,
    column: usize,
    p: u32,
) {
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

/// Subtracts multiples of the pivot row so every other entry of `column` is 0.
fn clear_column(
    matrix: &mut [[u16; MAX_EDGES]; MAX_CROSSINGS],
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

/// `value mod p` as a residue. `p` is a prime below `2^16`, so the residue fits in `u16`.
fn mod_u16(value: u32, p: u32) -> u16 {
    u16::try_from(value % p).unwrap_or_default()
}

/// `base^exp mod modulus` by squaring. Each product fits in `u32` because both factors are
/// residues below `2^16`.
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

/// `base^exp` in `u128`. An overflow is [`Error::NoValue`].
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

/// Trial division: `p` is a prime and `p < 2^16`.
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
