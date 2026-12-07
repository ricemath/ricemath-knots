Mutants not caught before this row: 2; killed by this row: 0; listed as equivalent: 2.

# Mutants of src/bracket.rs and src/braids.rs

Each mutant below was applied by hand, one at a time, and the whole `cargo test --offline` suite
passed with it. No test can tell either one from the real code.

## Equivalent mutants

| Location | Mutation | Why the result is the same |
| --- | --- | --- |
| src/bracket.rs line 129 (`two_strand_bracket`) | `-3 * sign` to `-3 / sign` | `sign` is `i32::from(letter)` where `letter` comes from `PdCode::sign`, which returns only `1` or `-1`, and for those two values `-3 * sign == -3 / sign`. |
| src/braids.rs line 83 (`braid_closure`) | `*l > 0` to `*l >= 0` | `BraidWord::new` accepts a letter only when `*l != 0` (src/braid.rs, closure `ok`), so `*l > 0` and `*l >= 0` agree on every letter that reaches this test. |

The tests in `tests/mutants_8_bracket_braids.rs` pin these facts: the letter 0 is rejected for
2, 3 and 16 strands; every crossing sign of a two-strand closure is +1 or -1 and follows its
letter; and the two-strand bracket of a mirrored word is the bracket with `A` replaced by `A^-1`.

## Mutants with a test run over 120 seconds

| Location | Mutation | Iteration limit |
| --- | --- | --- |
| src/bracket.rs line 67 (`root`) | `next == edge` to `next != edge` | No limit: the `loop` in `root` has no counter, and when `next == edge` the mutant sets `edge = next` and repeats with the same value forever. The real code ends because `join` always attaches the larger root to the smaller one, so every parent chain strictly decreases. |
| src/bracket.rs line 111 (`two_strand_bracket`) | body replaced with `Ok(None)` | Has a limit: `kauffman_bracket` then uses the general state sum, whose loop `for state in 0..(1_u32 << n)` is bounded by `n <= MAX_BRACKET_CROSSINGS` (24); the run is only slow, up to `2^24` states in a debug build. |
