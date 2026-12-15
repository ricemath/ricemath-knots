Port the HOMFLY and move modules to Ada using the Rust definitions and existing Ada conventions.
Write focused tests first, including fixture replay and error coverage.
Keep changes within ada/ and the required worker note, with at most 400 added implementation and test lines.
Run the focused Ada tests and the repository gate; record any remaining scope explicitly.
The Ada constructors exist, but switching and smoothing are missing; port these shared prerequisites first, then moves within the 400-line budget.
Tests first failed for the absent Moves package. Shared switching/smoothing and all five move APIs are written; focused compilation found formatting issues now corrected. HOMFLY remains for a continuation under the 400-line limit.
Focused compilation exposed a comment over the style limit; corrected it and split tests into short package subprograms. Both fixture files remain untouched.
The full gate is running. Focused checks required wrapping comments after formatting; implementation and tests remain below 400 added lines.
Compiler style checks also found three long API comments; shortened them. Focused AUnit execution follows the build, and the gate continues through existing Rust checks.
AUnit caught space-separated replay output; changed serialization to fixture semicolons. Added kink-removal postconditions and reran focused tests.
AUnit passed all seven suites in 0.48 seconds, with exact Float and Long_Float replay. Formatting passed; waiting for the full gate.
Gate stopped at staticcheck's read-only cache; rerunning with XDG_CACHE_HOME under target/ada. Continuation must implement both HOMFLY APIs, polynomial access, fixtures, and Rust identities.
- 2026-12-15T09:33:27Z launcher: no commit for 60 s; 516 s elapsed. Files changed so far: ada/src/ricemath_knots-braids.adb, ada/src/ricemath_knots-braids.ads, ada/src/ricemath_knots-moves.adb, ada/src/ricemath_knots-moves.ads, ada/tests/check_moves.adb, ada/tests/check_moves.ads, ada/tests/run_tests.adb, docs/worker-notes/demand-aef9e9cb4dc745d494e43d7678c7cadd.md.
The cache override fixed Go lint; race tests passed and cross-builds are running. The Ada implementation and tests total 387 added lines.
- 2026-12-15T09:35:28Z launcher: no commit for 60 s; 637 s elapsed. Files changed so far: ada/src/ricemath_knots-braids.adb, ada/src/ricemath_knots-braids.ads, ada/src/ricemath_knots-moves.adb, ada/src/ricemath_knots-moves.ads, ada/tests/check_moves.adb, ada/tests/check_moves.ads, ada/tests/run_tests.adb, docs/worker-notes/demand-aef9e9cb4dc745d494e43d7678c7cadd.md.
- 2026-12-15T09:36:29Z launcher: no commit for 60 s; 698 s elapsed. Files changed so far: ada/src/ricemath_knots-braids.adb, ada/src/ricemath_knots-braids.ads, ada/src/ricemath_knots-moves.adb, ada/src/ricemath_knots-moves.ads, ada/tests/check_moves.adb, ada/tests/check_moves.ads, ada/tests/run_tests.adb, docs/worker-notes/demand-aef9e9cb4dc745d494e43d7678c7cadd.md.
- 2026-12-15T09:37:29Z launcher: no commit for 60 s; 758 s elapsed. Files changed so far: ada/src/ricemath_knots-braids.adb, ada/src/ricemath_knots-braids.ads, ada/src/ricemath_knots-moves.adb, ada/src/ricemath_knots-moves.ads, ada/tests/check_moves.adb, ada/tests/check_moves.ads, ada/tests/run_tests.adb, docs/worker-notes/demand-aef9e9cb4dc745d494e43d7678c7cadd.md.
