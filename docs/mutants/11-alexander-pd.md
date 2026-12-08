Mutants not caught before this row: 32; killed by this row: 1; listed as equivalent: 31.

# Mutants of alexander.rs, pd.rs, colorings.rs, moves.rs, dehornoy.rs and poly.rs

Killed: `src/alexander.rs` line 100 (`lift`) `>` to `>=`, by
`alexander::mutant_tests::lift_boundary_is_half_the_modulus` (`lift(P / 2)` must stay positive).

The tests in `tests/mutants_11_alexander_pd.rs` (Seifert circles of 64-crossing braid closures, under
roles of the Hopf link) were checked by hand against `moves.rs:90` (`*` and `-`) and `pd.rs:216`
col 14; they pass with those mutants too, so those mutants stay in the equivalent table below.

## Equivalent mutants

| Location | Mutation | Why the result does not change |
|---|---|---|
| alexander.rs:68 `MINOR` | `-` to `+` | `MINOR` only sizes the work matrix; `size` is at most 19, so the extra rows and columns stay unused. |
| alexander.rs:68 `MINOR` | `-` to `/` | `20 / 1 = 20` gives one more unused row and column; `size` is at most 19. |
| alexander.rs:82 `sub` | `b % P` to `b + P` | Every caller passes `b < P`, so `(a + P - b + P) % P` equals `(a + P - b) % P` and does not overflow. |
| alexander.rs:86 `inverse` | `value % P` to `value + P` | `mul` reduces modulo `P` and `(value + P)^2 < 2^124`, so every product is the same residue. |
| alexander.rs:122 `determinant` | `k + 1` to `k * 1` | The pivot row is cleared too, but rows at index `k` are never read after step `k` (`top` is a copy). |
| alexander.rs:246 `alexander_polynomial` | `% P` to `+ P` | The unreduced cell is read only by `sub`, `mul` and `lift`, and each one reduces modulo `P`. |
| alexander.rs:268 `normalize` | `last - first` to `last + first` | `last + first` and `last - first` have the same parity. |
| alexander.rs:274 `normalize` | `last - first + 1` to `last + first + 1` | Entries after `last` are zero and `out` starts as zeros; `zip` stops at 20 cells. |
| colorings.rs:307 `mod_pow` | `exp > 0` to `exp >= 0` | The extra square is never used and `base < modulus < 2^16`, so it cannot overflow. |
| colorings.rs:317 `checked_pow` | `exp > 0` to `exp >= 0` | With `exp == 0` the body does nothing and the `exp == 0` break leaves the loop. |
| colorings.rs:410 `coloring_mod` | `prime * prime` to `prime + prime` | A composite `remaining` with least factor `q >= prime` is at least `q * q >= 2 * prime`, so `prime` is set to `remaining` only when it is prime. |
| colorings.rs:410 `coloring_mod` | `prime * prime` to `prime / prime` | Trial division then runs by every integer; a composite trial value never divides because its prime factors are already removed. |
| colorings.rs:445 `kernel_exponent` | `<` to `<=` | At `rank == min(rows, width)` the pivot range is empty, so the `break` leaves with the same `rank` and `total`. |
| colorings.rs:464 `kernel_exponent` | `rank + 1` to `rank * 1` | The pivot row is reduced to zero too, but `v` is already read and that row is never read again. |
| colorings.rs:476 `kernel_exponent` | `rank + 1` to `rank * 1` | The pivot cell is set to zero as well, after `v` is read; later steps use only rows and columns after `rank`. |
| dehornoy.rs:275 `sigma_compare` | `*l > 0` to `*l >= 0` | `BraidWord` letters are never 0. |
| dehornoy.rs:326 `burau_matrix` | `letter > 0` to `letter >= 0` | `BraidWord` letters are never 0. |
| moves.rs:90 `seifert_circle_count` | `MAX_LABEL + 1` to `MAX_LABEL * 1` | A label with no slot is its own root (`find` returns it) and `unite` still links other roots to it; each circle is a cycle, so losing one link keeps it connected (checked by hand on 64 crossings). |
| moves.rs:90 `seifert_circle_count` | `MAX_LABEL + 1` to `MAX_LABEL - 1` | Same reason: labels with no slot act as fixed roots, and the circles stay connected (checked by hand on 64 crossings). |
| moves.rs:142 `is_alternating` | `&&` to `\|\|` | A valid `PdCode` uses each edge at two positions, so `under + over == 2` and one count equal to 1 forces the other. |
| pd.rs:177 `faces` | `o % 4 + 1` to `o + 4 + 1` | `(o + 5) % 4 == (o + 1) % 4`. |
| pd.rs:216 `direction` | `h % 4 == 2` to `h + 4 == 2` | A walk against an under strand also leaves from position `a`, so `tail % 4 == 0` rejects the same walk (checked by hand with the Hopf link and trefoil). |
| pd.rs:216 `direction` | `tail % 4 == 0` to `tail + 4 == 0` | The reverse case: the walk enters the crossing at position `c`, and `h % 4 == 2` rejects it. |
| pd.rs:219 `direction` | `h % 4 + 2` to `h + 4 + 2` | `(h + 6) % 4 == (h + 2) % 4`. |
| pd.rs:228 `direction` | `k > 2n` to `k == 2n` | `k` grows by 1 and labels must grow by 1 (`e2 == e + 1`), so a walk reaches `m` or fails the label test before `k` reaches `2n`. |
| pd.rs:228 `direction` | `k > 2n` to `k >= 2n` | Same reason: the guard is never the test that ends the walk. |
| pd.rs:243 `assign` | `h % 4 + 2` to `h + 4 + 2` | `(h + 6) % 4 == (h + 2) % 4`. |
| pd.rs:807 `successors` | first `\|\|` to `&&` | An id with no successor makes the final check `(next != 0) == outs` fail, because there is one fewer nonzero `next` than outgoing ids. |
| pd.rs:807 `successors` | second `\|\|` to `&&` | Same counting: an `o == 0` slot leaves an incoming id without a successor, so the final check returns `None`. |
| poly.rs:421 `checked_mul` | `\|\|` to `&&` | With one zero factor the loops write nothing and `build` returns `LaurentPoly::zero()` for all-zero input. |
| poly.rs:432 `checked_mul` | `len - 1` to `len / 1` | The extra entry `out[len_a + len_b - 1]` is never written, `len_a + len_b <= 256 = WIDE`, and `build` trims trailing zeros. |

## TIMEOUT mutants (over 120 s): is there an iteration limit?

| Location | Mutation | Iteration limit? |
|---|---|---|
| alexander.rs:87 `inverse` | `exponent > 0` to `>= 0` | No: `exponent` is `u128`, reaches 0 and stays there, so `while exponent >= 0` never ends. |
| colorings.rs:302 `mod_pow` | `>` to `==`, `>` to `>=` | No: with `exp == 0` (`>=`), or `p == 2` (`==`), `exp` stays 0 forever. |
| colorings.rs:409 `coloring_mod` | `>` to `>=` | No: at `remaining == 1` the loop sets `prime = 1` and `1 % 1 == 0` repeats forever. |
| colorings.rs:414 `coloring_mod` | `%` to `+`, `%` to `/`, `==` to `!=` | No: the inner and outer loops end only by the divisor test, and the changed test can stay true (or never true) forever. |
| colorings.rs:429 `coloring_mod` | `+=` to `*=`, `+=` to `-=` | No: `prime *= 1` keeps `prime` at 2 and `prime -= 1` lowers it to 1, so for an odd factor `remaining` never reaches 1. |
| colorings.rs:481 `kernel_exponent` | `+=` to `*=` | No: `rank` stays 0, so `rank < min(...)` stays true. |
| colorings.rs:488 `valuation` | `&&` to `\|\|` | No: `value == 0` gives `0 % prime == 0` forever. |
| dehornoy.rs:52 `find_handle` | replaced with `Some((0, 0))`, `Some((0, 1))`, `Some((1, 0))`, `Some((1, 1))` | No: `reduce_buf` loops until `find_handle` gives `None`; `MAX_WORK_LETTERS` bounds the length, not the count of passes. |
| dehornoy.rs:100 `reduce_buf` | `j + 1` to `j - 1` | No: the handle letter is copied back, the word does not shrink, and `reduce_buf` has no pass limit. |
| moves.rs:148 `find` | `==` to `!=` | No: at a root `label = parent_of` keeps the same label forever. |
| pd.rs:191 `pieces` | `==` to `!=` | No: same root case in the `find` closure. |
| pd.rs:243 `assign` | `/` to `%`, `*` to `+` | Yes: each pass fills one `NONE` slot of `head` or stops, so at most `MAX_EDGES + 1` passes; the hang is in a later walk over the wrong heads (for example `alexander.rs` `arcs`, a `loop` with no limit). |
| pd.rs:593 `PdCode::next_edge` | `<<` to `>>` | `next_edge` has no loop; wrong start bits make the `loop` in `alexander.rs` `arcs` never meet a start edge, and that loop has no limit. |
| pd.rs:597 `PdCode::next_edge` | `-` to `/` | Same: no loop in `next_edge`; the caller `arcs` loop has no limit. |
