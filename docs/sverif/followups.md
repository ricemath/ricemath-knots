KEY_TAIL: SVERIF-FIX-R3-1-DOD-D4-10-TEXT
TITLE: Knots: correct the split-union formula of dod.md D4.10 (F4)
SIZE: m
DEPENDS_ON: none
TEXT: Finding F4 of docs/sverif/report.md: dod.md D4.10 states count(D1 ⊔ D2) = count(D1) count(D2) / p, which is the connected-sum formula; for a split union the Fox count is the product, and the crate gives the product (test `fox_count_power_and_split_union` of tests/sverif.rs). No ignored test belongs to this row. Rewrite D4.10 to give the product for a split union and the `/ p` formula for a connected sum, and mark F4 closed in the report. Do not change code. Files it may change: docs/sverif/dod.md, docs/sverif/report.md. Limits: tests only. Pass when: `tools/gate.sh` exits 0 and its last line is GATE GREEN.
CRITERIA:
1. Given docs/sverif/dod.md, when D4.10 is read, then the split union has the product formula and the connected sum has the `/ p` formula.
2. Given the head, when `cargo test --offline --test sverif` runs, then `fox_count_power_and_split_union` passes.
3. Given docs/sverif/report.md, when F4 is read, then it is marked closed with the changed line as evidence.

KEY_TAIL: SVERIF-FIX-R3-2-FRESH-REPLAY-WASM-PERL
TITLE: Knots: wasm and perl replays read the fresh points (F3)
SIZE: m
DEPENDS_ON: none
TEXT: Finding F3 of docs/sverif/report.md (D5 rows wasm and perl): capi, go and python replay every row of tests/sverif/generated/fresh_points.tsv, but wasm/tests/replay.mjs and perl/t read none. No ignored test belongs to this row. Let each replay also read fresh_points.tsv (generator values, never typed by hand) for the functions the binding exports, the same way as capi/tests/replay.rs. Do not fix code. Files it may change: wasm/tests/replay.mjs, perl/t/, docs/sverif/report.md. Limits: tests only. Pass when: `tools/gate.sh` exits 0 and its last line is GATE GREEN.
CRITERIA:
1. Given the wasm build, when wasm/tests/replay.mjs runs, then it checks every fresh row of each function wasm exports and fails on a changed value.
2. Given the perl build, when `prove perl/t` runs, then it checks every fresh row of each function perl exports.
3. Given docs/sverif/report.md, when the wasm and perl D5 rows are read, then each says yes with the test name, and F3 is marked closed.

KEY_TAIL: SVERIF-FIX-R3-3-ROOT-REEXPORTS-C9
TITLE: Knots: export the 11 missing functions at the crate root (F5)
SIZE: m
DEPENDS_ON: none
TEXT: Finding F5 of docs/sverif/report.md (D1.14, PLAN.md C9): src/lib.rs re-exports 20 of 31 functions at the crate root; arf_invariant, all_a_state_circles, all_b_state_circles, is_plus_adequate, is_minus_adequate, fox_coloring_count_mod, is_fox_colorable, burau_matrix, braid_index_lower_bound, kink_count and remove_kinks are only reachable by module path, against the src/lib.rs:13-15 doc text. No ignored test belongs to this row. Add the `pub use` lines and a test that calls each of the 11 functions through the crate root. Files it may change: src/lib.rs, tests/sverif.rs, docs/sverif/report.md. Pass when: `tools/gate.sh` exits 0 and its last line is GATE GREEN.
CRITERIA:
1. Given the head, when a test calls each of the 11 functions as `ricemath_knots::<name>`, then it compiles and returns the value of the module path call.
2. Given src/lib.rs, when its `pub use` lines are read, then all 31 functions of the 8 modules are re-exported.
3. Given docs/sverif/report.md, when D1.14 is read, then it says yes and F5 is marked closed.

KEY_TAIL: SVERIF-FIX-R3-4-ERROR-TESTS-KINKS-ADEQUACY
TITLE: Knots: error-case tests for kinks and adequacy (F6)
SIZE: m
DEPENDS_ON: none
TEXT: Finding F6 of docs/sverif/report.md (D7.6): tests/kinks.rs and tests/adequacy.rs have no `Err(`, `is_err` or `InvalidInput` line, although remove_kinks and the adequacy functions return `Result`. No ignored test belongs to this row. Add error-case tests (refused diagrams, for example above the crossing limit of the function) to both files. A test that shows a code fault gets a new finding and an ignored failing test; do not fix the code. Files it may change: tests/kinks.rs, tests/adequacy.rs, docs/sverif/report.md. Limits: tests only. Pass when: `tools/gate.sh` exits 0 and its last line is GATE GREEN.
CRITERIA:
1. Given a diagram that remove_kinks or kink_count must refuse, when it runs, then it returns the error that spec/kinks.yaml names.
2. Given a diagram above MAX_BRACKET_CROSSINGS, when all_a_state_circles, all_b_state_circles, is_plus_adequate and is_minus_adequate run, then each returns InvalidInput with name `pd`.
3. Given docs/sverif/report.md, when D7.6 is read, then it says yes with the test names and F6 is marked closed.

KEY_TAIL: SVERIF-FIX-R3-5-PLAN-AND-DOC-COUNTS
TITLE: Knots: correct the Later list and the function and row counts in the docs (F7)
SIZE: m
DEPENDS_ON: none
TEXT: Finding F7 of docs/sverif/report.md (D1.9, D1.13, D6.6, D6.9, D7.10): PLAN.md:50-52 lists Burau and the bindings as later though burau_matrix and the binding folders exist; dod.md says 30 functions, the crate has 31; docs/c-api.md:93 says "All 24 functions"; PLAN.md:91 says 421 route X rows, tests/fixtures/exact.tsv has 425. No ignored test belongs to this row. Correct each count from a command output and name the command in the report. Do not change code. Files it may change: PLAN.md, docs/sverif/dod.md, docs/c-api.md, docs/sverif/report.md. Limits: tests only. Pass when: `tools/gate.sh` exits 0 and its last line is GATE GREEN.
CRITERIA:
1. Given PLAN.md, when the Later list is read, then it does not name burau_matrix or a binding that exists.
2. Given PLAN.md and tests/fixtures/exact.tsv, when the route X rows are counted, then the count in PLAN.md equals the count of the file.
3. Given docs/c-api.md and docs/sverif/dod.md, when the function counts are read, then they equal the number of exported functions.
4. Given docs/sverif/report.md, when D1.9, D1.13, D6.6, D6.9 and D7.10 are read, then each says yes and F7 is marked closed.
