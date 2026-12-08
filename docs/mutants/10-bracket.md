Mutants not caught before this row: 1; killed by this row: 0; listed as equivalent: 1.

# Mutants of src/bracket.rs

## Equivalent mutants

| Location | Mutation | Why the result is the same |
| --- | --- | --- |
| src/bracket.rs line 129 (`two_strand_bracket`) | `-3 / sign` to `-3 * sign` | `sign` is `i32::from(letter)` where `letter` comes from `PdCode::sign`, which returns only `1` or `-1`, and for those two values `-3 / sign == -3 * sign`. |

The test in `tests/mutants_10_bracket.rs` checks the two-strand fast path against the general
state sum (the same diagram with its crossings in reverse order) for words with positive,
negative and mixed letters, so a wrong shift for either sign fails. The fact that every sign is
`1` or `-1` is pinned by `tests/mutants_8_bracket_braids.rs`.

## Mutants with a test run over 120 seconds

| Location | Mutation | Iteration limit |
| --- | --- | --- |
| src/bracket.rs line 67 (`root`) | `next == edge` to `next != edge` | No limit: the `loop` in `root` has no counter, and when `next == edge` the mutant sets `edge = next` and repeats with the same value forever. The real code ends because `join` always attaches the larger root to the smaller one, so every parent chain strictly decreases. |
| src/bracket.rs line 111 (`two_strand_bracket`) | body replaced with `Ok(None)` | Has a limit: `kauffman_bracket` then uses the general state sum, whose loop `for state in 0..(1_u32 << n)` is bounded by `n <= MAX_BRACKET_CROSSINGS` (24); the run is only slow, up to `2^24` states in a debug build. |
