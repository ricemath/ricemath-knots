Plan: verify blood poly port state, gate_scope entry, changelog, feature file; start 22:59:57
- 2027-01-01T23:01:55Z launcher: no commit for 60 s; 121 s elapsed. Files changed so far: CHANGELOG.d/knots-blood-poly.md, docs/worker-notes/demand-79a8c45fc81a40dea2d6acc6a95397e8.md, tests/features/blood_poly_gate.feature.
Done: blood check/lint/test(54)/replay(1348 lines) green by hand; added changelog part + feature file; capi soname test needs prebuilt lib (gate builds it). Not run: tools/gate.sh, false-table variants, Blood missing-PATH run.
