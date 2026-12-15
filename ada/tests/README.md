# Ada fixture tests

The gate runs `target/ada/bin/run_tests` through the AUnit project configuration.
The reader preserves TSV fields and reports bad physical lines. Replay compares
exact O and present X vectors and error kinds and names. `Finish` reports failures.
PLAN C1 excludes floats. Rust has no `Float` trait or `libm` dependency to port.
