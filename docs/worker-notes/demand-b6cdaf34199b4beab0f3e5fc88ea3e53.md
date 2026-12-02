I will generate the C header from the Rust exports and add a C99 smoke program.
I will preserve existing gate steps and append the four requested checks.
I will test stale-header and layout-drift detection, then run the full project gate.
Only task paths and this required worker record will change; no git writes are used.
Read the Rust boundary, all macro shapes and layout tests; smoke compilation fails as expected before the generated header exists. Next: implement strict generation and append gate checks.
Added smoke checks first, then generator and appended gate steps. Initial parser stopped at a conversion expression's closing parenthesis; anchored macro endings to complete invocation lines and am checking generation/lints/build.
Focused strict C99 build passes: 44 checks across all 23 exports. Python lint passes; header includes five structs and optional detail pointers. Replaced a slow regex export-count check with a direct length check; next are deliberate drift probes and full gate.
Both required negative probes passed: hand-edited declaration gives exit 1 and exact stale message; generator emitting uint16_t count makes smoke exit 1 with three layout failures. Restored both files. First gate caught a Python lint issue, now fixed; rerunning gate.
C lint caught combined declarations; split them without suppressions. Added in-memory rejection probes for missing detail in both export macros, unknown constant/field types and unknown macro shapes; all reject with source line numbers. Next: rerun full gate.
Strict C lint, C11/C++11 header parsing and ASan/UBSan now pass. Added gate steps passed independently in 14.857 s (host release cached, thumb static library compiled in 12.21 s), including 44 smoke checks and the installed microcontroller target. Full gate is running existing Rust tests.
- 2026-12-02T10:29:45Z launcher: no commit for 60 s; 426 s elapsed. Files changed so far: capi/include/ricemath_knots.h, capi/tests/smoke.c, docs/worker-notes/demand-b6cdaf34199b4beab0f3e5fc88ea3e53.md, tools/gate.sh, tools/gen_capi.py.
