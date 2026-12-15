# Ada fixture tests

Run `nice -n 10 gprbuild -p -j2 -P ada/ricemath_knots.gpr -XADA_TESTS=true --implicit-with=aunit`
and `target/ada/bin/run_tests` from the repository root. The gate runs these tests.
Build products and temporary input stay under `target/ada`.

`Read` preserves empty fields and scalar text, skips comments, and accepts CRLF.
Bad rows raise `Fixture_Error` with the path and physical line.
`Exact` parses signed decimal 128-bit vectors. `-` means no values.
`Replay` checks O and present X values with exact equality and checks error kinds
and argument names. `Finish` reports all failures. No matching rows is a failure.
AUnit covers reader parity with the Go fixtures, malformed input and replay guards.
PLAN C1 excludes floats. Rust has no `Float` trait or `libm` dependency to port.
