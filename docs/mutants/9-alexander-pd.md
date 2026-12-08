Not caught before this row: 32; killed by this row: 1; listed as equivalent: 30; open (not killed, not shown equivalent): 1.

# Mutants of alexander, pd, colorings, moves, dehornoy and poly (row 9)

Each mutant of the list was checked at its line and column. The Alexander mutants were applied by hand,
one at a time, and the tests of `tests/mutants_9_alexander_pd.rs` were run against each.

## Killed

| Location | Mutation | Test |
|---|---|---|
| src/alexander.rs:82:16 | `%` to `+` | `alexander_is_invariant_under_conjugation_and_stabilization`: `sub` then never returns 0, so a zero that the elimination makes is taken as a pivot, the determinant becomes 0 for some `t_k`, and the closures of a word, its conjugate and its Markov stabilizations no longer give one polynomial. |

## Equivalent mutants

| Location | Mutation | Why it is equal |
|---|---|---|
| src/alexander.rs:68:46 | `-` to `+` | `MINOR` only sizes the buffer, and `determinant` reads only the first `size <= 19` rows and columns. |
| src/alexander.rs:68:46 | `-` to `/` | `20 / 1 = 20 >= 19`, so the buffer still holds every minor that `determinant` reads. |
| src/alexander.rs:86:55 | `%` to `+` | `base = value + P` is congruent to `value`, and the first `mul` reduces modulo `P` without overflow, as `(value + P)^2 < 2^128`. |
| src/alexander.rs:100:13 | `>` to `>=` | Only `v == (P - 1) / 2` changes, and the module doc bounds every coefficient by `4^19 < P / 2`. |
| src/alexander.rs:122:56 | `+` to `*` | Row `k` is then cleared against itself, but `top` is a copy made before, and later steps read rows `k + 1..` only. |
| src/alexander.rs:246:51 | `%` to `+` | The cell stays congruent modulo `P`; `mul`, `sub` and `lift` reduce their inputs with `% P`. |
| src/alexander.rs:268:40 | `-` to `+` | `last + first` and `last - first` have the same parity. |
| src/alexander.rs:274:56 | `-` to `+` | The extra items after `last` are zeros, and the `zip` with `out` stops after 20 items. |
| src/colorings.rs:307:16 | `>` to `>=` | The extra squaring of `base` after the last bit is not read, and `base < 2^16` makes it free of overflow. |
| src/colorings.rs:317:15 | `>` to `>=` | When `exp` is 0 the loop body breaks at `if exp == 0` with `acc = 1`, as before. |
| src/colorings.rs:410:18 | `*` to `+` | `prime + prime > remaining` holds only when every factor of `remaining` is at least `prime`, so `remaining` is prime and the shortcut is the same. |
| src/colorings.rs:410:18 | `*` to `/` | Without the shortcut the loop counts `prime` up to the last prime factor, with the same factors and result. |
| src/colorings.rs:445:16 | `<` to `<=` | In the extra pass the pivot range `rank..` is empty, so `pivot` is `None` and the loop breaks. |
| src/colorings.rs:464:75 | `+` to `*` | The pivot row then clears itself, but `pivot_row` is a copy made before, and later passes read rows `rank + 1..` only. |
| src/colorings.rs:476:64 | `+` to `*` | This also clears the pivot cell, which no later pass reads, because `v` is already added to `total`. |
| src/dehornoy.rs:275:36 | `>` to `>=` | `BraidWord` rejects the letter 0, so `*l >= 0` and `*l > 0` agree. |
| src/dehornoy.rs:326:51 | `>` to `>=` | `BraidWord` rejects the letter 0, so `letter >= 0` and `letter > 0` agree. |
| src/moves.rs:90:39 | `+` to `*` | The label 128 then has no slot; the `unite` calls that start at 128 are lost, which removes one link of its cycle and leaves it connected, and the root 128 is still counted once. |
| src/moves.rs:142:57 | `&&` to `\|\|` | A valid PD code has each label at exactly two positions, so `under == 1` holds exactly when `over == 1`. |
| src/pd.rs:177:34 | `%` to `+` | `(o + 4 + 1) % 4 == (o % 4 + 1) % 4`, and `o < 4 * MAX_CROSSINGS` cannot overflow `u16`. |
| src/pd.rs:216:14 | `%` to `+` | A head at position 2 puts the tail of the next edge at position 0, which the kept `tail % 4 == 0` test rejects on the next step, or at step 1 when that next edge is `m`. |
| src/pd.rs:216:31 | `%` to `+` | A tail at position 0 means the previous edge has its head at position 2, which the kept `h % 4 == 2` test rejects before the walk can return to `m`. |
| src/pd.rs:219:42 | `%` to `+` | `(h + 4 + 2) % 4 == (h % 4 + 2) % 4`, and `h < 4 * MAX_CROSSINGS` cannot overflow `u16`. |
| src/pd.rs:228:29 | `>` to `==` | `e2 == e + 1` makes `k` at most the number of edges `2n`, and the step where `k` reaches `2n` returns at `e2 == m` first. |
| src/pd.rs:228:29 | `>` to `>=` | The same fact: `k == 2n` occurs only on the step that returns at `e2 == m`. |
| src/pd.rs:243:42 | `%` to `+` | `(h + 4 + 2) % 4 == (h % 4 + 2) % 4`, as at line 219. |
| src/pd.rs:807:23 | `\|\|` to `&&` | An id 0 that is only incoming leaves `next[0] != 0` with `outs[0]` false, and an id `i` with out 0 leaves `next[i] == 0` with `outs[i]` true, so the final `same` test returns `None`. |
| src/pd.rs:807:33 | `\|\|` to `&&` | `i == 0` is still rejected; an out 0 or a repeated incoming id leaves fewer set `next` slots than set `outs` slots, so the final `same` test returns `None`. |
| src/poly.rs:421:27 | `\|\|` to `&&` | With one zero factor the loop adds nothing and `used = 0 + len - 1` gives an empty zero slice, which `build` makes zero. |
| src/poly.rs:432:41 | `-` to `/` | The longer slice adds one trailing zero, which `build` removes, and `len + len <= 2 * LAURENT_TERMS = WIDE`, so `get` does not fail. |

## Open mutant

| Location | Mutation | Note |
|---|---|---|
| src/moves.rs:90:39 | `+` to `-` | Labels 127 and 128 have no slot; the count changes only when both are in one Seifert circle. They are consecutive edges, so in a braid closure they are always on different circles; a kill needs a 64-crossing diagram that is not a braid closure, which this row did not build. |

## Timeouts (test run over 120 seconds)

| Location | Mutation | Iteration limit |
|---|---|---|
| src/alexander.rs:87:20 | `>` to `>=` | None: `exponent` is a `u128`, always `>= 0`, so `inverse` loops forever. |
| src/colorings.rs:302:15 | `>` to `==` | None: with `exp == 0` the body keeps `exp` at 0. |
| src/colorings.rs:302:15 | `>` to `>=` | None: a `u32` is always `>= 0`. |
| src/colorings.rs:409:21 | `>` to `>=` | None: at `remaining == 1` the shortcut sets `prime = 1`, and `while remaining % 1 == 0` divides by 1 forever. |
| src/colorings.rs:414:25 | `%` to `+` | None: the inner loop never runs, so `remaining` stays above 1 and `prime` counts up. |
| src/colorings.rs:414:25 | `%` to `/` | None: the inner loop test does not follow divisibility, so `remaining` can stay above 1. |
| src/colorings.rs:414:33 | `==` to `!=` | None: the inner loop divides by non-divisors, and `remaining` can stay above 1. |
| src/colorings.rs:429:15 | `+=` to `*=` | None: `prime *= 1` never changes `prime`. |
| src/colorings.rs:429:15 | `+=` to `-=` | None: `prime` goes from 2 to 1, and `while remaining % 1 == 0` divides by 1 forever. |
| src/colorings.rs:481:14 | `+=` to `*=` | None: `rank` stays 0, so `rank < min` stays true. |
| src/dehornoy.rs:52:5 | `find_handle` returns `Some((0, 0))` | None: the `loop` of `reduce_buf` stops only when `find_handle` returns `None`. |
| src/dehornoy.rs:52:5 | returns `Some((0, 1))` | None, for the same reason. |
| src/dehornoy.rs:52:5 | returns `Some((1, 0))` | None, for the same reason. |
| src/dehornoy.rs:52:5 | returns `Some((1, 1))` | None, for the same reason. |
| src/dehornoy.rs:100:29 | `+` to `-` | None: the `loop` of `reduce_buf` has no step limit, and the changed copy can keep the handle. |
| src/moves.rs:148:35 | `==` to `!=` | None: at a root `label = parent_of` keeps the same label forever. |
| src/pd.rs:191:31 | `==` to `!=` | None: the `find` closure of `pieces` keeps the same root forever. |
| src/pd.rs:243:28 | `/` to `%` | Yes for `assign`: each pass fills a `NONE` slot of `head`, so at most `MAX_EDGES + 1` passes; the timeout is in a later loop. |
| src/pd.rs:243:33 | `*` to `+` | Yes for `assign`, for the same reason. |
| src/pd.rs:593:70 | `<<` to `>>` | `next_edge` has no loop; the timeout is in a caller that walks edges until it returns to the start. |
| src/pd.rs:597:54 | `-` to `/` | `next_edge` has no loop; the same caller walk. |

Loops that can run with no limit when one line changes: `src/alexander.rs` `inverse`; `src/colorings.rs`
`mod_pow`, `coloring_mod` and `kernel_exponent`; `src/dehornoy.rs` `reduce_buf`; `src/moves.rs`
`find`; `src/pd.rs` `pieces`.
