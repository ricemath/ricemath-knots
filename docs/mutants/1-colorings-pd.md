Previously uncaught: 39; killed by this row: 14; equivalent: 25.

The locations below use the work packet's line numbers, which remain unchanged.
Only test modules and tests have changed. All references are to exact arithmetic
or caller-generated diagrams, without knot table data.

## Equivalent mutations

| Location | Mutation | Code fact establishing equivalence |
|---|---|---|
| alexander:64 | `-` to `+` | Increasing MINOR from 19 to 21 adds unused rows and columns because every matrix operation is restricted to size at most 19. |
| alexander:64 | `-` to `/` | Dividing the crossing limit by one makes MINOR 20, adding only unused storage. |
| alexander:83 | `-` to `/` | The added final elimination iteration has no trailing rows, and a zero final pivot already means determinant zero. |
| alexander:98 | `+` to `*` | Including the pivot row clears only that consumed row, after its top row and pivot have been copied for all remaining operations. |
| alexander:100 | `+` to `*` | Processing column k additionally writes zero there by subtracting identical products, before the explicit zero assignment. |
| alexander:252 | `-` to `+` | The parity of last minus first equals the parity of last plus first, whose difference is twice first. |
| alexander:258 | `-` to `+` | Taking extra coefficients after last can copy only zeros, into an output already initialized to zero. |
| colorings:307 | `>` to `>=` | Squaring once after the last exponent bit changes only an unused base, and a reduced base below 65536 cannot overflow u32 when squared. |
| colorings:317 | `>` to `>=` | Entering with exponent zero immediately reaches the explicit zero-exponent break and returns the unchanged accumulator. |
| colorings:410 | `*` to `+` | The smaller trial-divisor shortcut threshold merely delays the shortcut, while exhaustive increasing trial division still finds the same prime factors. |
| colorings:410 | `*` to `/` | A threshold of one disables the shortcut, so trial division reaches each actual prime factor with the same multiplicity. |
| colorings:445 | `<` to `<=` | The extra iteration has an empty pivot search when rank equals either dimension and immediately breaks. |
| colorings:464 | `+` to `*` | Including the pivot row clears only that consumed row, while all remaining rows use its previously saved copy. |
| colorings:476 | `+` to `*` | Clearing the consumed diagonal in addition to its right-hand entries cannot affect the next pivot search or the already accumulated valuation. |
| pd:144 | `||` to `&&` | An out-of-range label either fails the array lookup or leaves a required label missing among exactly 4n occurrences, so the code still rejects it. |
| pd:149 | guard to `true` | Overwriting a third occurrence leaves some required label missing among exactly 4n slots, which the final missing-label check rejects. |
| pd:177 | inner `%` to `+` | The surrounding remainder modulo four erases the additional multiple of four. |
| pd:216:14 | `%` to `+` | Removing the head-under-out check still rejects the reversed underpass at its adjacent tail-under-in check before a consecutive closed traversal can succeed. |
| pd:216:31 | `%` to `+` | Removing the tail-under-in check still rejects the reversed underpass at the corresponding head-under-out check before a consecutive closed traversal can succeed. |
| pd:219 | inner `%` to `+` | The surrounding remainder modulo four erases the additional multiple of four. |
| pd:228 | `>` to `==` | At 2n visited edges either the traversal has closed or the consecutive-label condition already fails, so the changed length guard cannot affect acceptance. |
| pd:228 | `>` to `>=` | The added equality case is already excluded by closure or by the consecutive-label condition. |
| pd:243 | inner `%` to `+` | The surrounding remainder modulo four erases the additional multiple of four. |
| pd:807:23 | `||` to `&&` | Unique outgoing ids and the final equality of incoming/outgoing supports reject zero ids and duplicated incoming ids even without this early check. |
| pd:807:33 | `||` to `&&` | Unique outgoing ids and the final equality of supports require the same number of distinct nonzero incoming ids, so any overwritten or zero incoming id still fails. |

## Timeout audit

These are termination arguments for the listed changed loops, not assertions that
a TIMEOUT is a killed mutant. A finite loop may still exceed the runner timeout.

| Location and mutation | Iteration limit / termination after mutation |
|---|---|
| colorings:302 `>` to `==` | No cap; a positive initial exponent skips the loop, while exponent zero shifts to zero forever. |
| colorings:302 `>` to `>=` | No cap; exponent eventually reaches zero, whose right shift stays zero, so this mutation can loop forever. |
| colorings:414 `%` to `+` | No explicit cap; remaining plus prime is positive within the validated range, so the factor loop is skipped and the outer loop can run indefinitely or overflow prime. |
| colorings:414 `%` to `/` | No cap; the shortcut ensures prime is at most remaining, so the quotient never equals zero, no factor is removed, and the outer loop can repeat forever. |
| colorings:414 `==` to `!=` | No cap; a prime modulus makes prime equal remaining, skips the inverted factor loop, and repeats the outer loop forever. |
| colorings:429 `+=` to `*=` | No cap; prime starts at two and multiplication by one leaves it there, so an odd remaining factor greater than four can cause an infinite loop. |
| colorings:481 `+=` to `*=` | No cap; rank remains zero and the normalized pivot stays nonzero, so the same pivot can be processed forever. |
| pd:191 `==` to `!=` | No cap; a union-find root points to itself and the inverted condition prevents breaking there, producing an infinite loop. |
| pd:243 `/` to `%` | At most 129 newly marked head slots are visited because each iteration marks a slot and any repeat breaks. |
| pd:593 `<<` to `>>` | next_edge has no loop; incorrect successors can prevent callers' uncapped component traversals from returning to their start. |
| pd:597 `-` to `/` | next_edge has no loop; an incorrect mask can prevent callers' uncapped component traversals from returning to their start. |

## Regression coverage for the remaining 14 mutations

| Location | Mutation | Given / When / Then proof |
|---|---|---|
| alexander:153 | `<` to `<=` | Given a 20-crossing stabilized unknot, when its Alexander polynomial is evaluated, then it is one (`tests/mutants_1_colorings_pd.rs`, `alexander_accepts_twenty_crossing_unknot`). |
| alexander:195 | `>` to `>=` | Given that same diagram exactly at the limit, when evaluated, then it is accepted (same test). |
| alexander:204 | `-` to `+` | Given that same diagram, when interpolated at the capacity boundary, then it returns one (same test). |
| alexander:204 | `-` to `/` | Given that same diagram, when interpolated at the capacity boundary, then it returns one (same test). |
| alexander:252 | `||` to `&&` | Given coefficients with sum three or odd span, when normalized, then they are rejected (`src/alexander.rs`, `normalization_discards_monomial_factors`). |
| colorings:135 | `+` to `*` | Given a 64-crossing two-component closure, when colored modulo two, then it has four colorings (`tests/mutants_1_colorings_pd.rs`, `coloring_includes_the_last_edge_at_capacity`). |
| colorings:193 | `==` to `!=` | Given an unpainted two-edge component, when painted, then both edges have the same owner (`src/colorings.rs`, `free_component_is_painted_once`). |
| colorings:198 | `+=` to `*=` | Given two prior arcs and one free component, when painted, then the arc count is three (same test). |
| colorings:198 | `+=` to `-=` | Given two prior arcs and one free component, when painted, then the arc count is three (same test). |
| colorings:342 | `%` to `+` | Given an odd composite modulus such as nine, when prime coloring is requested, then it is rejected (`tests/mutants_1_colorings_pd.rs`, `composites_are_not_prime_moduli`). |
| colorings:342 | `%` to `/` | Given an odd composite modulus such as nine, when prime coloring is requested, then it is rejected (same test). |
| colorings:489 | `/=` to `%=` | Given 81 and prime three, when its valuation is evaluated, then it is four (`src/colorings.rs`, `prime_powers_and_valuations`). |
| pd:274 | function to `true` | Given alternating endpoints on one vertex, when planarity is checked, then it is false (`src/pd.rs`, `crossing_rotation_can_be_nonplanar`). |
| pd:590 | `||` to `&&` | Given an edge outside the valid range, when its successor is requested, then it is None (`tests/mutants_1_colorings_pd.rs`, `edge_walk_rejects_labels_outside_the_diagram`). |

## Validation method

The location-filtered run exercised 66 mutations with the library unit tests and
`mutants_1_colorings_pd`, `alexander`, `colorings`, and `coloring_mod` integration
targets: 39 caught and 27 missed, without timeouts. Its two non-equivalent misses
were the odd-divisor primality mutations, prompting additional odd composite
cases and a separate two-mutation rerun. The other 25 misses are listed above.
The first line counts only the original 39, rather than all generated mutations.

Two jobs are used to respect the repository CPU limit. The final unfiltered
531-mutation run uses optimized test code and a 20-second test timeout; an
unfinished run or a timeout is not reported as a successful kill. The gate uses
`XDG_CACHE_HOME` under `target/` because the default staticcheck cache is read-only.
