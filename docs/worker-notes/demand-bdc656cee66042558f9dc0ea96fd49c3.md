# demand-bdc656cee66042558f9dc0ea96fd49c3
Fix post-check findings: pyright errors in python/tests/test_bdd_pyo3_package.py, vulture unused attr, and bloat (488 > 400 lines).
Plan: shrink the test file and lib.rs, reuse existing helpers, keep gate green.
- rewrote lib.rs (rustfmt::skip table, merged helpers) and test file (pyright fixes, cargo helper); next: lint+build
- clippy/fmt/cargo test green; maturin develop needs approval, running tools/gate.sh instead
- test file: ruff check+format clean, STATUS read via vars(type(...)); gate running
- waiting on gate; diff now ~384 lines (lib.rs 155, test 102, pyproject 11)
- last: turn budget spent while gate still in cargo test; pyo3 fmt/clippy/cargo test and ruff check/format green; pyright/vulture/maturin not runnable here (need approval)
- 2026-12-07T20:03:03Z launcher: no commit for 60 s; 211 s elapsed. Files changed so far: Cargo.toml, docs/worker-notes/demand-bdc656cee66042558f9dc0ea96fd49c3.md, python/pyo3/Cargo.lock, python/pyo3/Cargo.toml, python/pyo3/pyproject.toml, python/pyo3/src/lib.rs, python/pyrmknots/_errors.py, python/tests/features/pyo3_package.feature, python/tests/test_bdd_pyo3_package.py, tools/gate.sh.
- 2026-12-07T20:04:05Z launcher: no commit for 60 s; 272 s elapsed. Files changed so far: Cargo.toml, docs/worker-notes/demand-bdc656cee66042558f9dc0ea96fd49c3.md, python/pyo3/Cargo.lock, python/pyo3/Cargo.toml, python/pyo3/pyproject.toml, python/pyo3/src/lib.rs, python/pyrmknots/_errors.py, python/tests/features/pyo3_package.feature, python/tests/test_bdd_pyo3_package.py, tools/gate.sh.
- 2026-12-07T20:05:05Z launcher: no commit for 60 s; 332 s elapsed. Files changed so far: Cargo.toml, docs/worker-notes/demand-bdc656cee66042558f9dc0ea96fd49c3.md, python/pyo3/Cargo.lock, python/pyo3/Cargo.toml, python/pyo3/pyproject.toml, python/pyo3/src/lib.rs, python/pyrmknots/_errors.py, python/tests/features/pyo3_package.feature, python/tests/test_bdd_pyo3_package.py, tools/gate.sh.
- 2026-12-07T20:06:06Z launcher: no commit for 60 s; 393 s elapsed. Files changed so far: Cargo.toml, docs/worker-notes/demand-bdc656cee66042558f9dc0ea96fd49c3.md, python/pyo3/Cargo.lock, python/pyo3/Cargo.toml, python/pyo3/pyproject.toml, python/pyo3/src/lib.rs, python/pyrmknots/_errors.py, python/tests/features/pyo3_package.feature, python/tests/test_bdd_pyo3_package.py, tools/gate.sh.
