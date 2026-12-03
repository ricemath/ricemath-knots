Plan: port error.rs, braid.rs, pd.rs to Perl (Error.pm, Braid.pm, Pd.pm), add t/lib/Fixture.pm and t/12-braid.t.
The task lists 0 fixture functions; the test replays the exact.tsv rows of component_count (PdCode::new errors and values) plus edge cases of the Rust unit tests.
Edits: Knots.pm (load, EXPORT_OK), MANIFEST. Only files under perl/.
- 2026-12-03T08:01:47Z launcher: no commit for 60 s; 276 s elapsed. Files changed so far: docs/worker-notes/demand-96cd5dd4b49242c1a0e86bd394a3e3cb.md, perl/MANIFEST, perl/lib/Math/RiceMath/Knots.pm, perl/lib/Math/RiceMath/Knots/Braid.pm, perl/lib/Math/RiceMath/Knots/Error.pm, perl/lib/Math/RiceMath/Knots/Pd.pm, perl/t/12-braid.t, perl/t/lib/Fixture.pm.
- tests pass (72 component_count rows replayed); lint checks run; gate running
- lint clean (perlcritic, perltidy, podchecker); committing; waiting for full gate
