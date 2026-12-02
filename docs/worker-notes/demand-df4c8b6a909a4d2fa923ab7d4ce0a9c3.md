Implement the twelve remaining C API wrappers and polynomial result layouts.
Read the repository plan and existing error-detail boundary before changing code.
Add failing unit tests first, then implement within capi/src/lib.rs.
Run focused C API checks and the declared tools/gate.sh gate.
- 2026-12-02T09:48:38Z launcher: no commit for 60 s; 90 s elapsed. Files changed so far: docs/worker-notes/demand-df4c8b6a909a4d2fa923ab7d4ce0a9c3.md.
- 2026-12-02T09:50:08Z launcher: no commit for 60 s; 181 s elapsed. Files changed so far: capi/src/lib.rs, docs/worker-notes/demand-df4c8b6a909a4d2fa923ab7d4ce0a9c3.md.
Added tests first and observed missing-function/type compilation failures; implemented polynomial layouts and twelve wrappers, and all 16 focused C API tests now pass. Next run lint, host no_std, and the full gate.
Host no_std rlib build passed. The first gate stopped on documentation backticks; corrected those references and restarted the gate without adding lint exceptions.
Clippy requested smaller test functions; split the error/null coverage and extracted polynomial result assertions. No lint exception or baseline edit is needed. Restarted the gate.
Refined test helpers to satisfy complexity and large-argument lints, and added a diagram-generated coloring count with a nonzero high half. The complete change remains below 400 added source lines; full gate is running again.
Clippy and lint baselines pass unchanged; workspace tests pass, including all 20 C API tests in 0.01 seconds. Confirmed the source exposes the requested 20 invariant names plus 3 metadata names; the gate is checking no_std and documentation next.
The full tools/gate.sh completed with GATE GREEN, including workspace tests, no_std core tests, docs, and microcontroller build. A supplemental C API cargo test without std cannot build the host staticlib/cdylib because it has no host panic handler; the prescribed no_std rlib command is the supported host check.
Complete: all twelve wrappers, polynomial layouts/constants, and tests are written; GATE GREEN and the prescribed host no_std rlib check pass. Only capi/src/lib.rs and this required worker note changed; no lint exceptions, dependencies, or fixture edits.
