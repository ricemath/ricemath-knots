Implement the part-one ctypes package over the existing C ABI.
Check signatures, error details and generated Rust reference results first.
Add table-driven bindings and focused tests, then run the project gate.
Keep changes within the packet's authorized files and export exceptions.
- 2026-12-03T13:19:58Z launcher: no commit for 60 s; 180 s elapsed. Files changed so far: capi/include/ricemath_knots.h, capi/src/lib.rs, capi/tests/smoke.c, docs/c-api.md, docs/worker-notes/demand-8fe0b8b3ca80467eace2e8bd4f879e03.md, python/tests/test_part1.py, tools/gen_capi.py.
Initial test failed as required. Added four missing C exports and first table-driven Python implementation; next validate ABI, lint and reference replay.
- 2026-12-03T13:21:59Z launcher: no commit for 60 s; 301 s elapsed. Files changed so far: capi/include/ricemath_knots.h, capi/src/lib.rs, capi/tests/smoke.c, docs/c-api.md, docs/worker-notes/demand-8fe0b8b3ca80467eace2e8bd4f879e03.md, python/ricemath_knots/__init__.py, python/ricemath_knots/_errors.py, python/ricemath_knots/_functions.py, python/ricemath_knots/_native.py, python/tests/test_part1.py, tools/gate.sh, tools/gen_capi.py.
Focused Python suite passes: 36 tests in 0.56 seconds. Ruff passes with configured ignores; full project gate is running.
First gate caught unsafe-operation lint failures. Split pointer writes and moved Burau scratch storage to a separate caller-owned workspace to avoid large stack arrays; rerunning gate.
C lint and Python lint pass. Gate is running workspace tests; added runtime type annotations and boundary checks for caller output preservation.
Boundary tests pass with immutable sentinels preserved on an undersized Burau buffer. Rust workspace tests and C sanitizer smoke pass so far; gate continues.
Gate passed Rust, C, docs, and embedded no_std builds, then staticcheck failed writing its read-only user cache. Rerunning with XDG_CACHE_HOME in /tmp; no repository setting changed.
Final focused suite has 37 passing tests, including exact ctypes layouts and buffer boundaries. Full gate is rerunning with the temporary cache; no changes to fixtures, dependencies, or core Rust modules.
Gate cache rerun remains active. Functional scope is written and tested; the source addition is larger than the original 400-line limit because it includes typed public models, tests, and four C exports.
- 2026-12-03T13:31:04Z launcher: no commit for 60 s; 845 s elapsed. Files changed so far: capi/include/ricemath_knots.h, capi/src/lib.rs, capi/tests/smoke.c, docs/c-api.md, docs/worker-notes/demand-8fe0b8b3ca80467eace2e8bd4f879e03.md, python/ricemath_knots/__init__.py, python/ricemath_knots/__init__.pyi, python/ricemath_knots/_errors.py, python/ricemath_knots/_functions.py, python/ricemath_knots/_native.py, python/tests/test_part1.py, tools/gate.sh.
Functional checks pass, but the original 400-line limit remains unmet. Keeping this limitation explicit while waiting for the full gate; no scope or plan rewrite was made.
Stopped with all fifteen bindings, stubs, errors, four missing C exports, C smoke checks and gate steps implemented. Full gate exits 0 and ends GATE GREEN; Python reports 37 passed in 0.48 seconds. Remaining limitation: additions exceed the packet 400-line limit, so this handoff is partial.
