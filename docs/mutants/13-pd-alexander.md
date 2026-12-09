Mutants not caught before this row: 31; killed by this row: 3; listed as equivalent: 28.

# Mutants of pd.rs, alexander.rs, colorings.rs, moves.rs, dehornoy.rs and poly.rs (row 13)

Method: `cargo mutants` was not permitted in the session that wrote this file, so each of the 31
listed mutants was applied alone at its line and column, `cargo test --offline` was run, and the
change was undone. 3 mutants failed a test and 28 passed all tests. The mutation tool was not run
again, so this file covers the listed mutants only. The timeout mutants were read, not run.

## Killed

| Location | Mutation | Test |
|---|---|---|
| src/alexander.rs:82:16 | `%` to `+` | `alexander::mutant_tests::residue_helpers_accept_unreduced_operands` |
| src/alexander.rs:86:55 | `%` to `+` | `alexander::mutant_tests::residue_helpers_accept_unreduced_operands` |
| src/colorings.rs:307:16 | `>` to `>=` | `colorings::mutant_tests::prime_powers_and_valuations` |

The public functions give these helpers reduced operands only, so the tests call the helpers.

## Equivalent mutants

Equal means equal for every value that the callers can pass. For the dart arithmetic of `pd.rs`
(lines 177, 219 and 243) only a number that is no dart of any diagram (near `u16::MAX`) would differ.

| Location | Mutation | Why it is equal |
|---|---|---|
| src/alexander.rs:68:46 | `-` to `+` | `MINOR` only sizes the buffer, and `determinant` reads only the first `size <= 19` rows and columns. |
| src/alexander.rs:68:46 | `-` to `/` | `20 / 1 = 20` gives one unused row and column. |
| src/alexander.rs:122:56 | `+` to `*` | Row `k` is then cleared too, but `top` is a copy made before, and later steps read rows after `k` only. |
| src/alexander.rs:246:51 | `%` to `+` | The cell stays congruent modulo `P` and below `3 P`, and `mul`, `sub` and `lift` accept it. |
| src/alexander.rs:268:40 | `-` to `+` | `last + first` and `last - first` have the same parity. |
| src/alexander.rs:274:56 | `-` to `+` | The items after `last` are zeros, `out` starts as zeros, and `zip` stops at the end of `out`. |
| src/colorings.rs:317:15 | `>` to `>=` | With `exp == 0` the body multiplies nothing and leaves at `if exp == 0`. |
| src/colorings.rs:410:18 | `*` to `+` | When `prime + prime > remaining` and no factor is below `prime`, `remaining` is prime, so `prime = remaining` is correct. |
| src/colorings.rs:410:18 | `*` to `/` | `1 > remaining` is false in the loop, so `prime` counts up to each factor with the same result. |
| src/colorings.rs:445:16 | `<` to `<=` | In the extra pass the row range or the column range is empty, so `pivot` is `None` and the loop breaks. |
| src/colorings.rs:464:75 | `+` to `*` | The pivot row clears itself, but `pivot_row` is a copy, `v` is already read, and later passes skip that row. |
| src/colorings.rs:476:64 | `+` to `*` | It also clears the pivot cell, which is not read again because `v` is already read. |
| src/dehornoy.rs:275:36 | `>` to `>=` | `BraidWord` has no letter 0. |
| src/dehornoy.rs:326:51 | `>` to `>=` | `BraidWord` has no letter 0. |
| src/moves.rs:90:39 | `+` to `*` | Only label 128 loses its slot; each label starts one `unite`, so its circle loses at most one link of a cycle and stays connected. |
| src/moves.rs:90:39 | `+` to `-` | Labels 127 and 128 are consecutive edges of one component, and `check_planar` makes the diagram planar, where no crossing joins a Seifert circle to itself; so each circle holds at most one of them and the reason of the row above applies. |
| src/moves.rs:142:57 | `&&` to `\|\|` | A valid code has each label at two positions, so `under == 1` holds exactly when `over == 1`. |
| src/pd.rs:177:34 | `%` to `+` | `(o + 4 + 1) % 4 == (o % 4 + 1) % 4`. |
| src/pd.rs:216:14 | `%` to `+` | A head at position 2 puts the tail of the next edge at position 0, which the `tail % 4 == 0` test or the label test rejects. |
| src/pd.rs:216:31 | `%` to `+` | A later tail at position 0 follows a head at position 2, already rejected, and a first one returns to `m` only through such a head. |
| src/pd.rs:219:42 | `%` to `+` | `(h + 4 + 2) % 4 == (h % 4 + 2) % 4`. |
| src/pd.rs:228:29 | `>` to `==` | When `e2 == e + 1` and `e2 != m`, `k = e - m + 1` is below `2 n`, so the second test is never true alone. |
| src/pd.rs:228:29 | `>` to `>=` | The same bound on `k`. |
| src/pd.rs:243:42 | `%` to `+` | `(h + 4 + 2) % 4 == (h % 4 + 2) % 4`. |
| src/pd.rs:807:23 | `\|\|` to `&&` | An id 0 that gets through leaves fewer nonzero `next` slots than set `outs` slots, so the final test returns `None`. |
| src/pd.rs:807:33 | `\|\|` to `&&` | An out id 0 or a repeated incoming id leaves the same shortage, so the final test returns `None`. |
| src/poly.rs:421:27 | `\|\|` to `&&` | With one zero factor the loops add nothing, and `build` returns zero for a slice of zeros. |
| src/poly.rs:432:41 | `-` to `/` | The slice gets one more trailing zero, which `build` removes before its length and exponent checks. |

## Timeouts (test run over 120 seconds)

| Location | Mutation | Iteration limit |
|---|---|---|
| src/alexander.rs:87:20 | `>` to `>=` | None: the unsigned `exponent` is always `>= 0`. |
| src/colorings.rs:302:15 | `>` to `==` | None: with `exp == 0` the body keeps `exp` at 0. |
| src/colorings.rs:302:15 | `>` to `>=` | None: the unsigned `exp` is always `>= 0`. |
| src/colorings.rs:414:25 | `%` to `+` | None: the inner loop never runs, so `remaining` stays above 1. |
| src/colorings.rs:414:25 | `%` to `/` | None: the test no longer follows divisibility, so `remaining` can stay above 1. |
| src/colorings.rs:414:33 | `==` to `!=` | None: the inner loop divides by non-divisors, and `remaining` can stay above 1. |
| src/colorings.rs:429:15 | `+=` to `*=` | None: `prime *= 1` never changes `prime`. |
| src/colorings.rs:481:14 | `+=` to `*=` | None: `rank` stays 0 and the pivot cell stays nonzero. |
| src/dehornoy.rs:52:5 | `find_handle` returns `Some((0, 0))` | None: `reduce_buf` stops only when `find_handle` returns `None`. |
| src/dehornoy.rs:52:5 | returns `Some((0, 1))` | None, for the same reason. |
| src/dehornoy.rs:52:5 | returns `Some((1, 0))` | None, for the same reason. |
| src/dehornoy.rs:52:5 | returns `Some((1, 1))` | None, for the same reason. |
| src/dehornoy.rs:100:29 | `+` to `-` | None: `reduce_buf` has no pass limit, and the word can keep its length and its handle. |
| src/moves.rs:148:35 | `==` to `!=` | None: at a root, `find` keeps the same label. |
| src/pd.rs:191:31 | `==` to `!=` | None: at a root, the `find` closure of `pieces` keeps the same index. |
| src/pd.rs:243:28 | `/` to `%` | Yes in `assign`: each pass fills one empty slot of `head`; the long run is outside it and was not traced. |
| src/pd.rs:243:33 | `*` to `+` | Yes in `assign`, for the same reason. |
| src/pd.rs:593:70 | `<<` to `>>` | `next_edge` has no loop, but the `loop` of `arcs` in `src/alexander.rs` that calls it has no limit. |
| src/pd.rs:597:54 | `-` to `/` | The same as the row above. |
