# Ada fixture tests

Run `nice -n 10 gprbuild -p -j2 -P ada/ricemath_knots.gpr -XADA_TESTS=true --implicit-with=aunit`
and `target/ada/bin/run_tests` from the repository root. The gate runs these tests.
The reader preserves TSV fields and reports bad physical lines. Replay compares
exact O and present X vectors and error kinds and names. `Finish` reports failures.
PLAN C1 excludes floats. Rust has no `Float` trait or `libm` dependency to port.
