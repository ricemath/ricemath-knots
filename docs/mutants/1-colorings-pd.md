Previously uncaught: 39; killed by this row: pending verification; equivalent: pending verification.

The locations below use the work packet's line numbers, which remain unchanged.
Only test modules and tests have changed. All references are to exact arithmetic
or caller-generated diagrams, without knot table data.

## Equivalent mutations

| Location | Mutation | Code fact establishing equivalence |
|---|---|---|
| alexander:64 | `-` to `+` | Increasing MINOR from 19 to 21 adds unused rows and columns because every matrix operation is restricted to size at most 19. |
| alexander:64 | `-` to `/` | Dividing the crossing limit by one makes MINOR 20, adding only unused storage. |
| alexander:83 | `-` to `/` | The added final elimination iteration has no trailing rows, and a zero final pivot already means determinant zero. |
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
| colorings:302 `>` to `==` | No explicit cap, but exponent zero executes once and becomes zero again while the condition becomes false only for a nonzero exponent; with initial zero it therefore loops forever. |
| colorings:302 `>` to `>=` | No cap; exponent eventually reaches zero, whose right shift stays zero, so this mutation can loop forever. |
| colorings:414 `%` to `+` | No explicit cap; remaining plus prime is positive within the validated range, so the factor loop is skipped and the outer loop can run indefinitely or overflow prime. |
| colorings:414 `%` to `/` | No explicit cap; a zero quotient enters the loop without reducing remaining, but checked multiplication of power eventually overflows in debug tests. |
| colorings:414 `==` to `!=` | No explicit cap; a nondividing prime can reduce remaining to zero, where the inner condition becomes false but the outer remaining condition then exits. |
| colorings:429 `+=` to `*=` | No cap; prime starts at two and multiplication by one leaves it there, so an odd remaining factor greater than four can cause an infinite loop. |
| colorings:481 `+=` to `*=` | No explicit cap; rank stays zero, but each pass clears its pivot row and column, so the finite matrix eventually has no pivot. |
| pd:191 `==` to `!=` | No cap; a union-find root points to itself and the inverted condition prevents breaking there, producing an infinite loop. |
| pd:243 `/` to `%` | At most 129 newly marked head slots are visited because each iteration marks a slot and any repeat breaks. |
| pd:593 `<<` to `>>` | next_edge has no loop; incorrect successors can prevent callers' uncapped component traversals from returning to their start. |
| pd:597 `-` to `/` | next_edge has no loop; an incorrect mask can prevent callers' uncapped component traversals from returning to their start. |
