36 originally missed; 8 killed by this row; 28 equivalent.

The locations below use the original packet coordinates; added tests are confined to
`#[cfg(test)]` modules and `tests/mutants_3_pd_alexander.rs`.
No production implementation is changed. Exact integers in the tests follow from
small matrices, crossing constraints or single-kink smoothing, rather than knot tables.

## Original survivors

| Location | Mutation | Assessment and checkable reason |
|---|---|---|
| alexander.rs:64:46 | `-` to `+` | Equivalent: MINOR grows from 19 to 21, but accepted minors still have size at most 19. |
| alexander.rs:64:46 | `-` to `/` | Equivalent: MINOR grows to 20, while every matrix operation is restricted to the accepted minor size. |
| alexander.rs:83:22 | `-` to `/` | Equivalent: the added final pivot iteration has no rows below it and its updated previous pivot is unused. |
| alexander.rs:98:56 | `+` to `*` | Witness: triangular_minor_does_not_square_discarded_pivots requires the exact determinant 2^64, while the extra pivot row overflows by squaring that pivot. |
| alexander.rs:100:75 | `+` to `*` | Witness: the transposed triangular minor catches overflow when the extra pivot column unnecessarily multiplies two entries equal to 2^64. |
| alexander.rs:252:40 | `-` to `+` | Equivalent: last+first and last-first have the same parity. |
| alexander.rs:258:56 | `-` to `+` | Equivalent: the longer slice adds only zeros after the last nonzero coefficient. |
| bracket.rs:57:49 | `+` to `*` | Witness: highest_supported_label_can_be_joined checks storage for label 48. |
| bracket.rs:57:49 | `+` to `-` | Witness: highest_supported_label_can_be_joined checks storage for label 48. |
| bracket.rs:105:45 | `*` to `/` | Equivalent: sign is always +1 or -1, and multiplication and division by either give the same exact integer. |
| bracket.rs:157:53 | `+` to `*` | Witness: maximum_state_sum_accepts_its_first_state catches immediate rejection of the all-A state, whose A count is 24. |
| bracket.rs:157:53 | `+` to `-` | Witness: maximum_state_sum_accepts_its_first_state catches the same missing column 24 on a valid disjoint-kink diagram. |
| bracket.rs:164:45 | `==` to `!=` | Equivalent: swapping every state bit exchanges the two smoothing cases while preserving their assigned A counts, so the same states are summed. |
| colorings.rs:307:16 | `>` to `>=` | Equivalent: the extra modular square after exp reaches zero is unused and the reduced base square fits u32. |
| colorings.rs:317:15 | `>` to `>=` | Equivalent: exp=0 executes one empty iteration and the existing post-shift break returns the same accumulator. |
| colorings.rs:410:18 | `*` to `+` | Equivalent: p+p <= p*p delays the shortcut, and all smaller divisors have already been removed when it eventually fires. |
| colorings.rs:410:18 | `*` to `/` | Equivalent: p/p=1 disables the shortcut, but trial division still reaches every remaining prime factor. |
| colorings.rs:445:16 | `<` to `<=` | Equivalent: the extra pivot search has an empty row or column range and breaks immediately. |
| colorings.rs:464:75 | `+` to `*` | Equivalent: the extra pivot row is processed using its captured copy and then discarded, with modular products bounded below 2^32. |
| colorings.rs:476:64 | `+` to `*` | Equivalent: clearing the processed pivot entry at every rank cannot affect subsequent searches, which exclude that row and column. |
| dehornoy.rs:275:36 | `>` to `>=` | Equivalent: validated braid letters and handle replacements are nonzero. |
| dehornoy.rs:326:51 | `>` to `>=` | Equivalent: BraidWord rejects zero letters. |
| moves.rs:90:39 | `+` to `*` | Equivalent: find returns the omitted label 128 as a fixed root, which preserves connectivity in its directed smoothing cycle. |
| moves.rs:90:39 | `+` to `-` | Equivalent: omitted consecutive labels 127 and 128 lie on distinct Seifert circles, so each directed smoothing cycle still has at most one fixed root. |
| moves.rs:142:57 | `&&` to `||` | Equivalent: every validated label has exactly two ends, so either end count equals one exactly when both do. |
| pd.rs:144:23 | `||` to `&&` | Witness: two_edge_component_and_invalid_multiplicities asserts the exact out-of-range error reason. |
| pd.rs:149:33 | guard to true | Witness: two_edge_component_and_invalid_multiplicities asserts the exact third-occurrence error reason. |
| pd.rs:177:34 | `%` to `+` | Equivalent: the outer remainder modulo 4 makes (o%4+1)%4 equal to (o+4+1)%4. |
| pd.rs:216:14 | `%` to `+` | Equivalent: a head at under-out forces a tail at under-in on the next step, so the remaining guard rejects that walk too. |
| pd.rs:216:31 | `%` to `+` | Equivalent: a tail at under-in follows a head at under-out, which the remaining guard rejects on that closed walk. |
| pd.rs:219:42 | `%` to `+` | Equivalent: the outer remainder makes (h%4+2)%4 equal to (h+4+2)%4. |
| pd.rs:228:29 | `>` to `==` | Equivalent: consecutive labels either close the walk or fail the label check before k can reach 2n. |
| pd.rs:228:29 | `>` to `>=` | Equivalent: at k=2n the next label must close or fail the consecutive-label check first. |
| pd.rs:243:42 | `%` to `+` | Equivalent: the outer remainder makes (h%4+2)%4 equal to (h+4+2)%4. |
| pd.rs:807:23 | `||` to `&&` | Equivalent: unique outgoing ids and the final same check require one nonzero successor per pair, so zero ids still force rejection. |
| pd.rs:807:33 | `||` to `&&` | Equivalent: unique outgoing ids and the final same check require as many nonzero successor slots as pairs, rejecting repeated incoming ids and zeros despite the weaker guard. |

An absent parent entry is an immutable root: `find` returns that label and
`unite` ignores writes to it. Fixing one root preserves a directed cycle's
connectivity. Consecutive labels pass through opposite ends of a crossing;
its two oriented smoothing arcs are locally parallel and cannot belong to the
same oriented simple closed curve in a planar diagram. Thus the last two labels lie
on different Seifert circles, including when their component has only two edges.

## Original timeout audit (21 mutations)

A storage bound is distinguished from an iteration bound. No production fix is made.

| Location | Mutation | Iteration limit and termination assessment |
|---|---|---|
| bracket.rs:66 | `==` to `!=` | No counter: root can repeat a self-parent forever. |
| bracket.rs:87 | shortcut to Ok(None) | Bounded: the fallback enumerates at most 2^24 states and finite forest operations. |
| colorings.rs:302 | `>` to `==` | No counter: exp=0 satisfies the mutated condition forever because shifting zero leaves zero; positive exponents instead skip the loop. |
| colorings.rs:302 | `>` to `>=` | No counter: zero exp continues shifting to zero forever. |
| colorings.rs:414 | `%` to `+` | No counter: after the shortcut sets prime=remaining, their positive sum skips division and the outer loop can repeatedly retain the same remaining value. |
| colorings.rs:414 | `%` to `/` | No counter: at remaining=prime the quotient is one, division is skipped, and the outer shortcut repeatedly resets prime to unchanged remaining. |
| colorings.rs:414 | `==` to `!=` | No explicit counter: each inner step divides remaining by prime; for an initial factor 2 of an even composite, the mutated condition skips division and the outer loop can stall at the shortcut. |
| colorings.rs:429 | `+=` to `*=` | No counter: prime starts at 2 and remains 2, so an odd remaining composite can repeat forever. |
| colorings.rs:429 | `+=` to `-=` | No counter: prime falls from 2 to 1, and the inner division by 1 repeatedly leaves remaining unchanged. |
| colorings.rs:481 | `+=` to `*=` | No counter: rank starts at zero and stays zero; a surviving pivot can repeat indefinitely. |
| dehornoy.rs:52 | handle to Some((0,0)) | No iteration counter in reduce_buf; a fixed handle can keep returning after the word is empty. |
| dehornoy.rs:52 | handle to Some((0,1)) | No iteration counter; buffer capacity bounds word length, not handle rewrites. |
| dehornoy.rs:52 | handle to Some((1,0)) | No iteration counter; an invalid fixed handle can repeatedly preserve the word. |
| dehornoy.rs:52 | handle to Some((1,1)) | No iteration counter; a fixed handle need not reduce the word or exceed capacity. |
| dehornoy.rs:100 | `+` to `-` | No iteration counter in reduce_buf; a malformed rewrite has no enforced progress bound. |
| moves.rs:148 | `==` to `!=` | No counter: a self-parent no longer stops find and repeats forever. |
| pd.rs:191 | `==` to `!=` | No counter: a self-parent no longer stops the pieces helper and repeats forever. |
| pd.rs:243 | `/` to `%` | Bounded: assign marks an unassigned head slot each iteration and stops at a previously marked slot or missing slot. |
| pd.rs:243 | `*` to `+` | Bounded: the same finite head-slot marking bounds assign. |
| pd.rs:593 | `<<` to `>>` | next_edge itself has no loop; callers may follow an incorrect successor cycle without an iteration budget. |
| pd.rs:597 | `-` to `/` | next_edge itself has no loop; callers may follow an incorrect successor cycle without an iteration budget. |

## Verification

The bounded acceptance probe cancels and reaps a still-running exhaustive child
after 500 ms; it checks early acceptance, not the final 24-crossing polynomial.
Serial execution passes in 0.59 seconds; the final gate's integration suite passes
in 0.84 seconds. An initial cargo-mutants 27.1.0 run selected exactly the 36
packet survivors: 6 caught, 30 missed, no timeouts. The determinant overflow
follow-up distinguishes two of those survivors; the other 28 have equivalence
entries above. The initial run used `--lib --test mutants_3_pd_alexander`, two workers,
a 15-second test timeout, and test/dev debug information disabled.
A rerun caught the first six kill witnesses and one additional match-guard
variant (7 caught, no misses or timeouts).
The final upper/lower triangular-minor rerun caught both determinant mutations
(2 caught, no misses or timeouts), bringing the packet total to 8 caught and
28 equivalent. The private helper accepts exact i128 matrices; this overflow
witness does not assert that such large entries arise from a valid diagram.
The full 737-mutant sweeps did not complete; no complete unfiltered result is
claimed. The unchanged project gate passed its checks through XLL cross-build
and static analysis, then failed at Wine startup: `/run/user/1000/wine` is
read-only. `XDG_CACHE_HOME` was redirected into target/ for the Go tools;
`XDG_RUNTIME_DIR`, `WINE_SERVER_DIR`, and `TMPDIR` overrides did not redirect
Wine's server directory. No `GATE GREEN` result is claimed.

### Validation after integration

The focused command `nice -n 10 cargo test --offline --locked -j 2
--test mutants_3_pd_alexander --lib` passed 20 library tests and all five
integration tests; the integration suite finished in 0.66 seconds.
The unchanged `tools/gate.sh`, run with `XDG_CACHE_HOME` inside `target/`,
passed Rust workspace and no_std tests, fixture checks, C checks, Go race tests
and cross-builds, all 2,827 Perl tests, WebAssembly replay, all 80 Python tests,
MATLAB tests (`run_tests: 0 failed`), all ten Excel tests, and XLL compilation
and static analysis. The MATLAB summary is a successful result, not a failed
test. The gate stopped before the XLL harness could run because Wine could not
create its server directory on the read-only filesystem. No test assertion
failed; the XLL runtime check remains unverified and no `GATE GREEN` result
is claimed. No implementation or fixture change was needed for this validation.
