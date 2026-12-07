Mutants not caught before this row: 2; killed by this row: 0; listed as equivalent: 2.

# Mutants of src/bracket.rs and src/braids.rs

## Equivalent mutants

| Location | Mutation | Why the result is the same |
| --- | --- | --- |
| src/bracket.rs line 129 (`two_strand_bracket`) | `-3 * sign` to `-3 / sign` | `sign` comes from `PdCode::sign`, which returns only `1` or `-1`, and for those two values `-3 * sign == -3 / sign`. |
| src/braids.rs line 83 (`braid_closure`) | `*l > 0` to `*l >= 0` | `BraidWord::new` rejects a letter equal to 0 (`*l != 0`), so `*l > 0` and `*l >= 0` agree on every letter that reaches the test. |

The tests in `tests/mutants_6_bracket_braids.rs` pin these two facts (the letter 0 is
rejected; every crossing sign of a two-strand closure is +1 or -1).

## Mutants with a test run over 120 seconds

| Location | Mutation | Iteration limit |
| --- | --- | --- |
| src/bracket.rs line 67 (`root`) | `next == edge` to `next != edge` | No limit: the `loop` has no counter, and when `next == edge` the mutant sets `edge = next` and repeats with the same value forever. |
| src/bracket.rs line 111 (`two_strand_bracket`) | body replaced with `Ok(None)` | Has a limit: `kauffman_bracket` then uses the general state sum, whose loop `for state in 0..(1 << n)` is bounded by `n <= MAX_BRACKET_CROSSINGS`; the run is only slow (up to `2^24` states in a debug build). |
