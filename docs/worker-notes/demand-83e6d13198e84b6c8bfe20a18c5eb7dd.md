Implement the exact fixture replay for all exported C functions in capi/tests/replay.rs.
Read the repository rules, shared fixture encoding, and C error detail API first.
Verify core/C/fixture equality, untouched outputs on errors, and error detail with null retries.
Run a failing-first check, Jones mutation check, focused timing, and tools/gate.sh.
Added independent parsers, exact encoders, and the shared output/detail checker; running the replay test with dispatch absent to establish a failing first test.
