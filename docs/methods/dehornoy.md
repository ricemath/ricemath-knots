# Methods of src/dehornoy.rs

The sources are in `docs/bibliography/functions.toml`. No source named here was read. The functions
reduce a braid word by Dehornoy handle reduction. The work buffer holds `MAX_WORK_LETTERS = 4096`
letters; a work word that would pass it gives `Error::NoValue`.

## handle_reduce

**What.** The word that handle reduction gives for the braid `b`, on the same strand count. The braid
is not changed; the word has no handle.

**Handle.** A handle is a pair of letters `sigma_i^e` at place `j` and `sigma_i^-e` at place `k > j`
such that no letter between them has the index `i` or `i-1` and the letters of index `i+1` between them
are the only ones that need a change. The code finds the handle whose second letter `k` is first: for
each `k` it looks back for the nearest earlier letter of index `i` or `i-1`; it is a handle when that
letter is exactly `-w_k`.

**Steps of the code.**

1. Copy the letters into a fixed buffer of 4096 letters.
2. Find the handle `(j, k)` as above. If there is none, stop.
3. Write a new word: the letters before `j`; then, for each letter `l` between `j` and `k`, the three
   letters `sigma_(i+1)^-e`, `sigma_i^s`, `sigma_(i+1)^e` when `|l| = i+1` (`s` is the sign of `l`), and
   `l` itself for any other letter; then the letters after `k`. The letters `j` and `k` are dropped.
4. Go to step 2 with the new word.
5. Make a `BraidWord` of the result with the strand count of `b`.

**Range and errors.** `Error::NoValue` when a work word has more than 4096 letters, or when the
reduced word has more than `MAX_LETTERS = 64` letters. `BraidWord::new` can give `Error::InvalidInput`
(not for a result of this reduction). The sequence ends when no handle is left; the code has no step
count limit other than the buffer.

**Source.** The method is the handle reduction of the cited paper; nobody read it for this row.

## is_trivial_braid

**What.** True when the braid is the identity.

**Steps of the code.** The same reduction as `handle_reduce`, without the strand rebuild. The result is
`true` when the reduced word has no letter. The step relies on the theorem that a word without handle
is trivial only when it is empty; that theorem is from the cited paper, not derived here.

**Range and errors.** `Error::NoValue` when a work word has more than 4096 letters. The reduced word
may have more than 64 letters; this function does not check that.

## braids_equal

**What.** True when two braid words on the same strand count are the same braid.

**Steps of the code.** It checks that the strand counts are equal (else `Error::InvalidInput`, argument
`b`). It builds `a^-1 b` as the letters of `a.inverse()` followed by the letters of `b`, reduces that
word (see `handle_reduce`) and returns `true` when the result is empty. In the braid group `a = b` if and
only if `a^-1 b = 1`.

**Range and errors.** `Error::InvalidInput` for different strand counts; `Error::NoValue` when a work
word has more than 4096 letters.

## sigma_compare

**What.** The Dehornoy order of two braids on the same strand count: `Less` when `a < b`, `Equal` when
the braids are equal, `Greater` otherwise.

**Steps of the code.**

1. Check the strand counts (else `Error::InvalidInput`, argument `b`); reduce `a^-1 b` as in
   `braids_equal`.
2. If the reduced word is empty, return `Equal`.
3. Take the smallest index `low` among the letters. Look at the first letter with that index. If it is
   positive, return `Less`; else return `Greater`.

**Source.** The rule that a handle-free word is positive when its letter of the smallest index is
positive, and the order that follows, is stated by the cited paper; nobody read it for this row.

**Range and errors.** As for `braids_equal`.

## burau_matrix

**What.** The unreduced Burau matrix of the braid `b` at the variable `t`, as a matrix of Laurent
polynomials in `t`, `n x n` for `n` strands, stored by rows in `out`. It returns `n * n`.

**Equation.** Start from the identity matrix. For each letter, in the order of the word, multiply on
the right by a block in the columns `i` and `i+1` (with `i = |letter| - 1`, counted from 0) and the
identity in the other columns:

- for `sigma_i`: `[[1 - t, t], [1, 0]]`,
- for `sigma_i^-1`: `[[0, 1], [t^-1, 1 - t^-1]]`.

The second block is the inverse of the first: their product is the identity. Symbols: `t` is the
variable of the polynomials; the entries have no unit.

**Steps of the code.**

1. `out` must have at least `n * n` places (else `Error::InvalidInput`, argument `out`). The first
   `n * n` places are set to zero and then the diagonal is set to 1.
2. For each letter and each row, take the entries `left` and `right` of the columns `i` and `i+1`.
   For a positive letter the new entries are `left - t left + right` and `t left` (`shifted(1)`). For a
   negative letter they are `t^-1 right` and `left + right - t^-1 right` (`shifted(-1)`).
3. Return `n * n`.

**Range and errors.** `Error::NoValue` when a polynomial passes `LAURENT_TERMS` terms or an `i64`
coefficient overflows; then `out` may be partly written.

**Source.** The representation is published by the cited works (Burau, and a text of Birman); the
signs and the block form here are those of the code and spec, not checked against them.
