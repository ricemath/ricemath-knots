# SVERIF report: the code checked against docs/sverif/dod.md

First check (SVERIF-2) at base commit 3fbb488; recheck 1 (KNOTS-SVERIF-4-RECHECK-1) at base commit af99186, after the fix rows KNOTS-SVERIF-FIX-1-ALEXANDER-RANGE-END and KNOTS-SVERIF-FIX-2-UNCHECKED-STATEMENTS. The crate has exact integers only; float precision and tolerance checks do not apply.
Fresh points: `python3 -I tools/sverif/fresh_points.py` writes tests/sverif/generated/fresh_points.tsv (804 rows for 31 functions since fix R2-3, braid closures of 2 to 5 strands, none in tests/fixtures/exact.tsv by braid text or PD text). The sampler uses deterministic SHA-256 inputs. The TSV was not regenerated in recheck 1 (no generator change); mpmath 1.3.0 imports with `python3 -I`.

## Statement table (yes / no / SKIPPED)

| ids | result | evidence |
|---|---|---|
| D1.16 | yes | `grep -rnE 'todo!\|unimplemented!\|panic!' src/` prints nothing |
| D1.1 to D1.15, D1.17 to D1.20 | SKIPPED | reason: source, licence and file-set statements that need a reading audit, not a test (F2) |
| D2.1, D2.2, D2.4, D2.6, D2.7 (Alexander side), D2.23, D2.24 | yes | fresh points, test `fresh_points_match_oracle`; D2.1 and D2.2 only up to 10 crossings, not 12 |
| D2.27 | yes | the replay tests compare exact integers; no epsilon in tests/sverif.rs |
| D2.3, D2.5, D2.8 to D2.22, D2.25, D2.26 | yes for 31 functions | 804 fresh rows for 31 functions (each at least 8 rows), all equal to the crate (test `fresh_points_match_oracle`); test `fresh_points_cover_spec_functions`; `NOT_COVERED` is empty. Fix R2-3: tools/sverif/fresh_points.py computes all_a_state_circles, all_b_state_circles, is_plus_adequate, is_minus_adequate (label union-find), is_fox_colorable (n = 4, 6, 9; integer diagonal form of the Fox matrix, count > n), burau_matrix (block products over Z[t, t^-1]), braid_index_lower_bound (v-span of formulas.homfly_skein, up to 10 crossings), kink_count and remove_kinks (first kink smoothed, relabel) from the spec formulas, not from the crate; two runs give the same bytes |
| D3.1 | yes | test `unknot_values` |
| D3.2 | yes | recheck 1, test `crossing_count_limits`: `PdCode::new` accepts the 64 tuples of a 64-crossing closure and refuses 65 with `InvalidInput` name `crossings` |
| D3.4 | yes | test `braid_word_limits` |
| D3.5 | yes | refusal at 25: test `crossing_limits_and_links`; fix row R2-1, test `bracket_accepts_24_crossings`: `kauffman_bracket` of the 24-crossing closure 2:1^24 returns Ok in 0.3 ms (debug build); `kauffman_bracket` and `jones_polynomial` refuse 25 with name `pd` |
| D3.6 | yes | recheck 1: tests `alexander_range_end_t2_19` and `alexander_range_end_t3_10` run (not ignored) and pass; 21 crossings refused (test `crossing_limits_and_links`). F1 closed |
| D3.7 | yes | test `crossing_limits_and_links` (alexander, conway, determinant on a link) |
| D3.11, D3.12 | yes | refusals and accepted primes: test `argument_checks`; fix row R2-1, test `coloring_count_overflow`: nine split Hopf links (18 components) give `NoValue` for `fox_coloring_count` at p = 65521 and for `fox_coloring_count_mod` at n = 65535 |
| D3.13 | yes | test `argument_checks` (names i, j, symmetric value) |
| D3.14 | yes | fresh points of 31 functions, test `fresh_points_match_oracle` |
| D3.16 | yes | test `error_display` (Display text, `core::error::Error`); NoValue reachable, see F1 history |
| D3.18 | yes | recheck 1: `grep -rn 'f32\|f64' src/` prints nothing |
| D3.19 | yes | recheck 1, test `crossing_count_limits`: mirror, seifert_circle_count, is_alternating and kink_count of a 64-crossing closure return without error |
| D3.20 | yes | 16 strands, 64 letters: recheck 1, test `crossing_count_limits`; fix row R2-1, test `closure_needs_every_strand`: 4:1,1 and 4:2 are refused with `InvalidInput` name `b`; 4:1,3 and 4:1,2,3 are accepted |
| D3.3 | yes | fix row R2-1, test `pd_code_malformed`: label 0, label above 2n, label three times, labels not consecutive (trefoil closure with labels 1 and 3 exchanged; reason: orientation not defined), and two non-planar codes all give `InvalidInput` name `crossings` |
| D3.8 | yes | fix row R2-1, test `homfly_limits`: `homfly_polynomial` and `braid_index_lower_bound` refuse 21 crossings with name `pd`; ten split Hopf links (20 crossings, z exponent below -12) give `NoValue` for both |
| D3.9 | yes (reduced word above 64) | fix row R2-1, test `handle_reduce_long_result`: the fresh 64-letter word 5:2,(3,4)x31,-2 gives `NoValue`. The 4096 work-letter limit has no separate test (no word of at most 64 letters that passes it was built) |
| D3.10 | yes (refusals) | fix row R2-1, test `burau_limits`: 1 and 17 strands refused at `BraidWord::new`; an `out` of 8 entries for 3 strands gives name `out`; 3:(1,-2)x32 and 2:1^64 return Ok. No 64-letter word reaches the term capacity or an i64 overflow, so that `NoValue` path has no test |
| D3.15 | yes (overflow is NoValue) | fix row R2-1, test `coloring_count_overflow`: a count above u128 gives `NoValue`, not a wrapped value; test `homfly_limits`: an exponent outside the `Poly2` window gives `NoValue`. No diagram in the ranges with an i64 coefficient overflow was found |
| D3.17 | yes | fix row R2-1, test `error_names_listed`: 14 refusals from 12 functions give only names of the PLAN.md C3 list or argument names (`out`) |
| D4.2, D4.3, D4.12 | yes | recheck 1, test `mirror_and_alexander_properties` on every distinct fresh braid word: Delta(1) = 1, symmetric exponents and coefficients, Alexander(mirror) = Alexander, writhe(mirror) = -writhe |
| D4.7, D4.8 | yes | recheck 1, test `braid_relation_properties`: far commutation, the braid relation, s s^-1 trivial, a non-relation refused; handle_reduce idempotent, is_trivial_braid iff empty reduction, w w^-1 trivial on fresh words |
| D4.11 | yes (p = 3, 5, 7) | recheck 1, test `coloring_and_kink_properties` |
| D4.14 | yes (kink-free, crossings not increased) | recheck 1, test `coloring_and_kink_properties`; the second value of remove_kinks is the split-circle count (spec/kinks.yaml), so "the stated removed count" of dod.md has no value to compare |
| D4.18 | yes (no_std build) | recheck 1: `cargo build --offline --no-default-features` finishes; allocation freedom is not checked separately |
| D4.1, D4.4 to D4.6, D4.9, D4.10, D4.13, D4.15 to D4.17 | SKIPPED | reason: no property test yet; out of the turn budget of recheck 1 (F2) |
| D5.2 (C part) | yes for 9 functions | rm_knots_arf_invariant, all_a_state_circles, is_plus_adequate, fox_coloring_count_mod, is_fox_colorable, burau_matrix, kink_count, remove_kinks, braid_index_lower_bound appear in the C header and in capi/tests/replay.rs or smoke.c |
| D5.1, D5.2 (rest), D5.3 to D5.15 | no (replay coverage): F3 | the replays of capi, go, python, wasm and perl read tests/fixtures/exact.tsv, which holds rows of 20 functions only. Functions no binding replay covers: arf_invariant, all_a_state_circles, all_b_state_circles, is_plus_adequate, is_minus_adequate, fox_coloring_count_mod, is_fox_colorable, burau_matrix, braid_index_lower_bound, kink_count, remove_kinks; no replay covers an error of these 11 functions. Recheck 1: no change on the base (binding folders are outside the file set of the fix rows) |
| D6.1 to D6.9 | SKIPPED | `python3 -I tools/lint/check_fn_docs.py` passes; reason: the per-item doc content needs a reading audit, not a test (F2) |
| D7.2 | yes | recheck 1: tests/fixtures/exact.tsv has 20 functions and 1853 rows (`cut -f1`, comment and header lines left out) |
| D7.3, D7.4 | yes | recheck 1: `grep -rnE 'epsilon\|approx' tests/` and `grep -rn '#\[ignore' tests/ capi/tests` print nothing |
| D7.8 | yes | recheck 1: `cargo test --offline --test sverif`: 14 passed, 0 ignored, 0.18 s |
| D7.7 | SKIPPED | recheck 1: the gate run was not allowed in the permission mode of the session; see Tools (F2) |
| D7.1, D7.5, D7.6, D7.9, D7.10 | SKIPPED | reason: generator, mutation-report and sample reads not done; out of the turn budget of recheck 1 (F2) |

## Findings

- **F1 (grade C), D3.6, range end: closed in recheck 1.** Evidence: KNOTS-SVERIF-FIX-1 (merged head f122eb1) removed the ignore attributes; `cargo test --offline --test sverif` at the head of recheck 1: `alexander_range_end_t2_19 ... ok`, `alexander_range_end_t3_10 ... ok`, `test result: ok. 14 passed; 0 failed; 0 ignored`. The test checks determinant 19 and 19 alternating terms +1, -1 from t^-9 to t^9 for T(2,19) (the first report said 21 terms; 19 is right for degree 18 = 2g); T(3,10) gives a symmetric Alexander value with Delta(1) = 1, and conway and determinant are Ok.
- **F2 (grade B), SKIPPED statements: still open.** Recheck 1 closed D3.2, D3.18, D3.19, D3.20 (part), D4.2, D4.3, D4.7, D4.8, D4.11, D4.12, D4.14, D4.18, D7.2, D7.3, D7.4 and D7.8. Fix R2-3 closed the 9 functions of D2 (fresh rows). Fix row R2-1 closed the D3 part: D3.3, D3.5, D3.8 to D3.12, D3.15, D3.17 and D3.20 (each row names the limits that were not reached). Still SKIPPED: D1 (except D1.16), D4.1, D4.4 to D4.6, D4.9, D4.10, D4.13, D4.15 to D4.17, D6, D7.1, D7.5 to D7.7, D7.9, D7.10. No ignored test belongs to F2.
- **F3 (grade B), D5 binding replay coverage: open.** Recorded as `no` in the first check without a finding id; recheck 1 gives it an id. No binding replay covers the 11 functions named in the D5 row. No ignored test belongs to F3 (the replays are in the binding folders).
- No new code fault: every new recheck-1 test passes on the base code. Fix row R2-1: the 8 new D3 tests pass on the base code (`cargo test --offline --test sverif`: 22 passed, 0 ignored, 0.22 s); no new finding. `tools/gate.sh` was not run in this row: the permission mode of the session asked for approval and it was not given.

## Tools that were missing or not run

- Upstream code (route X, `--upstream-src`): not installed, SKIPPED; the file header says `upstream none`.
- `cargo public-api`, `cargo llvm-cov`: not checked, SKIPPED.
- First check: XLL runtime SKIPPED (Wine could not make its server folder on a read-only file system); the gate did not reach GATE GREEN in that run.
- Recheck 1: `cargo fmt --all -- --check` passes. `tools/gate.sh` was not run: the permission mode of the session asked for approval of the gate command and it was not given. The gate must run in the launcher or the next row.

SVERIF: B 2026-12-07 af99186
