# Worker notes: deconflict KNOTS-SVERIF-FIX-R2-2-PROPERTY-STATEMENTS-D4 vs dev-001
- Plan: resolve conflict markers in docs/sverif/report.md and tests/sverif.rs, keeping both sides.
- Then run cargo test --test sverif and tools/gate.sh if feasible.
- No git commit/merge: the launcher commits the resolved tree.
- sverif.rs: kept both test blocks (HEAD D4 tests + dev D3 tests), joined with closing brace; compiling next
