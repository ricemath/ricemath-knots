I will add C boundary input checks and a deterministic threaded fixture replay.
I will preserve the existing fixture reader and output comparison rules.
I will verify argument positions, error details, and untouched outputs on failure.
I will run focused tests, a temporary position mutation, and the project gate.
- 2026-12-02T11:11:13Z launcher: no commit for 60 s; 90 s elapsed. Files changed so far: docs/worker-notes/demand-c6e6e2b5ae4d4087beea06ee8d604c7a.md.
Read plan, provenance, C boundary macros and replay helpers; tests can cover the matrix without production changes.
Added the full input matrix and a separate scoped-thread replay; focused tests now compiling and running.
Thread replay passed: 669 rows, 77 InvalidInput, 2 NoValue, 8028 threaded comparisons in 8.82 s. Corrected the input test's count assertion from 174 to the actual 170.
Replay passed: 170 input checks in 0.005 s and all 1853 existing rows (322 errors) in 4.739 s. Lint found forbidden unreachable macros and an unnecessary value borrow; correcting these without exemptions.
Mutation proof: changed only braids_equal's second-braid build error to position 0; input_checks failed with actual 257 versus expected 513 (0.00 s). Restored capi/src/lib.rs immediately; no production fix required. Full gate is running.
Gate has passed fixture/spec/doc checks, formatting, workspace clippy, lint self-tests and C/Python/shell checks; workspace tests are running.
Workspace test compilation is still running; focused tests and the position mutation already passed their expected outcomes. No production changes or fixture changes remain on disk.
Workspace tests passed through C replay, including input_checks; the threaded replay is running in the gate. Remaining steps cover reports, no_std tests, documentation and C builds.
- 2026-12-02T11:16:45Z launcher: no commit for 62 s; 422 s elapsed. Files changed so far: capi/tests/replay.rs, capi/tests/threads.rs, docs/worker-notes/demand-c6e6e2b5ae4d4087beea06ee8d604c7a.md.
No_std host tests, documentation, microcontroller core build, generated header check and 44 C smoke checks passed. Gate thread test took 7.62 s; final microcontroller C static-library build is running.
Final gate exited 0 and ended with GATE GREEN, including the microcontroller C static library. Completed 170 input checks (focused: 0.005 s), unchanged 1853-row replay (322 errors; focused: 4.739 s), and 8028 threaded comparisons over 669 rows (focused: 8.82 s; gate: 7.62 s). The intentional second-braid position mutation failed as required and was restored. No production fix was needed; launcher owns commits.
Completed: the required host no_std C rlib check also passed; all requested tests and validation are finished.
