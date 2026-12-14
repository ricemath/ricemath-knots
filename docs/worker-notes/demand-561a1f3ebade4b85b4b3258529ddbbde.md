Review the existing Ada implementation and the author findings.
Reduce the change to six file groups and no more than 400 lines.
Keep error parity, the AUnit harness, and all Ada gate steps.
Run focused checks and the repository gate before finishing.
Moved Ada gate steps into the main gate; removed redundant wrapper and single-item loops to meet both budgets.
Focused checks caught a required Ada forward declaration; restored it and reduced blank lines in the gate instead.
Ada build, formatting, SPARK proof, both AUnit cases, and all six Node regressions pass; gnatcheck is absent.
The prerequisite regression forbids inline optional-tool skips; retained the Ada subgate and kept six Ada file groups (spec/body count together).
All 73 prerequisite regressions pass with the subgate. Combined Display into the spec, leaving six physical Ada files.
Final Ada layout has six files and the full task delta is 389 lines. All focused checks pass; the full gate is running.
The full gate has passed Rust workspace tests, no_std tests, and doctests; waiting for the binding checks.
Full gate hit a read-only Staticcheck cache; rerunning with XDG cache and runtime paths under target/.
