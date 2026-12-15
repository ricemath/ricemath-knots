Mutants not caught before this row: 28; killed by this row: 3; listed as equivalent: 15; open (not killed, no equivalence proof): 10.

cargo-mutants 27.1.0 is installed, but the full run was not allowed in the session that wrote this file. Each result below comes from a hand mutation: one operator changed at the named place, `cargo test --test mutants_15_pd_alexander` run, the change undone. The final cargo-mutants run still has to be done by the owner.

## Killed by `tests/mutants_15_pd_alexander.rs`

| Location | Mutation | Test |
|---|---|---|
| src/pd.rs:807 `successors` col 23 and col 33 | `\|\|` to `&&` | `from_oriented_rejects_bad_roles` |
| src/poly.rs:421 `LaurentPoly::checked_mul` | `\|\|` to `&&` | `laurent_mul_edges` |

(The `pd.rs:593` and `pd.rs:597` timeout mutants were also killed by `next_edge_walks_components`.)

## Equivalent (reason checked in the code, not by a cargo-mutants run)

| Location | Mutation | Reason |
|---|---|---|
| src/alexander.rs:68 | `-` to `+`, `-` to `/` in `MINOR` | `alexander_polynomial` refuses more than `MAX_ALEXANDER_CROSSINGS` crossings first, so a larger matrix array is never read. |
| src/alexander.rs:122 | `k + 1` to `k * 1` in `determinant` | Row `k` is not read again after step `k`; the product is already in `result`. |
| src/alexander.rs:246 | `%` to `+` | `lift` reduces its argument with `value % P` before it uses it. |
| src/alexander.rs:268 | `last - first` to `last + first` | Both have the same parity. |
| src/alexander.rs:274 | `take(last - first + 1)` to `take(last + first + 1)` | The extra entries are after `last`, so they are zero and `out` is already zero there. |
| src/colorings.rs:317 | `>` to `>=` in `checked_pow` | With `exp == 0` the loop body reaches `if exp == 0 { break }` with no other effect. |
| src/colorings.rs:410 | `*` to `+`, `*` to `/` in `prime * prime > remaining` | The test only skips ahead to `prime = remaining`; the smaller primes are divided out first, so a composite never divides and the result is the same. |
| src/colorings.rs:445 | `<` to `<=` | At `rank == min(crossings, width)` the pivot search range is empty, so the loop breaks at once. |
| src/colorings.rs:464 | `skip(rank + 1)` to `skip(rank * 1)` | Row `rank` is cleared or never read again after this step. |
| src/colorings.rs:476 | `skip(rank + 1)` to `skip(rank * 1)` | The cell `(rank, rank)` is not read after `total += v`. |
| src/dehornoy.rs:275 | `*l > 0` to `*l >= 0` | A `BraidWord` letter is never 0 (`zero_letter_is_refused`). |
| src/dehornoy.rs:326 | `letter > 0` to `letter >= 0` | The same: no letter is 0. |
| src/moves.rs:142 | `&&` to `\|\|` | Each edge has two ends, so `under + over == 2`; `under == 1` holds exactly when `over == 1`. |

## Open (hand mutation survives; no proof of equality written)

| Location | Mutation |
|---|---|
| src/moves.rs:90 | `+` to `*`, `+` to `-` (`MAX_LABEL + 1`) |
| src/pd.rs:177 | `%` to `+` |
| src/pd.rs:216 | `%` to `+` (col 14, col 31) |
| src/pd.rs:219 | `%` to `+` |
| src/pd.rs:228 | `>` to `==`, `>` to `>=` |
| src/pd.rs:243 | `%` to `+` |
| src/poly.rs:432 | `-` to `/` (probably equal: `build` may trim trailing zeros; not checked) |

## Timeout mutants (21)

Not run in this session. From reading the code: in `mod_pow` (src/colorings.rs:302) the change of `exp > 0` to `exp >= 0` has no limit: `exp` stays 0 and the loop has no `break`. That location is written in the answer of the row; the code is not changed here. For the other timeout lines the loop limit was not checked.
