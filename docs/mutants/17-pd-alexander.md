Mutants not caught before this row: 28; killed by this row: 0; listed as equivalent: 28.

Locations below use the packet's original line numbers. Equivalence is relative to
validated public inputs; changing running time alone is not a changed result.
The earlier report's three claimed kills are not assumed to be kills here.
The full 828-mutant scan was started, then interrupted because it exceeds the
session budget; its completed prefix reported the first two PD entries below
as MISSED and `pieces` as TIMEOUT. A separate cargo-mutants 27.1.0 run selected precisely the listed 28 mutants
by original file, line, column, and replacement, using all package tests with
two workers: 28 tested in four minutes, 28 MISSED, zero caught, zero TIMEOUT.
Full-scan reconciliation remains pending.

## Equivalent mutants

| Location | Mutation | Checkable reason |
|---|---|---|
| alexander.rs:68 col 46, `MINOR` | `-` to `+` | The active minor has at most 19 rows and columns, so increasing its scratch capacity to 21 changes no active entry. |
| alexander.rs:68 col 46, `MINOR` | `-` to `/` | Dividing 20 by 1 increases only scratch capacity to 20 while every active minor still has size at most 19. |
| alexander.rs:122 col 56, `determinant` | `+` to `*` | Including row k in elimination changes only an already consumed row because the pivot row is copied into `top` first. |
| alexander.rs:246 col 51, `alexander_polynomial` | `%` to `+` | The changed value is in the constant slot after the last Newton expansion and `lift` reduces it modulo P before conversion. |
| alexander.rs:268 col 40, `normalize` | `-` to `+` | Adding twice `first` preserves the parity tested by this condition. |
| alexander.rs:274 col 56, `normalize` | `-` to `+` | All extra coefficients after `last` are zero and the destination is already zero there. |
| colorings.rs:317 col 15, `checked_pow` | `>` to `>=` | An exponent of zero performs no multiplication and reaches the explicit break after shifting zero. |
| colorings.rs:410 col 18, `coloring_mod` | `*` to `+` | For prime candidates at least 2 the smaller threshold only delays the shortcut, and all smaller factors have already been divided out. |
| colorings.rs:410 col 18, `coloring_mod` | `*` to `/` | Disabling the shortcut merely tries more divisors until reaching the remaining prime itself. |
| colorings.rs:445 col 16, `kernel_exponent` | `<` to `<=` | At the added rank the pivot search has an empty row or column range and immediately breaks. |
| colorings.rs:464 col 75, `kernel_exponent` | `+` to `*` | The additional eliminated pivot row is never used again and the elimination values come from its saved copy. |
| colorings.rs:476 col 64, `kernel_exponent` | `+` to `*` | Clearing the consumed diagonal entry changes neither the recorded valuation nor any subsequent pivot search. |
| dehornoy.rs:275 col 36, `sigma_compare` | `>` to `>=` | Valid braid letters and all letters produced by handle reduction are nonzero. |
| dehornoy.rs:326 col 51, `burau_matrix` | `>` to `>=` | `BraidWord::new` rejects zero letters, the only value separating these comparisons. |
| moves.rs:90 col 39, `seifert_circle_count` | `+` to `*` | Omitting parent entry 128 cuts at most one edge from a smoothing cycle, leaving its vertices connected. |
| moves.rs:90 col 39, `seifert_circle_count` | `+` to `-` | Missing entries 127 and 128 cut different smoothing cycles because consecutive edges at a planar oriented crossing lie on distinct Seifert circles. |
| moves.rs:142 col 57, `is_alternating` | `&&` to `\|\|` | Each valid label has exactly two ends, so one under end is equivalent to one over end. |
| pd.rs:177 col 34, `faces` | `%` to `+` | The outer remainder modulo 4 erases the extra multiple of 4 introduced by replacing the inner remainder. |
| pd.rs:216 col 14, `direction` | `%` to `+` | Leaving an outgoing under dart immediately reaches an edge whose other endpoint is the incoming under dart, which the unchanged tail guard rejects before a cycle can close. |
| pd.rs:216 col 31, `direction` | `%` to `+` | A walk through an incoming under tail cannot close without first visiting an outgoing under head, which the unchanged head guard rejects. |
| pd.rs:219 col 42, `direction` | `%` to `+` | The outer remainder modulo 4 makes the inner remainder replacement identical for every valid dart. |
| pd.rs:228 col 29, `direction` | `>` to `==` | Every nonclosing accepted step increases the label by one, so the finite label range rejects the walk before this bound can decide its result. |
| pd.rs:228 col 29, `direction` | `>` to `>=` | At k equal to the edge count, the next label must close the cycle or fail the preceding consecutive-label condition. |
| pd.rs:243 col 42, `assign` | `%` to `+` | The outer remainder modulo 4 removes the extra multiple of 4 before the next dart is used. |
| pd.rs:807 col 23, `successors` | `\|\|` to `&&` | Unique outgoing ids and final equality of incoming and outgoing sets still reject an outgoing zero, while accepting an incoming zero would require such an outgoing zero. |
| pd.rs:807 col 33, `successors` | `\|\|` to `&&` | Distinct outgoing ids and equality of the two id sets force all incoming ids to be distinct, so overwriting a successor cannot produce an accepted result. |
| poly.rs:421 col 27, `checked_mul` | `\|\|` to `&&` | With exactly one zero factor the convolution is empty and `build` returns canonical zero; both zero factors still return early. |
| poly.rs:432 col 41, `checked_mul` | `-` to `/` | Division by 1 extends the convolution slice by one zero coefficient, which `build` trims. |

The smoothing argument uses the directed permutation formed by the two joins
at each crossing: every label has one incoming and one outgoing join. Omitting
one parent entry removes one join from its cycle, making a connected path.
At a planar oriented crossing the two smoothed arcs belong to distinct circles:
otherwise joining them to the same oriented Jordan curve forces incompatible
orientations at the crossing. Labels 127 and 128 are consecutive on the last
component (components have at least two edges), hence meet at such a crossing.
For fewer than 64 crossings the missing scratch entries are unused.

`tests/mutants_17_pd_alexander.rs::seifert_smoothing_keeps_the_largest_label`
checks rotations of both components at maximum capacity; the binomial test
checks retention of the last nonzero convolution coefficient. Both pass with
the three respective mutations, consistently with the proofs above; they are
boundary regression tests, not claimed mutation kills.

## Timeout audit (all 20 packet entries)

An array capacity bound is distinguished from an iteration limit here.
No production code was changed.

| Location | Mutation | Does a limit stop the changed loop? |
|---|---|---|
| alexander.rs:87, `inverse` | `>` to `>=` | No: shifting exponent zero leaves zero forever and there is no break. |
| colorings.rs:302, `mod_pow` | `>` to `==` | No at exponent zero: the unchanged zero exponent continues satisfying the mutated condition. |
| colorings.rs:302, `mod_pow` | `>` to `>=` | No: exponent zero remains zero after every shift. |
| colorings.rs:414, `coloring_mod` | `%` to `+` | No: a positive sum never equals zero, remaining never decreases, and the shortcut repeatedly resets prime to remaining. |
| colorings.rs:414, `coloring_mod` | `%` to `/` | No: when prime equals remaining the quotient is 1, so no division occurs and the outer shortcut repeatedly resets prime. |
| colorings.rs:414, `coloring_mod` | `==` to `!=` | No: a dividing candidate is skipped, and when prime equals remaining the inner loop stays empty while the outer shortcut resets prime. |
| colorings.rs:429, `coloring_mod` | `+=` to `*=` | No: the candidate starts at 2 and multiplying it by 1 never advances to an odd factor. |
| colorings.rs:481, `kernel_exponent` | `+=` to `*=` | No: rank remains zero, and a zero-valuation unit pivot can remain available indefinitely. |
| colorings.rs:488, `valuation` | `&&` to `\|\|` | No: zero remains divisible by prime and repeated division leaves it zero. |
| dehornoy.rs:52, `find_handle` | return `Some((0, 0))` | No iteration limit in `reduce_buf`; the 4096-letter capacity limits growth only and does not prove progress for bogus handles. |
| dehornoy.rs:52, `find_handle` | return `Some((0, 1))` | No iteration limit in `reduce_buf`; a constant handle can operate on stale buffer entries after the logical word becomes empty. |
| dehornoy.rs:52, `find_handle` | return `Some((1, 0))` | No iteration limit in `reduce_buf`; the reversed handle can reproduce or grow a word until a capacity error, without a general step bound. |
| dehornoy.rs:52, `find_handle` | return `Some((1, 1))` | No iteration limit in `reduce_buf`; capacity checks do not stop a repeated state. |
| dehornoy.rs:100, `reduce_buf` | `+` to `-` | No iteration limit in the outer reduction loop; bounded inner slices and the letter capacity alone do not bound reduction steps. |
| moves.rs:148, `find` | `==` to `!=` | No: a root points to itself and the changed condition no longer returns there. |
| pd.rs:191, `pieces` | `==` to `!=` | No: a self-parent root repeats forever without a step counter. |
| pd.rs:243, `assign` | `/` to `%` | No: an invalid successor can produce edge 0 and head NONE, so assigning NONE to head[0] fails to mark it visited and the loop can repeat. |
| pd.rs:243, `assign` | `*` to `+` | No: an out-of-range dart can produce edge 0 and head NONE, leaving the visited sentinel unchanged on every iteration. |
| pd.rs:593, `next_edge` | `<<` to `>>` | No local loop exists; caller component walks can repeat incorrectly with no iteration counter. |
| pd.rs:597, `next_edge` | `-` to `/` | No local loop exists; caller component walks can repeat incorrectly with no iteration counter. |

## Validation limits

The new integration file passes in 0.07 seconds; host no_std unit tests also
pass. The unchanged gate passed all checks through XLL lint, then Wine failed
because its server directory under `/run/user/1000/wine` is read-only. Redirecting
XDG_RUNTIME_DIR did not change that Wine path; no GATE GREEN result is claimed.
Writable caches and file-based transport of the Git archive were necessary to
reach that last check. The full 828-mutant run still needs external tool time;
NEEDS_INPUT.json requests its structured outcome data for reconciliation.
