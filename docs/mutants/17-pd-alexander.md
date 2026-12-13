Previously uncaught: 28; verified killed by this row: 0; equivalent: 23 (code analysis); unresolved: 5.

Locations below use the packet's original production line numbers. Production code is unchanged.
The full cargo-mutants 27.1.0 scan found 828 mutants and passed its baseline, but was interrupted;
the exact 28-operator retry failed its baseline with `No space left on device`.
A smaller 13-operator scan without target copying ended with three MISSED results and ten
unviable builds while /tmp was full: pd.rs:216:31, pd.rs:243:42, and moves.rs:90 multiplication
survived. The first two have equivalence arguments below; the last remains unresolved.
Unviable builds are not counted as kills. Redirecting temporary files into target could not be
attempted because sandbox setup itself failed with ENOSPC before launching the command.

The focused library and integration tests pass (the integration run took 0.96 seconds total),
and `cargo clippy --offline --locked -j 2 -p ricemath-knots --lib --tests` passes.
The gate first stopped on formatting, which was fixed, then failed prerequisite tests while
/tmp was full; it has not reached GATE GREEN. Full mutation validation remains required.

## Equivalent operators

| Location | Mutation | Checkable reason |
|---|---|---|
| alexander.rs:68 (two) | `MINOR` subtraction to addition or division | Both increase matrix capacity from 19 to 21 or 20 while public validation still limits the active minor to 19. |
| alexander.rs:122 | `skip(k + 1)` to `skip(k * 1)` | Eliminating the pivot row after copying it only clears a row that no subsequent pivot search or elimination reads. |
| alexander.rs:246 | remainder to addition | `sub`, `mul`, and the final `lift` reduce residues modulo P, and the added P stays within u128. |
| alexander.rs:268 | subtraction to addition | `last - first` and `last + first` have the same parity. |
| alexander.rs:274 | subtraction to addition in `take` | The extra coefficients after `last` are zero, as are all unused output slots. |
| colorings.rs:317 | `>` to `>=` | With exponent zero, the body changes no accumulator and immediately breaks after the shift. |
| colorings.rs:410 (two) | multiplication to addition or division | These defer the remaining-prime shortcut, but trial division still removes the same prime powers before the remaining value reaches one. |
| colorings.rs:445 | `<` to `<=` | At the extra rank the row or column range of the pivot search is empty, and `None` immediately breaks the loop. |
| colorings.rs:464 | addition to multiplication in `skip` | Including the pivot row clears only a row already copied into `pivot_row` and never read by a later pivot. |
| colorings.rs:476 | addition to multiplication in `skip` | Clearing the pivot diagonal after recording its valuation cannot affect the unused submatrix or the recorded total. |
| dehornoy.rs:275 | `>` to `>=` | Validated braid letters and the reduction substitutions are nonzero. |
| dehornoy.rs:326 | `>` to `>=` | `BraidWord::new` rejects zero letters. |
| moves.rs:142 | conjunction to disjunction | Every edge has exactly two ends, so its under count is one exactly when its over count is one. |
| pd.rs:177 | inner remainder to addition | The enclosing remainder by four makes `(o % 4 + 1) % 4` equal to `(o + 4 + 1) % 4`, without u16 overflow. |
| pd.rs:216 (two) | either remainder to addition | Either remaining under-position check still rejects a reversed strand walk: a reversed underpass has both an outgoing-under head and an incoming-under tail somewhere on the cycle. |
| pd.rs:219 | inner remainder to addition | The enclosing remainder by four removes the added multiple of four, without u16 overflow. |
| pd.rs:228 (two) | `>` to equality or `>=` | Each nonclosing accepted step strictly increases the edge label, so a valid occurrence table cannot reach the changed bound before closing or failing the label check. |
| pd.rs:243 | inner remainder to addition | The enclosing remainder by four removes the added multiple of four, without u16 overflow. |
| poly.rs:421 | disjunction to conjunction | With exactly one zero factor the convolution is empty and `build` returns zero before checking any exponent. |

## Operators requiring measured results

| Location | Mutation | Witness or remaining check |
|---|---|---|
| moves.rs:90 (two) | addition to multiplication or subtraction | `seifert_union_uses_the_last_label` exercises every cyclic labelling of a maximum-size two-strand closure. |
| pd.rs:807 (two) | either disjunction to conjunction | Existing `mutants_15_pd_alexander::from_oriented_rejects_bad_roles` and private zero-id tests reject invalid successor maps. |
| poly.rs:432 | subtraction to division | Check the full coefficient-window boundary as well as ordinary products before claiming equivalence. |

## All 20 timeout operators

These are termination inspections, not claims that a timeout was reproduced. An allocation/length
bound is distinguished from an iteration limit; no production loops were changed.

| Location | Mutation | Iteration limit and consequence |
|---|---|---|
| alexander.rs:87 | inverse `>` to `>=` | No iteration limit; exponent reaches zero and then remains zero forever. |
| colorings.rs:302 | mod_pow `>` to `==` | No iteration limit; a zero exponent stays zero forever (positive exponents skip the loop). |
| colorings.rs:302 | mod_pow `>` to `>=` | No iteration limit; zero remains zero forever. |
| colorings.rs:414 | remainder to addition | No iteration cap, but a positive sum cannot equal zero here; prime factorization fails to progress in the outer loop. |
| colorings.rs:414 | remainder to division | No iteration cap; quotient zero admits remaining=0, which remains zero under division forever. |
| colorings.rs:414 | equality to inequality | No iteration cap; once division reaches zero the inner loop stops but the outer loop can lose factorization progress. |
| colorings.rs:429 | `+=` to `*=` | No iteration cap; the initial prime 2 stays 2 and an odd remaining factor never decreases. |
| colorings.rs:481 | `+=` to `*=` | No iteration cap; rank starts at zero and stays zero, although clearing may sometimes exhaust pivots. |
| colorings.rs:488 | conjunction to disjunction | No iteration cap; zero is divisible by prime and division keeps it zero forever. |
| dehornoy.rs:52 | return `Some((0,0))` | No reduction-iteration cap; the 4096-letter bound does not ensure progress of a fabricated handle. |
| dehornoy.rs:52 | return `Some((0,1))` | No reduction-iteration cap; a repeated fabricated handle can keep returning after the word becomes empty. |
| dehornoy.rs:52 | return `Some((1,0))` | No reduction-iteration cap; malformed handle order can duplicate letters until the length bound errors. |
| dehornoy.rs:52 | return `Some((1,1))` | No reduction-iteration cap; a fabricated handle can reproduce a word without shortening it. |
| dehornoy.rs:100 | addition to subtraction | No reduction-iteration cap; retaining the closing handle letter destroys the progress argument despite the work-length bound. |
| moves.rs:148 | equality to inequality | No iteration limit; a self-parent root no longer triggers return and repeats forever. |
| pd.rs:191 | equality to inequality | No iteration limit; a self-parent root no longer triggers break and repeats forever. |
| pd.rs:243 | division to remainder | No iteration cap, but `assign` writes each head once and stops at a previously written head or an invalid edge. |
| pd.rs:243 | multiplication to addition | No iteration cap, but the same write-once head bound stops `assign`. |
| pd.rs:593 | left shift to right shift | `next_edge` has no loop; corrupted successors can make callers loop, including the unbounded Alexander arc walk. |
| pd.rs:597 | subtraction to division | `next_edge` has no loop; corrupted successors can make callers loop, including the unbounded Alexander arc walk. |
