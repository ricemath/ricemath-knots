# demand-bdc656cee66042558f9dc0ea96fd49c3
Fix post-check findings: pyright errors in python/tests/test_bdd_pyo3_package.py, vulture unused attr, and bloat (488 > 400 lines).
Plan: shrink the test file and lib.rs, reuse existing helpers, keep gate green.
- rewrote lib.rs (rustfmt::skip table, merged helpers) and test file (pyright fixes, cargo helper); next: lint+build
- clippy/fmt/cargo test green; maturin develop needs approval, running tools/gate.sh instead
- test file: ruff check+format clean, STATUS read via vars(type(...)); gate running
- waiting on gate; diff now ~384 lines (lib.rs 155, test 102, pyproject 11)
- last: turn budget spent while gate still in cargo test; pyo3 fmt/clippy/cargo test and ruff check/format green; pyright/vulture/maturin not runnable here (need approval)
