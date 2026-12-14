# Ada fixture tests

Run from the repository root:

```sh
nice -n 10 gprbuild -p -j2 -P ada/ricemath_knots.gpr -XADA_TESTS=true --implicit-with=aunit
target/ada/bin/run_tests
```

All build products and temporary test input stay under `target/ada`.
The gate runs the same AUnit harness when AUnit is available.

`Fixture_Support.Read` reads a TSV table. It keeps empty fields and skips
comment lines. It accepts LF and CRLF, including a final line without LF.
It keeps scalar text such as `nan`, `inf`, and `-inf` unchanged.
A missing header or a wrong row width raises `Fixture_Error` with the path
and physical line number. `Column` finds a column by its name.

`Exact` parses signed decimal integers into a signed 128-bit vector.
The field `-` means an empty vector. Malformed or out-of-range values fail.
`Replay` selects a function and calls the supplied evaluator for each row.
The evaluator returns an integer vector or an error kind and argument name.
Replay compares both O and present X values with exact integer equality.
It checks `NoValue` and `InvalidInput:<name>` errors. It counts checked rows
and collects all failures with their source line and case.
Call `Finish` on the report to raise one error with all failures.
A function with no matching rows fails.

`Check_Reader` checks the generated row count and compares both fixture
copies. The Go test `TestFixtureRead` checks the same count independently
through the Go reader. `Check_Replay` and `Check_Guards` check success,
wrong values, wrong errors, missing functions, and malformed decimals.

PLAN design point C1 requires exact integers. The Rust core has no `Float`
trait, and Cargo.lock has no `libm` dependency. There are no float functions
to port or float tolerances to apply in this repository.
