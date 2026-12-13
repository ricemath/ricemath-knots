Mutants not caught before this row: 1; killed by this row: 0; listed as equivalent: 1.

| Location | Mutation | Reason |
|---|---|---|
| src/bracket.rs line 129, `two_strand_bracket`, col 45 | `/` to `*` | `sign` comes from a two-strand braid letter, which `BraidWord::new(2, ..)` limits to 1 or -1, and `-3 / sign` equals `-3 * sign` for both values. |

## Timeouts

| Location | Mutation | Iteration limit? |
|---|---|---|
| src/bracket.rs line 67, `root`, col 17 | `==` to `!=` | No. With `!=`, a root edge (`next == edge`) is never returned and `edge = next` leaves `edge` unchanged, so the `loop` runs forever on any root. The real code returns at the first self-parent, and the parent forest is acyclic by construction in `join`, so the real loop ends. The row does not change the code. Location for the owner: `root` has no iteration bound. |
| src/bracket.rs line 111, `two_strand_bracket`, col 5 | replace body with `Ok(None)` | Not a loop in this function. The result is only slower: every two-strand diagram goes to the general `2^n` state sum, and the tests with many crossings then run past 120 seconds. The state sum loops over a finite number of states, so it ends. |
