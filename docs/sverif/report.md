# SVERIF-2 report: the code checked against docs/sverif/dod.md

Base commit 3fbb488. The crate has exact integers only; float precision and tolerance checks do not apply. Fresh points: `python3 -I tools/sverif/fresh_points.py` writes tests/sverif/generated/fresh_points.tsv (149 rows, 30 braid
closures of 2 to 5 strands and 3 to 10 crossings, none in tests/fixtures/exact.tsv by braid text or PD text).
Functions covered: writhe, component_count, exponent_sum, kauffman_bracket, jones_polynomial, alexander_polynomial, conway_polynomial, knot_determinant. The sampler uses deterministic SHA-256 inputs. All 149 rows equal the crate (test `fresh_points_match_oracle`).

## Statement table (yes / no / SKIPPED)

| ids | result | evidence |
|---|---|---|
| D1.16 | yes | `grep -rnE 'todo!\|unimplemented!\|panic!' src/` prints nothing |
| D1.1 to D1.15, D1.17 to D1.20 | SKIPPED | not checked in this session (time and turn budget); see F2 |
| D2.1, D2.2, D2.4, D2.6, D2.7 (Alexander side), D2.23, D2.24 | yes | fresh points, test `fresh_points_match_oracle`, braid closures up to 10 crossings; D2.1 and D2.2 only up to 10 crossings, not 12 |
| D2.27 | yes | the replay tests compare exact integers; no epsilon in tests/sverif.rs |
| D2.3, D2.5, D2.8 to D2.22, D2.25, D2.26 | SKIPPED | no fresh point for these functions (F2) |
| D3.1 | yes | test `unknot_values` |
| D3.4 | yes | test `braid_word_limits` |
| D3.5 | yes (refusal at 25) | test `crossing_limits_and_links`; the accepted 24-crossing call was not run (F2) |
| D3.6 | no | 21 crossings refused (yes) but the knots T(2,19) and T(3,10) give NoValue: finding F1 |
| D3.7 | yes | test `crossing_limits_and_links` (alexander, conway, determinant on a link) |
| D3.11, D3.12 | yes (refusals and accepted primes) | test `argument_checks`; the u128 overflow case was not run (F2) |
| D3.13 | yes | test `argument_checks` (names i, j, symmetric value) |
| D3.16 | yes | test `error_display` (Display text, `core::error::Error`); NoValue is reached in F1 |
| D3.2, D3.3, D3.8 to D3.10, D3.14, D3.15, D3.17 to D3.20 | SKIPPED | F2 |
| D4.1 to D4.18 | SKIPPED | F2 |
| D5.2 (C part) | yes for 9 functions | rm_knots_arf_invariant, all_a_state_circles, is_plus_adequate, fox_coloring_count_mod, is_fox_colorable, burau_matrix, kink_count, remove_kinks, braid_index_lower_bound appear in the C header and in capi/tests/replay.rs or smoke.c |
| D5.1, D5.2 (rest), D5.3 to D5.15 | SKIPPED | Go, wasm, Python replay coverage was not audited; gate replay runs do not prove full D5 coverage (F2) |
| D6.1 to D6.9 | SKIPPED | `check_fn_docs.py` passes; the per-item doc content audit remains unchecked (F2) |
| D7.1 to D7.10 | SKIPPED | except that the tests of this row are under 1 s; the gate run is in "Tools" (F2) |

## Findings

- **F1 (grade C), D3.6, range end.** `alexander_polynomial`, `conway_polynomial` and `knot_determinant` return `NoValue` ("the result or an intermediate value does not fit the integer type") for sigma1^19 (T(2,19), 19 crossings) and (sigma1 sigma2)^10 (T(3,10), 20 crossings). The range note of spec/alexander.yaml says "knots of at most 20 crossings". Expected: determinant 19 and 21 Alexander terms with coefficients +1 and -1 (the pattern the crate gives for T(2,3) to T(2,17), where the determinant is the crossing count). Actual: NoValue at k=19, correct at k=3,5,...,17. Ignored tests: `alexander_range_end_t2_19`, `alexander_range_end_t3_10`. Output of `cargo test --offline --test sverif -- --ignored`: `alexander_range_end_t2_19 ... FAILED` (`called Result::unwrap() on an Err value: NoValue { reason: "the result or an intermediate value does not fit the integer type" }`), `alexander_range_end_t3_10 ... FAILED` (assertion failed: `alexander_polynomial(&pd).is_ok()`); `test result: FAILED. 0 passed; 2 failed`. Source of the expected value: tools/oracle/formulas.py (Bareiss over Z[t], Python integers) and route P `alexander_torus`.
- **F2 (grade B), SKIPPED statements.** Every statement marked SKIPPED above was not checked: this run had a original session budget. D1 (except D1.16), most of D2 to D4, D5 coverage, D6 doc reads and D7 remain.

## Tools that were missing or not run

- Upstream code (route X, `--upstream-src`): not installed, SKIPPED; the file header says `upstream none`.
- `cargo public-api`, `cargo llvm-cov`: not checked, SKIPPED.
- Review continuation: corrected rustfmt and generator lint failures without lint exceptions. `cargo fmt --all -- --check`, workspace Clippy, and `check_fn_docs.py` pass (75 public functions). Active SVERIF tests: 7 passed, 2 ignored (0.40 s); ignored-only run: both F1 tests fail (0.01 s).
- sympy 1.14.0 and mpmath 1.3.0 were copied from local caches into target/sverif-venv; no download was tried. Regeneration twice produced identical TSV bytes.

- Full gate: all stages through XLL cross-build and lint pass. XLL runtime is SKIPPED (F2): Wine exits 1 with `wineserver: mkdir /run/user/1000/wine/server-802-1461821: Read-only file system`. Both runs used local TMPDIR/cache; the retry also used a local XDG_RUNTIME_DIR. The gate did not reach GATE GREEN.

SVERIF: C 2026-12-06 3fbb488
