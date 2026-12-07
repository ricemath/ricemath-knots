KEY_TAIL: SVERIF-FIX-R2-1-EDGE-STATEMENTS-D3
TITLE: Knots: test the D3 edge statements that recheck 1 left SKIPPED (F2)
SIZE: m
DEPENDS_ON: none
TEXT: Finding F2 of docs/sverif/report.md, D3 part: D3.3, D3.5 (accept 24 crossings), D3.8, D3.9, D3.10, D3.11 (u128 overflow), D3.12 (overflow), D3.15, D3.17 and D3.20 (word that does not touch every strand). No ignored test belongs to this row; add one test per statement to tests/sverif.rs and mark each statement yes or no in the report. A statement that shows a code fault gets a new finding and an ignored failing test; do not fix the code. Files it may change: tests/sverif.rs, docs/sverif/report.md. Limits: tests only. Pass when: `tools/gate.sh` exits 0 and its last line is GATE GREEN.
CRITERIA:
1. Given one malformed PD code per rule of D3.3, when PdCode::new runs, then it returns InvalidInput.
2. Given a 24-crossing diagram, when kauffman_bracket runs, then it returns Ok within 5 seconds, or the report names the time.
3. Given 21 crossings, when homfly_polynomial and braid_index_lower_bound run, then they return InvalidInput.
4. Given a word whose reduction has more than 64 letters, when handle_reduce runs, then it returns NoValue.
5. Given the report, when the D3 rows are read, then no D3 statement is SKIPPED without a reason.

KEY_TAIL: SVERIF-FIX-R2-2-PROPERTY-STATEMENTS-D4
TITLE: Knots: test the D4 property statements that recheck 1 left SKIPPED (F2)
SIZE: m
DEPENDS_ON: none
TEXT: Finding F2 of docs/sverif/report.md, D4 part: D4.1, D4.4, D4.5, D4.6, D4.9, D4.10, D4.13, D4.15, D4.16 and D4.17. No ignored test belongs to this row; add property tests over the fresh braid words (`fresh_words` of tests/sverif.rs) and mark each statement yes or no in the report. Do not fix code. Files it may change: tests/sverif.rs, docs/sverif/report.md. Limits: tests only. Pass when: `tools/gate.sh` exits 0 and its last line is GATE GREEN.
CRITERIA:
1. Given each fresh diagram D, when jones_polynomial runs on D and on mirror(D), then the second is the first with t replaced by 1/t.
2. Given each fresh diagram with c components, when Jones is evaluated at t = 1, then the value is (-2)^(c-1).
3. Given fresh word pairs, when sigma_compare and braids_equal run, then sigma_compare is antisymmetric and gives 0 exactly when braids_equal is true.
4. Given each fresh word, when burau_matrix runs at t = 1, then the matrix is a permutation matrix.
5. Given a relabelled PD code of a fresh diagram, when the invariants run, then they equal those of the first code.

KEY_TAIL: SVERIF-FIX-R2-3-ORACLE-FOR-NINE-FUNCTIONS
TITLE: Knots: fresh oracle points for the 9 functions in NOT_COVERED (F2)
SIZE: m
DEPENDS_ON: none
TEXT: Finding F2 of docs/sverif/report.md, D2 part: all_a_state_circles, all_b_state_circles, is_plus_adequate, is_minus_adequate, is_fox_colorable, burau_matrix, braid_index_lower_bound, kink_count and remove_kinks have no fresh row. Add an independent route O computation for each in tools/sverif/fresh_points.py (from the formula of the spec, not from the crate), regenerate the TSV, add the functions to `crate_value` and remove them from `NOT_COVERED`. Files it may change: tools/sverif/fresh_points.py, tests/sverif/generated/fresh_points.tsv, tests/sverif.rs, docs/sverif/report.md. Limits: tests only. Pass when: `tools/gate.sh` exits 0 and its last line is GATE GREEN.
CRITERIA:
1. Given the generator, when it runs twice, then the TSV bytes are the same.
2. Given each of the 9 functions, when the TSV is read, then it has at least 3 fresh rows.
3. Given the head, when `cargo test --offline --test sverif` runs, then `fresh_points_match_oracle` passes and `NOT_COVERED` is empty or names a reason per function.

KEY_TAIL: SVERIF-FIX-R2-4-BINDING-REPLAY-COVERAGE
TITLE: Knots: binding replays cover the 11 functions that exact.tsv does not hold (F3)
SIZE: m
DEPENDS_ON: none
TEXT: Finding F3 of docs/sverif/report.md (D5.1, D5.2 rest, D5.3 to D5.15): no replay of capi, go, python, wasm or perl covers arf_invariant, all_a_state_circles, all_b_state_circles, is_plus_adequate, is_minus_adequate, fox_coloring_count_mod, is_fox_colorable, burau_matrix, braid_index_lower_bound, kink_count, remove_kinks, or an error of them. Let each binding replay also read tests/sverif/generated/fresh_points.tsv (generator values, never typed by hand) for the functions it exports. Files it may change: capi/tests/replay.rs, go/replay_test.go, python/tests/test_replay.py, wasm/tests/replay.mjs, perl/t/, docs/sverif/report.md. Limits: tests only. Pass when: `tools/gate.sh` exits 0 and its last line is GATE GREEN.
CRITERIA:
1. Given each binding present on the base, when its replay runs, then it checks every fresh row of each function the binding exports.
2. Given each of the 11 functions, when the replays run, then at least one binding checks an error row of it, or the report says why none exists.
3. Given the report, when the D5 rows are read, then each says yes, or no with the missing function named.

KEY_TAIL: SVERIF-FIX-R2-5-READING-AUDIT-D1-D6-D7
TITLE: Knots: reading audit of D1, D6 and D7 statements and a gate run (F2)
SIZE: m
DEPENDS_ON: none
TEXT: Finding F2 of docs/sverif/report.md, read part: D1.1 to D1.15, D1.17 to D1.20, D6.1 to D6.9, D7.1, D7.5, D7.6, D7.7, D7.9 and D7.10. No ignored test belongs to this row. Read the named sources, give each statement yes or no with the command or the file and line that proves it, and run the gate with run-local temporary and cache folders. Files it may change: docs/sverif/report.md. Pass when: `tools/gate.sh` exits 0 and its last line is GATE GREEN.
CRITERIA:
1. Given the report, when the D1, D6 and D7 rows are read, then each statement is yes or no with evidence, or SKIPPED with a reason that names a missing tool.
2. Given the gate run with run-local folders, when it ends, then the report quotes its last line.
3. Given tools/oracle/gen_fixtures.py, when its imports are read, then the report states whether it imports the crate (D7.1).
