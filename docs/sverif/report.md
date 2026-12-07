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
| D3.5 | yes (refusal at 25) | test `crossing_limits_and_links`; the accepted 24-crossing call was not run (F2) |
| D3.6 | yes | recheck 1: tests `alexander_range_end_t2_19` and `alexander_range_end_t3_10` run (not ignored) and pass; 21 crossings refused (test `crossing_limits_and_links`). F1 closed |
| D3.7 | yes | test `crossing_limits_and_links` (alexander, conway, determinant on a link) |
| D3.11, D3.12 | yes (refusals and accepted primes) | test `argument_checks`; the u128 overflow case and the mod overflow case were not run (F2) |
| D3.13 | yes | test `argument_checks` (names i, j, symmetric value) |
| D3.14 | yes | fresh points of 31 functions, test `fresh_points_match_oracle` |
| D3.16 | yes | test `error_display` (Display text, `core::error::Error`); NoValue reachable, see F1 history |
| D3.18 | yes | recheck 1: `grep -rn 'f32\|f64' src/` prints nothing |
| D3.19 | yes | recheck 1, test `crossing_count_limits`: mirror, seifert_circle_count, is_alternating and kink_count of a 64-crossing closure return without error |
| D3.20 | yes (16 strands, 64 letters) | recheck 1, test `crossing_count_limits`; the word that does not touch every strand position was not checked (F2) |
| D3.3, D3.8 to D3.10, D3.15, D3.17 | SKIPPED | reason: edge statements with no test yet; out of the turn budget of recheck 1 (F2) |
| D4.2, D4.3, D4.12 | yes | recheck 1, test `mirror_and_alexander_properties` on every distinct fresh braid word: Delta(1) = 1, symmetric exponents and coefficients, Alexander(mirror) = Alexander, writhe(mirror) = -writhe |
| D4.7, D4.8 | yes | recheck 1, test `braid_relation_properties`: far commutation, the braid relation, s s^-1 trivial, a non-relation refused; handle_reduce idempotent, is_trivial_braid iff empty reduction, w w^-1 trivial on fresh words |
| D4.11 | yes (p = 3, 5, 7) | recheck 1, test `coloring_and_kink_properties` |
| D4.14 | yes (kink-free, crossings not increased) | recheck 1, test `coloring_and_kink_properties`; the second value of remove_kinks is the split-circle count (spec/kinks.yaml), so "the stated removed count" of dod.md has no value to compare |
| D4.18 | yes (no_std build) | recheck 1: `cargo build --offline --no-default-features` finishes; allocation freedom is not checked separately |
| D4.1, D4.4 to D4.6, D4.9, D4.10, D4.13, D4.15 to D4.17 | SKIPPED | reason: no property test yet; out of the turn budget of recheck 1 (F2) |
| D5.2 (C part) | yes for 9 functions | rm_knots_arf_invariant, all_a_state_circles, is_plus_adequate, fox_coloring_count_mod, is_fox_colorable, burau_matrix, kink_count, remove_kinks, braid_index_lower_bound appear in the C header and in capi/tests/replay.rs or smoke.c |
| D5.1, D5.2 (rest), D5.3 to D5.15: capi | yes | fix row R2-4: test `replay_fresh` in capi/tests/replay.rs replays all 529 rows of tests/sverif/generated/fresh_points.tsv (22 functions, arf_invariant and fox_coloring_count_mod included) through the C API and the core; test `errors_of_functions_outside_exact` checks refused inputs of all 11 functions (bad diagrams; bad braids for burau_matrix; refused n for fox_coloring_count_mod and is_fox_colorable): core error detail, output untouched |
| D5.1, D5.2 (rest), D5.3 to D5.15: go | yes | fix row R2-4: test `TestReplayFreshPoints` in go/replay_test.go replays all 529 fresh rows (22 functions); the 11 functions and their error rows were already replayed from tests/data/*.tsv (arf, adequacy, coloring_mod, burau, braid_index, kinks) by the per-file Go replay tests |
| D5.1, D5.2 (rest), D5.3 to D5.15: python | yes | fix row R2-4: test `test_fresh_points_replay` in python/tests/test_replay.py replays all 529 fresh rows (22 functions); `test_fixture_rows_replay` already replays the rows of tests/data/*.tsv, error rows included, for all 31 functions (fixture_results of wasm/examples) |
| D5.1, D5.2 (rest), D5.3 to D5.15: wasm | no: fresh points | wasm/tests/replay.mjs replays fixture_results (exact.tsv and tests/data/*.tsv, error rows included, all 31 functions), but no wasm replay reads fresh_points.tsv yet: no fresh row of the 22 functions, arf_invariant and fox_coloring_count_mod included, is checked in wasm |
| D5.1, D5.2 (rest), D5.3 to D5.15: perl | no: fresh points and 8 functions | perl/t replays exact.tsv, tests/data/arf.tsv (arf_invariant) and tests/data/coloring_mod.tsv (fox_coloring_count_mod, is_fox_colorable); no perl replay reads fresh_points.tsv, and no perl replay covers all_a_state_circles, all_b_state_circles, is_plus_adequate, is_minus_adequate, burau_matrix, braid_index_lower_bound, kink_count, remove_kinks |
| D6.1 to D6.9 | SKIPPED | `python3 -I tools/lint/check_fn_docs.py` passes; reason: the per-item doc content needs a reading audit, not a test (F2) |
| D7.2 | yes | recheck 1: tests/fixtures/exact.tsv has 20 functions and 1853 rows (`cut -f1`, comment and header lines left out) |
| D7.3, D7.4 | yes | recheck 1: `grep -rnE 'epsilon\|approx' tests/` and `grep -rn '#\[ignore' tests/ capi/tests` print nothing |
| D7.8 | yes | recheck 1: `cargo test --offline --test sverif`: 14 passed, 0 ignored, 0.18 s |
| D7.7 | SKIPPED | recheck 1: the gate run was not allowed in the permission mode of the session; see Tools (F2) |
| D7.1, D7.5, D7.6, D7.9, D7.10 | SKIPPED | reason: generator, mutation-report and sample reads not done; out of the turn budget of recheck 1 (F2) |

## Findings

- **F1 (grade C), D3.6, range end: closed in recheck 1.** Evidence: KNOTS-SVERIF-FIX-1 (merged head f122eb1) removed the ignore attributes; `cargo test --offline --test sverif` at the head of recheck 1: `alexander_range_end_t2_19 ... ok`, `alexander_range_end_t3_10 ... ok`, `test result: ok. 14 passed; 0 failed; 0 ignored`. The test checks determinant 19 and 19 alternating terms +1, -1 from t^-9 to t^9 for T(2,19) (the first report said 21 terms; 19 is right for degree 18 = 2g); T(3,10) gives a symmetric Alexander value with Delta(1) = 1, and conway and determinant are Ok.
- **F2 (grade B), SKIPPED statements: still open.** Recheck 1 closed D3.2, D3.18, D3.19, D3.20 (part), D4.2, D4.3, D4.7, D4.8, D4.11, D4.12, D4.14, D4.18, D7.2, D7.3, D7.4 and D7.8. Fix R2-3 closed the 9 functions of D2 (fresh rows). Still SKIPPED: D1 (except D1.16), D3.3, D3.5 (accept 24), D3.8 to D3.10, D3.11 and D3.12 (overflow), D3.15, D3.17, D4.1, D4.4 to D4.6, D4.9, D4.10, D4.13, D4.15 to D4.17, D6, D7.1, D7.5 to D7.7, D7.9, D7.10. No ignored test belongs to F2.
- **F3 (grade B), D5 binding replay coverage: partly closed by fix row R2-4.** capi, go and python now replay every fresh row; capi checks an error of each of the 11 functions. Still open: wasm reads no fresh points; perl reads no fresh points and does not replay 8 of the 11 functions (named in the perl D5 row). Recheck 1 gave it the id F3 (the first check recorded `no` without an id). No ignored test belongs to F3 (the replays are in the binding folders). The first report missed that go, python and wasm already replayed tests/data/*.tsv.
- No new code fault: every new recheck-1 test passes on the base code.

## Tools that were missing or not run

- Upstream code (route X, `--upstream-src`): not installed, SKIPPED; the file header says `upstream none`.
- `cargo public-api`, `cargo llvm-cov`: not checked, SKIPPED.
- First check: XLL runtime SKIPPED (Wine could not make its server folder on a read-only file system); the gate did not reach GATE GREEN in that run.
- Recheck 1: `cargo fmt --all -- --check` passes. `tools/gate.sh` was not run: the permission mode of the session asked for approval of the gate command and it was not given. The gate must run in the launcher or the next row.

SVERIF: B 2026-12-07 af99186
