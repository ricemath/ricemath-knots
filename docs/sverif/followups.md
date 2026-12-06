KEY_TAIL: SVERIF-FIX-1-ALEXANDER-RANGE-END
TITLE: Knots: Alexander, Conway and determinant give a value for knots up to 20 crossings
SIZE: m
DEPENDS_ON: none
TEXT: Finding F1 of docs/sverif/report.md: alexander_polynomial, conway_polynomial and knot_determinant return NoValue for T(2,19) and T(3,10), inside the range note (knots of at most 20 crossings). Turn on the ignored tests `alexander_range_end_t2_19` and `alexander_range_end_t3_10` of tests/sverif.rs (remove the ignore attribute). The row may change src/alexander.rs, src/poly.rs, tests/sverif.rs and spec/alexander.yaml. If a 20-crossing knot cannot fit i64 with a correct method, lower the documented range in the spec and the doc and say so in the commit message. Pass when: `tools/gate.sh` exits 0, its last line is GATE GREEN, and `cargo test --offline --test sverif` passes with no ignored test named F1.
CRITERIA:
1. Given the closure of sigma1^19, when knot_determinant runs, then it returns 19.
2. Given the closure of sigma1^19, when alexander_polynomial runs, then the result has 21 terms with coefficients +1 and -1 in turn and Delta(1) = 1.
3. Given the closure of (sigma1 sigma2)^10, when alexander_polynomial runs, then it returns Ok or the documented range says a lower limit.
4. Given a 21-crossing knot, when alexander_polynomial runs, then it still returns InvalidInput of pd.

KEY_TAIL: SVERIF-FIX-2-UNCHECKED-STATEMENTS
TITLE: Knots: check the statements of dod.md that SVERIF-2 left SKIPPED (F2)
SIZE: m
DEPENDS_ON: none
TEXT: Finding F2 of docs/sverif/report.md: the statements marked SKIPPED (D1, D2 to D4, D5 bindings other than C, D6, D7) were not checked. Add fresh points and tests for them in tests/sverif.rs and tools/sverif/fresh_points.py, run the replay of each binding present on the base, run `python3 -I tools/lint/check_fn_docs.py`, and update docs/sverif/report.md with yes or no per statement. Limits: tests only. Pass when: `tools/gate.sh` exits 0 and its last line is GATE GREEN.
CRITERIA:
1. Given each function of the spec lists, when tests/sverif/generated/fresh_points.tsv is read, then it has at least 3 fresh rows for the function.
2. Given each binding present on the base, when its replay test runs, then the report names every function or error variant it does not cover.
3. Given the report, when its table is read, then no statement of D1 to D7 is SKIPPED without a reason.
