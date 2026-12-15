Mutants not caught before this row: 28; killed by this row: 0; listed as equivalent: 28.

The counts concern the packet's 28 MISSED mutants only. A filtered cargo-mutants 27.1.0 run
selected exactly those 28 locations and replacements, ran the library tests and
`tests/mutants_17_pd_alexander.rs`, and reported 28 MISSED, with no timeout or unviable mutant.
A separate negative control replacing `LaurentPoly::checked_mul` with zero was caught.
Survival alone is not an equivalence proof; the code arguments below supply that proof.
Locations use the packet's line numbers, which still match the production code.

The full six-file sweep contains 828 mutants. A local run passed its unmutated baseline
(8 seconds building and 10 seconds testing), then completed 67 cases: 58 caught, seven
unviable, one timeout, and one missed. The missed case is `pd.rs:177:34` (`%` to `+`),
already proved equivalent below. The timeout is `pd.rs:123:33` (`/` to `%` in `label_at`):
this helper has no loop, but changing its dart lookup can break downstream walk progress.
The run was interrupted because its observed rate would exceed the session limit. A complete
sweep on the final tests is requested through `NEEDS_INPUT.json`; its structured outcomes
must be reconciled with this report before acceptance. This is not a completed validation.

## Equivalent mutants

| Location | Mutation | Code fact establishing equality |
|---|---|---|
| alexander.rs:68:46 `MINOR` | `-` to `+` | The extra rows and columns are unused because `alexander_polynomial` checks at most 20 crossings before choosing a minor of size at most 19. |
| alexander.rs:68:46 `MINOR` | `-` to `/` | Dividing 20 by 1 merely adds one unused row and column to the size-19 minor buffer. |
| alexander.rs:122:56 `determinant` | `+` to `*` | Including row `k` clears that row after copying `top` and accumulating its pivot, while subsequent iterations read only rows after `k`. |
| alexander.rs:246:51 `alexander_polynomial` | `%` to `+` | The stored value remains congruent modulo `P` and below `3*P`, and its next uses in `mul`, `sub` or `lift` reduce it without overflowing `u128`. |
| alexander.rs:268:40 `normalize` | `-` to `+` | `last-first` and `last+first` have equal parity, the only property tested here. |
| alexander.rs:274:56 `normalize` | `-` to `+` | Every extra coefficient after `last` is zero and the fixed output array is already zero there. |
| colorings.rs:317:15 `checked_pow` | `>` to `>=` | The extra iteration at exponent zero leaves `acc` unchanged and breaks before squaring `factor`. |
| colorings.rs:410:18 `coloring_mod` | `*` to `+` | Remaining factors are at least `prime`, so a composite remainder is at least `prime*prime >= 2*prime` and the changed shortcut still selects only a prime remainder. |
| colorings.rs:410:18 `coloring_mod` | `*` to `/` | `prime/prime` is 1, disabling the shortcut while trial division still reaches every remaining prime factor below 65536. |
| colorings.rs:445:16 `kernel_exponent` | `<` to `<=` | At the extra rank either the row or column search range is empty, giving `None` and an immediate break. |
| colorings.rs:464:75 `kernel_exponent` | `+` to `*` | Clearing the pivot row too cannot affect the copied `pivot_row`, the already measured valuation, or the later unprocessed rows. |
| colorings.rs:476:64 `kernel_exponent` | `+` to `*` | Clearing the pivot cell too cannot affect its already measured valuation or later ranks, which skip that cell. |
| dehornoy.rs:275:36 `sigma_compare` | `>` to `>=` | Valid braid letters exclude zero, and handle replacement preserves this property. |
| dehornoy.rs:326:51 `burau_matrix` | `>` to `>=` | `BraidWord::new` excludes the only differing input, letter zero. |
| moves.rs:90:39 `seifert_circle_count` | `+` to `*` | Removing the slot for label 128 omits at most one union from its Seifert cycle, whose remaining edges still connect that circle. |
| moves.rs:90:39 `seifert_circle_count` | `+` to `-` | Missing labels 127 and 128 are consecutive along a component and hence on distinct Seifert circles in a planar oriented diagram, so each cycle loses at most one union. |
| moves.rs:142:57 `is_alternating` | `&&` to `\|\|` | Each validated edge has exactly two ends, so exactly one under end implies exactly one over end and conversely. |
| pd.rs:177:34 `faces` | `%` to `+` | The outer remainder makes `(o+4+1)%4` equal `(o%4+1)%4`, with valid darts at most 255. |
| pd.rs:216:14 `direction` | `%` to `+` | Removing the head-at-position-2 rejection merely delays rejection until the next tail-at-position-0 check, and a closing step would have required such a tail on the initial edge. |
| pd.rs:216:31 `direction` | `%` to `+` | A later position-0 tail follows a position-2 head already rejected, while an initial position-0 tail cannot close without encountering that rejected head. |
| pd.rs:219:42 `direction` | `%` to `+` | The outer remainder makes `(h+4+2)%4` equal `(h%4+2)%4` for all valid darts without overflow. |
| pd.rs:228:29 `direction` | `>` to `==` | Before closure, increasing labels give `k=e-m+1` and `e2=e+1 <= 2*n`, so `k < 2*n` whenever the label check has not already rejected. |
| pd.rs:228:29 `direction` | `>` to `>=` | The same increasing-label bound keeps `k` strictly below `2*n` at every reachable nonclosing step passing the label check. |
| pd.rs:243:42 `assign` | `%` to `+` | The outer remainder makes `(h+4+2)%4` equal `(h%4+2)%4` without overflowing valid dart arithmetic. |
| pd.rs:807:23 `successors` | `\|\|` to `&&` | A zero incoming id leaves `next[0]` nonzero without an accepted zero outgoing id, and a zero outgoing id reduces the nonzero-slot count, so the final `same` check rejects either case. |
| pd.rs:807:33 `successors` | `\|\|` to `&&` | Duplicate outgoing ids are still rejected and every zero outgoing or duplicate incoming id leaves fewer nonzero `next` slots than distinct `outs`, so final equality still rejects them. |
| poly.rs:421:27 `LaurentPoly::checked_mul` | `\|\|` to `&&` | With exactly one zero factor the convolution writes nothing, `used` cannot underflow, and `build` returns zero before checking exponents. |
| poly.rs:432:41 `LaurentPoly::checked_mul` | `-` to `/` | Division by 1 includes one extra zero after the highest convolution coefficient, within the 256-slot buffer, and `build` trims it before capacity or exponent checks. |

The Seifert arguments use the oriented smoothing graph: every label has one incoming and one
outgoing smoothing adjacency, so its connected components are cycles. Omitting a label's parent
slot only prevents its outgoing union; other roots may still point to that label because `find`
returns an out-of-range label unchanged. Each label occurs once as a left endpoint, so its
parent is still itself when its union is processed; only the missing labels lose updates.
At fewer than 64 crossings both altered arrays still
contain every used label. At 64 crossings labels 127 and 128 lie consecutively on one original
component. They meet at a crossing, where the two oriented smoothing arcs belong to distinct
Seifert circles: if one planar circle contained both arcs, its orientation around the complementary
connecting arcs would disagree with the crossing's parallel oriented smoothing. Thus removing
both slots still removes at most one adjacency from each cycle. The label-limit kink test checks
both signs at this boundary. `seifert_label_limit_preserves_every_braid_strand` also checks
64-crossing closures with 2 through 16 strands and two sign patterns: oriented smoothing
closes each braid strand separately. The code argument, rather than these finite tests,
supports equivalence.

For `successors`, each accepted outgoing id is distinct because `outs` is still checked. The final
`same` check requires equal sets of occupied `next` indices and outgoing ids. Writing an outgoing
zero produces no occupied `next` slot, and reusing an incoming id overwrites a slot; either makes
that equality impossible. Once those cases are excluded, an incoming zero also fails equality at
index zero. This explains why the earlier report's proposed invalid-role witnesses do not kill
these two mutants.

## Timeout audit (20 mutations)

An allocated buffer or a mathematically terminating original algorithm is not a pass counter.
The table distinguishes explicit bounds from progress assumptions that the mutant can break.
The production code was not changed.

| Location | Mutation | Iteration bound and outcome |
|---|---|---|
| alexander.rs:87:20 `inverse` | `>` to `>=` | No pass limit; after shifting to zero, the unsigned exponent satisfies the changed condition forever. |
| colorings.rs:302:15 `mod_pow` | `>` to `==` | No pass limit; an initially zero exponent stays zero forever. |
| colorings.rs:302:15 `mod_pow` | `>` to `>=` | No pass limit; the exponent eventually stays zero forever. |
| colorings.rs:414:25 `coloring_mod` | `%` to `+` | No pass limit; the inner test never divides a positive remainder and the outer loop loses its progress guarantee. |
| colorings.rs:414:25 `coloring_mod` | `%` to `/` | No pass limit; quotient-zero does not express divisibility and the remainder can stop decreasing. |
| colorings.rs:414:33 `coloring_mod` | `==` to `!=` | No pass limit; divisors can be skipped and a remainder can remain above one. |
| colorings.rs:429:15 `coloring_mod` | `+=` to `*=` | No pass limit; multiplying the trial prime by one cannot advance past a nondivisor. |
| colorings.rs:481:14 `kernel_exponent` | `+=` to `*=` | No pass limit; rank remains zero and an unchanged pivot can be selected repeatedly. |
| colorings.rs:488:22 `valuation` | `&&` to `\|\|` | No pass limit; zero remains zero under division and satisfies the mutated condition forever. |
| dehornoy.rs:52:5 `find_handle` | return `Some((0,0))` | The search returns immediately, but `reduce_buf` has no pass limit and receives a false handle even for an empty word. |
| dehornoy.rs:52:5 `find_handle` | return `Some((0,1))` | The fixed buffer capacity limits growth, not reduction passes, so `reduce_buf` can repeat without progress. |
| dehornoy.rs:52:5 `find_handle` | return `Some((1,0))` | `reduce_buf` has no pass limit and the buffer indices remain accessible even outside the active word. |
| dehornoy.rs:52:5 `find_handle` | return `Some((1,1))` | `reduce_buf` has no pass limit and a fabricated handle can preserve the active length forever. |
| dehornoy.rs:100:29 `reduce_buf` | `+` to `-` | No pass limit; copying the closing handle endpoint back into the suffix can preserve a handle instead of reducing it. |
| moves.rs:148:35 `find` | `==` to `!=` | No pass limit; an actual union-find root keeps its own label forever. |
| pd.rs:191:31 `pieces` | `==` to `!=` | No pass limit; its union-find search repeats an unchanged root forever. |
| pd.rs:243:28 `assign` | `/` to `%` | Bounded by the 129 head slots: each successful pass fills an empty slot, then a revisit or an out-of-range edge stops; this helper itself cannot loop forever. |
| pd.rs:243:33 `assign` | `*` to `+` | The same head-slot bound holds independently of dart arithmetic; malformed assigned heads may affect downstream walks without a pass limit. |
| pd.rs:593:70 `PdCode::next_edge` | `<<` to `>>` | No loop in this method, but the caller `alexander::arcs` has an unbounded walk that relies on valid successors. |
| pd.rs:597:54 `PdCode::next_edge` | `-` to `/` | No loop in this method; the same unbounded caller walk can fail to reach an arc start. |

`dehornoy::mutant_tests::handle_search_returns_only_existing_endpoints` directly rejects all four
fabricated-handle replacements. `component_successors_are_checked_without_a_walk_loop` checks a
fixed eight successors and rejects both listed `next_edge` changes without an unbounded walk.
A second filtered cargo-mutants run confirmed all six are caught (six tested, six caught).
The other timeout mutants are audited, not claimed killed. No defect in unmutated production
code was established by these mutations.

## Validation

New tests use exact integer mathematics and caller-built diagrams; no fixture values were added.
The focused library tests pass (26 tests); the integration file passes all eight tests
in 0.02 seconds with std and in 0.05 seconds without default features. Formatting and
whitespace checks pass. No production source was changed in this continuation.

The unchanged `tools/gate.sh` passes on the merged head; its last line is `GATE GREEN`.
`cargo test --offline -p ricemath-knots` passes 374 tests.

The full six-file sweep (828 mutants) was run by the keeper; its outcomes are in
`docs/sources/mutants-17/mutants.out/outcomes.json`: 756 caught, 25 unviable, 28 missed,
19 timeouts, one baseline success. The 28 missed are exactly the 28 equivalent mutants in the table above.
The 19 timeouts count as detected (a test run that does not end fails). Three timeouts are
outside the packet's list of 20 and are audited here; none is a loop that production input can make unbounded.

| Location | Mutation | Iteration bound and outcome |
|---|---|---|
| pd.rs:123:33 `label_at` | `/` to `%` | No loop in this helper; a wrong dart lookup breaks progress of its unbounded callers, so the test run never ends and the mutant is detected. |
| colorings.rs:409:21 `coloring_mod` | `>` to `>=` | The outer loop ends only when `remaining` reaches 1; the changed test sets `prime = remaining` earlier, which still divides it, so it is detected only by the time limit. |
| colorings.rs:429:15 `coloring_mod` | `+=` to `-=` | No pass limit; a decreasing trial prime wraps or revisits divisors, so the loop does not end. |

No production line is changed and no defect in unmutated code was found.
