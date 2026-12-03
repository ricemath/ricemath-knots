Plan: port error.rs, braid.rs, pd.rs to Perl (Error.pm, Braid.pm, Pd.pm), add t/lib/Fixture.pm and t/12-braid.t.
The task lists 0 fixture functions; the test replays the exact.tsv rows of component_count (PdCode::new errors and values) plus edge cases of the Rust unit tests.
Edits: Knots.pm (load, EXPORT_OK), MANIFEST. Only files under perl/.
