//! Fox colourings.
//!
//! Status: planned. Row `FOX-COLORINGS` writes this module and its test file
//! `tests/colorings.rs`, and sets `status: implemented` in `spec/colorings.yaml`. Nothing else
//! is in this file yet.
//!
//! Functions to write (keep the signatures exactly; the spec file holds the formula, the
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
