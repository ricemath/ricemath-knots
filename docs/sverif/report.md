# SVERIF report: the code checked against docs/sverif/dod.md

First check (SVERIF-2) at base commit 3fbb488; recheck 1 (KNOTS-SVERIF-4-RECHECK-1) at base commit af99186, after the fix rows KNOTS-SVERIF-FIX-1-ALEXANDER-RANGE-END and KNOTS-SVERIF-FIX-2-UNCHECKED-STATEMENTS. The crate has exact integers only; float precision and tolerance checks do not apply.
Fresh points: `python3 -I tools/sverif/fresh_points.py` writes tests/sverif/generated/fresh_points.tsv (529 rows for 22 functions, braid closures of 2 to 5 strands, none in tests/fixtures/exact.tsv by braid text or PD text). The sampler uses deterministic SHA-256 inputs. The TSV was not regenerated in recheck 1 (no generator change); mpmath 1.3.0 imports with `python3 -I`.

## Statement table (yes / no / SKIPPED)

| ids | result | evidence |
|---|---|---|
| D1.16 | yes | `grep -rnE 'todo!\|unimplemented!\|panic!' src/` prints nothing |
| D1.1 to D1.8, D1.10, D1.11 | yes | reading audit (KNOTS-SVERIF-FIX-R2-5): `grep -rn 'pub fn' src/` finds component_count, writhe, linking_number (src/diagram.rs:30, 55, 86); braid_closure, exponent_sum (src/braids.rs:46, 136); kauffman_bracket, jones_polynomial, all_a_state_circles, all_b_state_circles, is_plus_adequate, is_minus_adequate (src/bracket.rs:167, 240, 303, 318, 333, 348); alexander_polynomial, conway_polynomial, knot_determinant, arf_invariant (src/alexander.rs:209, 313, 359, 386); homfly_polynomial, braid_index_lower_bound (src/homfly.rs:106, 151); handle_reduce, is_trivial_braid, braids_equal, sigma_compare (src/dehornoy.rs:153, 191, 233, 268); fox_coloring_count, is_tricolorable, fox_coloring_count_mod, is_fox_colorable (src/colorings.rs:83, 117, 374, 400); mirror, seifert_circle_count, is_alternating, kink_count, remove_kinks (src/moves.rs:49, 85, 131, 208, 243) |
| D1.9 | yes (code); doc finding on PLAN.md | burau_matrix at src/dehornoy.rs:311, spec/burau.yaml `status: implemented`; PLAN.md:50-51 still lists "the Burau and Lawrence-Krammer representations as functions" under "Later, not in 0.1" |
| D1.12 | yes | src/lib.rs:64-68 re-export PdCode, Roles, BraidWord, LaurentPoly, Poly2, Error; `grep -rnE 'pub const MAX_' src/`: MAX_CROSSINGS = 64 (src/pd.rs:11), MAX_LETTERS = 64 (src/braid.rs:12), MAX_STRANDS = 16 (src/braid.rs:8), MAX_BRACKET_CROSSINGS = 24 (src/bracket.rs:56), MAX_HOMFLY_CROSSINGS = 20 (src/homfly.rs:45) |
| D1.13 | yes | src/lib.rs:55-62 declare the 8 function modules `pub mod`, and each function of D1.1 to D1.11 is `pub fn` in its module (see that row). The count is 31, not 30 as dod.md says (the 14 spec `functions` lists also give 31) |
| D1.14 | no (finding, doc and C9 gap) | all 31 functions are reachable by their module path, but src/lib.rs:72-83 re-export only 20 functions at the crate root. Not at the root: arf_invariant, all_a_state_circles, all_b_state_circles, is_plus_adequate, is_minus_adequate, fox_coloring_count_mod, is_fox_colorable, burau_matrix, braid_index_lower_bound, kink_count, remove_kinks. PLAN.md:66 (C9) says "the report row adds the others", and src/lib.rs:13-15 says "Every public function and constant of these modules is also exported at the crate root": this is false for the 11 functions |
| D1.15 | yes | `grep -rniE 'gauss\|dowker\|multivariable\|khovanov\|tree.?width\|lawrence\|krammer\|knotinfo\|knot atlas\|two-variable' src/` finds only "Gaussian elimination" (src/alexander.rs:41, src/colorings.rs:27) and "two-variable" for HOMFLY-PT and Poly2 (src/homfly.rs:79, src/poly.rs:586, 614); none of the Later items is a function. Burau: see D1.9 |
| D1.17 | yes | 14 files in spec/; each has `status: implemented` (top-level key read by a `python3 -I` script over spec/*.yaml) |
| D1.18 | yes | upstream programs not installed and denied (AGENTS.md 1.2, 1.3), not compared. DISC-6 functions exist: alexander_polynomial (src/alexander.rs:209), jones_polynomial (src/bracket.rs:240), homfly_polynomial (src/homfly.rs:106), the word problem is_trivial_braid and braids_equal (src/dehornoy.rs:191, 233) |
| D1.19 | yes | the same `python3 -I` script: each of the 14 spec files has the 13 top-level keys name, module, status, row, functions, signatures, summary, fixture, formula, range_note, citations, validation, types |
| D1.20 | yes | the same script: every name of each `functions` list occurs in the `signatures` field of that spec (no gap in 14 files) |
| D2.1, D2.2, D2.4, D2.6, D2.7 (Alexander side), D2.23, D2.24 | yes | fresh points, test `fresh_points_match_oracle`; D2.1 and D2.2 only up to 10 crossings, not 12 |
| D2.27 | yes | the replay tests compare exact integers; no epsilon in tests/sverif.rs |
| D2.3, D2.5, D2.8 to D2.22, D2.25, D2.26 | yes for 22 functions, SKIPPED for 9 | 529 fresh rows for 22 functions (each at least 8 rows), all equal to the crate (test `fresh_points_match_oracle`); test `fresh_points_cover_spec_functions`. SKIPPED, reason no route O oracle in tools/oracle/formulas.py (recheck 1: still none; tools/oracle/ is outside the file set of this row): all_a_state_circles, all_b_state_circles, is_plus_adequate, is_minus_adequate, is_fox_colorable, burau_matrix, braid_index_lower_bound, kink_count, remove_kinks (F2) |
| D3.1 | yes | test `unknot_values` |
| D3.2 | yes | recheck 1, test `crossing_count_limits`: `PdCode::new` accepts the 64 tuples of a 64-crossing closure and refuses 65 with `InvalidInput` name `crossings` |
| D3.4 | yes | test `braid_word_limits` |
| D3.5 | yes (refusal at 25) | test `crossing_limits_and_links`; the accepted 24-crossing call was not run (F2) |
| D3.6 | yes | recheck 1: tests `alexander_range_end_t2_19` and `alexander_range_end_t3_10` run (not ignored) and pass; 21 crossings refused (test `crossing_limits_and_links`). F1 closed |
| D3.7 | yes | test `crossing_limits_and_links` (alexander, conway, determinant on a link) |
| D3.11, D3.12 | yes (refusals and accepted primes) | test `argument_checks`; the u128 overflow case and the mod overflow case were not run (F2) |
| D3.13 | yes | test `argument_checks` (names i, j, symmetric value) |
| D3.14 | yes | fresh points of 22 functions, test `fresh_points_match_oracle` |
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
| D5.1, D5.2 (rest), D5.3 to D5.15 | no (replay coverage): F3 | the replays of capi, go, python, wasm and perl read tests/fixtures/exact.tsv, which holds rows of 20 functions only. Functions no binding replay covers: arf_invariant, all_a_state_circles, all_b_state_circles, is_plus_adequate, is_minus_adequate, fox_coloring_count_mod, is_fox_colorable, burau_matrix, braid_index_lower_bound, kink_count, remove_kinks; no replay covers an error of these 11 functions. Recheck 1: no change on the base (binding folders are outside the file set of the fix rows) |
| D6.1 | yes (by the gate checks) | the gate runs `python3 -I tools/lint/check_fn_docs.py` (tools/gate.sh:120) and `RUSTDOCFLAGS="-D warnings" cargo doc` (tools/gate.sh:170); the gate run of this row ended GATE GREEN (D7.7). A read of 10 sampled items was not done separately |
| D6.2 | yes | spec `citations` fields: 35 lines `read: none`; locators are 33 `missing` and 2 "routes S and X of tools/oracle/gen_fixtures.py; documentation only" (`grep -hE 'read:\|locator:' spec/*.yaml \| sort \| uniq -c`); no invented locator |
| D6.3 | yes (by the gate) | the lib.rs examples (src/lib.rs:22-46) and tests/doc_examples.rs exist; the gate's cargo test steps passed in the GATE GREEN run. One example for each of the 31 functions was not counted |
| D6.4 | yes | Jones in `s = t^(1/2)` (src/bracket.rs:36, 208, 216; src/poly.rs:34); HOMFLY-PT in `v` and `z` with integer exponents and exact `i64` coefficients (src/homfly.rs:80) |
| D6.5 | yes | README.md:99 "There is no `f32` or `f64` API: results are exact integers or integer polynomials"; `grep -rniE 'f32\|f64\|float' src/` prints nothing |
| D6.6 | no (doc finding on PLAN.md) | PLAN.md:50-52 lists Burau as a function and "the Python package, ... other languages, the platform matrix" as later, but burau_matrix and the binding folders exist; C9 root re-exports not done (D1.14) |
| D6.7 | yes | `grep -rnE '/home/\|/Users/\|task/\|dev-001' src/ spec/ docs/guide docs/*.md README.md` prints nothing |
| D6.8 | yes | `grep -rliE 'snappy\|knottheory\|regina\|pyknotid' src/` prints nothing; spec citations are all `read: none` (D6.2); PROVENANCE.md lists sympy only as a value source |
| D6.9 | yes | docs/c-api.md, docs/go.md, docs/python.md, docs/wasm.md, docs/perl.md each name the added functions (arf, adequacy, burau, kink, coloring mod, braid index: 9, 9, 10, 17, 8 matching lines) and the errors; docs/c-api.md:93 says "All 24 functions", which was not reconciled with the 31 crate functions |
| D7.2 | yes | recheck 1: tests/fixtures/exact.tsv has 20 functions and 1853 rows (`cut -f1`, comment and header lines left out) |
| D7.3, D7.4 | yes | recheck 1: `grep -rnE 'epsilon\|approx' tests/` and `grep -rn '#\[ignore' tests/ capi/tests` print nothing |
| D7.8 | yes | recheck 1: `cargo test --offline --test sverif`: 14 passed, 0 ignored, 0.18 s |
| D7.7 | yes | KNOTS-SVERIF-FIX-R2-5 at base d883ca0: `bash tools/gate.sh > target/gate-run/gate.log 2>&1` exited 0; the log has 1680 lines and its last line is `GATE GREEN` (the line before it: `XLL steps: 41 s`). Temporary folder: the run-local session folder `/tmp/skybuild-worker-demand-92545732b07d417493f14bf18148fc27` (TMPDIR); cargo build folder: `target/` of the run's work tree. `git diff --stat d883ca0 -- tools Cargo.toml .cargo` prints nothing, so the lint tables are not weakened. F2 gate part closed |
| D7.1 | yes | tools/oracle/gen_fixtures.py:13-23 imports only argparse, hashlib, importlib.util, itertools, pathlib, platform, random, sys, types, dataclasses, typing; gen_fixtures.py:41-52 loads only tools/oracle/formulas.py, which imports itertools, collections.abc, fractions and sympy (formulas.py:20-26). The generator does not import the crate and does not call cargo. It was not regenerated and diffed (sympy run not part of this row) |
| D7.5 | yes (sample) | tests/sverif.rs:137 parses the expected value from the TSV text (`c[3].split(';')`); the replay tests read tests/fixtures/exact.tsv. Only tests/sverif.rs was sampled, not 10 tests over all files |
| D7.6 | no (not shown for every function) | the 20 fixture functions each have normal and error rows in exact.tsv (for example is_trivial_braid 60 and 1, handle_reduce 59 and 2); the mutation reports docs/mutants/1-colorings-pd.md to 6-bracket-braids.md exist (1: 39 previously uncaught, 14 killed, 25 equivalent). tests/kinks.rs has no `Err(`, `is_err` or `InvalidInput` line although remove_kinks returns `Result` (spec/kinks.yaml:9); tests/adequacy.rs has none either |
| D7.9 | yes | gen_fixtures.py:81-102: `check` calls `fail` when route S or route X differs from route O, and the route P check calls `fail`; `fail` raises SystemExit with a message (exit 1). exact.tsv line 5 states 1117 route S checks and 245 route P checks |
| D7.10 | no (count differs) | `awk` over exact.tsv: 425 rows have an `x` cell that is not `-` (alexander_polynomial 37, fox_coloring_count 388); PLAN.md:91 says 421 rows. The difference of 4 is a doc finding on PLAN.md or the header, not a value fault |

## Findings

- **F1 (grade C), D3.6, range end: closed in recheck 1.** Evidence: KNOTS-SVERIF-FIX-1 (merged head f122eb1) removed the ignore attributes; `cargo test --offline --test sverif` at the head of recheck 1: `alexander_range_end_t2_19 ... ok`, `alexander_range_end_t3_10 ... ok`, `test result: ok. 14 passed; 0 failed; 0 ignored`. The test checks determinant 19 and 19 alternating terms +1, -1 from t^-9 to t^9 for T(2,19) (the first report said 21 terms; 19 is right for degree 18 = 2g); T(3,10) gives a symmetric Alexander value with Delta(1) = 1, and conway and determinant are Ok.
- **F2 (grade B), SKIPPED statements: still open.** Recheck 1 closed D3.2, D3.18, D3.19, D3.20 (part), D4.2, D4.3, D4.7, D4.8, D4.11, D4.12, D4.14, D4.18, D7.2, D7.3, D7.4 and D7.8. Still SKIPPED: D1 (except D1.16), 9 functions of D2, D3.3, D3.5 (accept 24), D3.8 to D3.10, D3.11 and D3.12 (overflow), D3.15, D3.17, D4.1, D4.4 to D4.6, D4.9, D4.10, D4.13, D4.15 to D4.17, D6, D7.1, D7.5 to D7.7, D7.9, D7.10. No ignored test belongs to F2.
- **F2, reading part (KNOTS-SVERIF-FIX-R2-5), base d883ca0.** Every D1 (except D1.16, already yes), D6 and D7.1, D7.5 to D7.7, D7.9, D7.10 row now has yes or no with evidence. Results that are `no`: D1.14 (11 functions not re-exported at the crate root, against C9 and src/lib.rs:13-15), D6.6 (PLAN.md Later list outdated: Burau and bindings), D7.6 (tests/kinks.rs and tests/adequacy.rs have no error-case test), D7.10 (425 route X rows, not 421). Doc findings only: D1.9 (PLAN.md Burau), D1.13 (31 functions, not 30), D6.9 (docs/c-api.md "All 24 functions"). Still SKIPPED in F2 (not in this row): 9 functions of D2, D3.3, D3.5 (accept 24), D3.8 to D3.10, D3.11 and D3.12 (overflow), D3.15, D3.17, D4.1, D4.4 to D4.6, D4.9, D4.10, D4.13, D4.15 to D4.17.
- **F3 (grade B), D5 binding replay coverage: open.** Recorded as `no` in the first check without a finding id; recheck 1 gives it an id. No binding replay covers the 11 functions named in the D5 row. No ignored test belongs to F3 (the replays are in the binding folders).
- No new code fault: every new recheck-1 test passes on the base code.

## Tools that were missing or not run

- Upstream code (route X, `--upstream-src`): not installed, SKIPPED; the file header says `upstream none`.
- `cargo public-api`, `cargo llvm-cov`: not checked, SKIPPED.
- First check: XLL runtime SKIPPED (Wine could not make its server folder on a read-only file system); the gate did not reach GATE GREEN in that run.
- Recheck 1: `cargo fmt --all -- --check` passes. `tools/gate.sh` was not run: the permission mode of the session asked for approval of the gate command and it was not given. The gate must run in the launcher or the next row.
- KNOTS-SVERIF-FIX-R2-5: `tools/gate.sh` ran and ended `GATE GREEN` (exit 0, see D7.7). The XLL steps ran (41 s). A gate call with explicit `TMPDIR=` and `XDG_CACHE_HOME=` overrides was refused by the permission mode, so the run used the run-local session TMPDIR shown in D7.7 and the default cargo home.

SVERIF: B 2026-12-07 af99186
