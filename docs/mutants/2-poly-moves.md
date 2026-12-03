Previously uncaught: 35; killed by this row: 28; equivalent: 7.

Locations below are the production locations from the packet; only test modules changed.
The private tests distinguish helper contracts even where callers mask a difference.
The bounded acceptance probe observes immediate errors at 24 crossings; it cancels a
still-running exhaustive calculation after 200 ms and does not check that polynomial.

| Location | Mutation | Evidence |
|---|---|---|
| bracket.rs:55 | `+` to `*`, `-` (2) | `bracket_accepts_crossing_limit` detects the lost label 48 through an immediate error. |
| bracket.rs:114 | `>` to `>=` | `bracket_accepts_crossing_limit` rejects an immediate boundary error. |
| bracket.rs:123 | `+` to `*`, `-` (2) | `bracket_accepts_crossing_limit` exercises the all-A state with count 24. |
| bracket.rs:161 | `<` to `<=` | `bracket_last_needed_delta_power` needs delta to power 31; computing unused power 32 exceeds 128 terms. |
| dehornoy.rs:156 | `>` to `>=` | `reduced_word_at_capacity` preserves all 64 letters. |
| homfly.rs:48 | `+` to `*`, `-` (2) | `homfly_at_crossing_limit` uses incoming edge 40. |
| homfly.rs:107 | `>` to `>=` | `homfly_at_crossing_limit` evaluates the two-circle unlink at exactly 20 crossings. |
| homfly.rs:243 | `-` to `+` | `homfly::tests::binomial_endpoints_do_not_overflow` checks binomial endpoints 67 choose 67 and 67 choose 66 without intermediate overflow. |
| moves.rs:90 | `+` to `*`, `-` (2) | `largest_diagram_endpoints` needs all 128 labels when counting two Seifert circles. |
| moves.rs:132 | `+` to `*`, `-` (2) | `largest_diagram_endpoints` needs the last under endpoint to recognize alternation. |
| moves.rs:133 | `+` to `*`, `-` (2) | `largest_diagram_endpoints` needs the last over endpoint to recognize alternation. |
| moves.rs:249 | `+=` to `*=`, `-=` (2) | `split_kinks_keep_the_other_circle` retains one additional circle after removing two disjoint kinks. |
| poly.rs:24 | `*` to `+` | `wide_product_preserves_overflow_detail` distinguishes a late coefficient overflow from premature scratch-capacity failure. |
| poly.rs:432 | `-` to `+` | `full_laurent_window` rejects a product spanning 255 terms instead of returning zero after a failed slice of length 257. |
| poly.rs:533 | `>` to `>=` | `full_laurent_window` accepts exactly 128 coefficients. |
| poly.rs:539 | `+` to `*`, `-`; `-` to `+` (3) | `trimmed_exponent_limits` distinguishes occupied exponents exactly at and above i32::MAX with and without leading zeros. |
| poly.rs:643 | first `<` to `<=`, `&&` to `||`, second `<` to `<=` (3) | `poly::tests::index_rejects_upper_edges` checks rejection by the private index helper before the checked array access masks the difference. |

Equivalent mutants:

| Location | Mutation | Code fact establishing equivalence |
|---|---|---|
| bracket.rs:130 | `==` to `!=` | Complementing every state bit permutes the complete state enumeration while retaining each smoothing's matching A count. |
| braids.rs:83 | `>` to `>=` | BraidWord validation excludes zero letters, so both predicates select exactly the positive letters. |
| dehornoy.rs:275 | `>` to `>=` | Reduction copies valid nonzero letters or inserts signed nonzero generators, so the selected letter cannot be zero. |
| dehornoy.rs:326 | `>` to `>=` | BraidWord validation excludes zero letters before Burau matrix evaluation. |
| moves.rs:142 | `&&` to `||` | Each valid edge has exactly two endpoints, so having exactly one under endpoint is equivalent to having exactly one over endpoint. |
| poly.rs:421 | `||` to `&&` | With exactly one zero operand the convolution remains zero, used is the nonzero length minus one, and build returns canonical zero before exponent checks. |
| poly.rs:432 | `-` to `/` | Rust precedence makes used equal len_a + len_b / 1, adding one trailing zero that build trims, within the 256-slot scratch buffer. |

Timeout audit (seven packet entries):

| Location | Mutation | Iteration limit and termination |
|---|---|---|
| bracket.rs:64, root | `==` to `!=` | No iteration limit: a self-parent root can repeat forever under the changed predicate. |
| dehornoy.rs:52, find_handle | return `Some((0, 0))` | Its caller reduce_buf has no iteration limit and can repeat at length zero. |
| dehornoy.rs:52, find_handle | return `Some((0, 1))` | Its caller reduce_buf has no iteration limit and can repeat at length zero. |
| dehornoy.rs:52, find_handle | return `Some((1, 0))` | Its caller reduce_buf has no iteration limit and can retain a stale one-letter prefix forever. |
| dehornoy.rs:52, find_handle | return `Some((1, 1))` | Its caller reduce_buf has no iteration limit and can retain a stale one-letter prefix forever. |
| dehornoy.rs:100, reduce_buf | `+` to `-` | No iteration limit: the changed handle interior can prevent progress; the 4096-letter storage cap bounds word size, not iterations. |
| moves.rs:148, find | `==` to `!=` | No iteration limit: a self-parent label can repeat forever under the changed predicate. |

No production fix is included; these timeout mutations invalidate termination invariants.
The baseline root forests are acyclic; the handle routine relies on handle reduction termination.

Validation: the focused suite passes (2.49 seconds under load); `tools/gate.sh` exits 0 with final line `GATE GREEN`, with `XDG_CACHE_HOME` directed into target/ because the default staticcheck cache is read-only. The unavailable thumbv7em-none-eabihf target is skipped by the gate.

The targeted follow-up of poly.rs:24 and poly.rs:539 caught all six generated mutations.
The first broad run was interrupted; the final broad run reuses earlier caught cases
with `--iterate`, two workers, an explicit 30-second timeout, and test debug information
turned off through the environment. No production source is changed by those options.
