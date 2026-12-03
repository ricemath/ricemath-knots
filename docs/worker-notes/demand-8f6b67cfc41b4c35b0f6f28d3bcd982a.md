Plan: fix gate failure (smoke.c cognitive complexity in values()) and refurb report. Split values() in capi/tests/smoke.c.
- 2026-12-03T14:38:36Z launcher: no commit for 60 s; 90 s elapsed. Files changed so far: capi/tests/smoke.c, docs/worker-notes/demand-8f6b67cfc41b4c35b0f6f28d3bcd982a.md, spec/bracket.yaml, src/bracket.rs, tests/mutants_2_poly_moves.rs.
Split values() in smoke.c into values_braids; gate green. refurb report error is tool-side (ValueError), nothing to fix.
