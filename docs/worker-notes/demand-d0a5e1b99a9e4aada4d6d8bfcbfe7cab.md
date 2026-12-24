Start: check ada/ for 9 missing functions, add them in the style of finished ones.
Plan: new generic child packages Dehornoy (5 fns) and Bracket (6 fns) in ada/src, test via exact.tsv/adequacy/burau replay in new check files. 11 fns all missing (braids_equal, jones too).
wrote Laurent_Ops (shared checked poly arithmetic)
Dehornoy+Laurent_Ops compile; committed. next: Bracket, tests, docs
fixed pre-existing docs/ada.md drift vs example (Put spec). Bracket+Dehornoy+test compile; running tests
all Ada tests pass (7/7) incl new Check_Dehornoy_Bracket; filled OUTPUT in docs/ada.md. next: gnatformat, docs, CHANGELOG
- 2026-12-24T20:45:21Z launcher: no commit for 60 s; 580 s elapsed. Files changed so far: ada/src/ricemath_knots-bracket.adb, ada/src/ricemath_knots-bracket.ads, ada/src/ricemath_knots-dehornoy.adb, ada/src/ricemath_knots-dehornoy.ads, ada/src/ricemath_knots-laurent_ops.adb, ada/src/ricemath_knots-laurent_ops.ads, ada/tests/check_dehornoy_bracket.adb, ada/tests/check_dehornoy_bracket.ads, ada/tests/run_tests.adb, docs/ada.md, docs/worker-notes/demand-d0a5e1b99a9e4aada4d6d8bfcbfe7cab.md.
docs, CHANGELOG, check_pages ok, Ada tests 7/7. gnatprove running (not verified). All 11 functions were missing in Ada (none under another name).
- 2026-12-24T20:46:53Z launcher: no commit for 61 s; 672 s elapsed. Files changed so far: CHANGELOG.md, ada/src/ricemath_knots-bracket.adb, ada/src/ricemath_knots-bracket.ads, ada/src/ricemath_knots-dehornoy.adb, ada/src/ricemath_knots-dehornoy.ads, ada/src/ricemath_knots-laurent_ops.adb, ada/src/ricemath_knots-laurent_ops.ads, ada/tests/check_dehornoy_bracket.adb, ada/tests/check_dehornoy_bracket.ads, ada/tests/run_tests.adb, docs/ada.md, docs/pages/functions.md.
