Task: port Rust polynomial value types to the Perl distribution.
Read repository rules and existing APIs; write failing Perl tests first.
Implement only named Perl files, verify focused tests and project gate.
Record replay count and any validation limits here for the launcher.
Read Rust polynomial methods and prior Perl APIs. No free functions belong to poly; replay polynomial result encodings and test checked methods directly.
- 2026-12-03T08:41:30Z launcher: no commit for 60 s; 452 s elapsed. Files changed so far: docs/worker-notes/demand-3c9e0b0b0e284f12ae5fa6cfe80ba70b.md, perl/t/13-poly.t.
New test failed on missing exports before implementation. Implemented both types using core Math::BigInt for checked i64/i128 arithmetic; running focused tests.
Focused tests pass in 2.4 seconds (467 top-level assertions/subtests). Formatting changed Perl files and checking lint before the full gate.
