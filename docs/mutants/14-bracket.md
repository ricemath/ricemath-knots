Mutants not caught before this row: 1; killed by this row: 0; listed as equivalent: 1.

# Mutants of src/bracket.rs

## Equivalent mutants

| Location | Mutation | Why the result is the same |
| --- | --- | --- |
| src/bracket.rs line 129 (`two_strand_bracket`) | `-3 / sign` to `-3 * sign` | The loop is reached only after `BraidWord::new(2, letters)` (src/braid.rs) accepted every letter as `+1` or `-1`, and for those two values `-3 / sign == -3 * sign`. |

No test can kill this mutant, so this row adds no test file. With the mutant applied by hand,
`cargo test --offline -p ricemath-knots` passes. `tests/mutants_10_bracket.rs` checks the
two-strand fast path against the general state sum.

## Mutants with a test run over 120 seconds

These two entries come from reading the code; the mutants were not run again for this row.

| Location | Mutation | Iteration limit |
| --- | --- | --- |
| src/bracket.rs line 67 (`root`) | `next == edge` to `next != edge` | No limit: the `loop` in `root` has no counter, and at a root (`next == edge`) the mutant sets `edge = next` and repeats with the same value forever. The real code ends because `join` always attaches the larger root to the smaller one, so every parent chain strictly decreases. |
| src/bracket.rs line 111 (`two_strand_bracket`) | body replaced with `Ok(None)` | Has a limit: `kauffman_bracket` then uses the general state sum, whose loop `for state in 0..(1_u32 << n)` is bounded by `n <= MAX_BRACKET_CROSSINGS` (24); the run is only slow. |
