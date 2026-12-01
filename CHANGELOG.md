# Changelog

## Unreleased

- Repository seeded (gate, rules, licences, lint standard v1 from the first commit).
- Shared API: `PdCode` (checks, planarity, orientation and signs from the labels, `switched`,
  `smoothed`, `from_oriented`), `Roles`, `BraidWord`, the exact result types `LaurentPoly` and
  `Poly2`, `Error`.
- `diagram` (`component_count`, `writhe`, `linking_number`) and `braids` (`braid_closure`,
  `exponent_sum`). Unit tests and the replay of every fixture row.
- Stub modules and specs for the other 15 functions; fixtures for all 20 functions in `exact.tsv`;
  fixture, spec and lint checks in the gate.
