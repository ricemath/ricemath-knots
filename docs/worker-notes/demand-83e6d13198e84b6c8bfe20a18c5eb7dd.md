Implement the exact fixture replay for all exported C functions in capi/tests/replay.rs.
Read the repository rules, shared fixture encoding, and C error detail API first.
Verify core/C/fixture equality, untouched outputs on errors, and error detail with null retries.
Run a failing-first check, Jones mutation check, focused timing, and tools/gate.sh.
Added independent parsers, exact encoders, and the shared output/detail checker; running the replay test with dispatch absent to establish a failing first test.
Replay now passes all 1853 rows across 20 functions in 4.930 seconds: 322 errors, split 320 InvalidInput and 2 NoValue; every error also passes detail and null-detail retry checks. Next check lints and the deliberate Jones mutation.
Clippy initially treated unmarked helper items as production code; put the replay helpers in a cfg(test) module to apply the repository test lint policy, and corrected naming and value-consumption lints without exceptions.
Workspace clippy passes with no lint exceptions; the replay remains under 400 lines. Running the Jones-to-bracket mutation in a wrapper that restores the original C source afterward.
Jones mutation failed on 60 rows and named jones_polynomial as required (4.137 seconds); the original C implementation is restored. Added explicit assertions that the two NoValue rows are one Fox count and one handle reduction. Starting the full gate.
The gate has passed fixture integrity, specs, rustdoc rules, formatting, workspace clippy, and lint checks; workspace tests are running. Only replay.rs and the required worker notes differ on disk.
Workspace tests and doctests passed; the replay took 4.01 seconds in the gate. Validation report matches, and the gate is building host no_std tests next.
COMPLETE: tools/gate.sh exited 0 with GATE GREEN, including workspace/no_std tests, docs, microcontroller builds, and C99 smoke checks. Final replay: 1853 rows, 322 errors (320 InvalidInput, 2 NoValue), 20 functions, 4.01 seconds; Jones mutation rejected on 60 rows and restored. No fixtures, shared helpers, or production code changed.
