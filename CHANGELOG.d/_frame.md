# Changelog

- Docs: pages for Kotlin, PHP, Swift and Visual Basic (package in preparation), the Languages line links them, and the gate has one step for each folder; no library result changed.
- Docs: the C page has one set-up block before its first example (includes, `check`, the printing helpers and the diagrams `in` holds), taken from capi/examples/functions.c; a test compiles each example of the page after that block; no library result changed.

- Release: the source package is built by tools/python/build_sdist.sh, which moves the licence copies out of python/ for the maturin sdist build and puts them back at exit; the workflow job no longer copies them first, so the source package builds with its three licence files once each; no library result changed.

- Gate and platform run: the tests now run from the unpacked crate package, with no python3, node or git; tests of the repository itself (documents, lint, generators) are left out of the package and still run in the gate; no library result changed.

- Gate: gnatcheck now runs where installed (gate-bin is put on PATH), ada/gnatcheck.rules uses the four valid rules, and a non-zero exit makes the gate red with the findings; no Ada library result changed.

- Gate: the Ada AUnit tests now run (7 tests pass) and a missing gprbuild or AUnit fails the gate; no Ada library result changed.

## 0.1.2 (2026-12-14)

- New pages. Each function has a section in plain words with its inputs, its result, its errors and an example.
- No change to the functions or their results.

## Unreleased

<!-- parts -->
- CI: the GitHub check runs with corrected tool versions.

- Licence: NOTICE now holds the licence texts of the crates that compiled packages contain (the gate checks it with tools/third_party_notices.py); the wheel carries LICENSE-MIT, LICENSE-APACHE and NOTICE, and the gate checks them against the root files. No library result changed.

- CI: the GitHub gate runs for pushes to `main`, `dev-*` and `release/**`, for tags and for pull requests only; task branches are gated on the local machine before the merge.

- Python: the workflow `wheels.yml` builds a source package (no C library in it) and wheels for free-threaded Python 3.14t; both are named `extra-` and are not on PyPI.

- New user page `cobol/README.md` for COBOL: install, one example with its real output, errors, and every function with inputs, units and result. The gate builds and runs the COBOL tests and the example, and the COBOL link is in the Languages line of all pages.

- C release: new archives for Windows on ARM64 and for the levels x86-64-v3 and x86-64-v4 on Linux and Windows (x86-64); the normal archives stay baseline.

- Ada: new packages `Ricemath_Knots.Dehornoy` and `Ricemath_Knots.Bracket` with `Handle_Reduce`, `Is_Trivial_Braid`, `Braids_Equal`, `Sigma_Compare`, `Burau_Matrix`, `Kauffman_Bracket`, `Jones_Polynomial`, `All_A_State_Circles`, `All_B_State_Circles`, `Is_Plus_Adequate` and `Is_Minus_Adequate`, tested against the exact fixtures.

- New user page `r/README.md` for R: install, one example with its real output, errors, and every function with inputs, units and result. The R link in the Languages line of all pages now points to it.

- Python ctypes package with exact fixture replay, thread checks and a gate-checked example in `docs/python.md` (not published; no wheel).

- WebAssembly module and private JavaScript wrapper, with build instructions and a gate-checked Node example in `docs/wasm.md` (not published).

- C library `capi/` (static and shared library, no_std static library, generated header `capi/include/ricemath_knots.h`, every function, not published).

## 0.1.0 (not yet published)

Functions by module:

- `diagram`: `component_count`, `writhe`, `linking_number`.
- `braids`: `braid_closure`, `exponent_sum`.
- `bracket`: `kauffman_bracket`, `jones_polynomial`.
- `alexander`: `alexander_polynomial`, `conway_polynomial`, `knot_determinant`.
- `homfly`: `homfly_polynomial`.
- `dehornoy`: `handle_reduce`, `is_trivial_braid`, `braids_equal`, `sigma_compare`.
- `colorings`: `fox_coloring_count`, `is_tricolorable`.
- `moves`: `mirror`, `seifert_circle_count`, `is_alternating`.

Other entries:

- Repository seeded (gate, rules, licences, lint standard v1 from the first commit).
- Shared API: `PdCode` (checks, planarity, orientation and signs from the labels, `switched`,
  `smoothed`, `from_oriented`), `Roles`, `BraidWord`, the exact result types `LaurentPoly` and
  `Poly2`, `Error`.
- Every public function and constant of the function modules is exported at the crate root.
- Unit tests and the replay of every fixture row; specs for all functions; fixtures for all 20
  functions in `exact.tsv`; fixture, spec and lint checks in the gate.
- Validation report `docs/validation-report.json` (made by `examples/validation_report.rs`), checked
  by a gate step.

- C library: the shared library names itself (SONAME on Linux, install name on macOS) instead of the build folder, so a program linked with it starts on another machine; the release checks the name and runs the library from a folder with no build folder; no library result changed.

- Review gate scope: tools/gate_scope.py added; tools/gate.sh runs the shorter gate when SKYBUILD_REVIEW_BASE is set (a review only). The merge gate is unchanged.
