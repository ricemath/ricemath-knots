# demand-bdc656cee66042558f9dc0ea96fd49c3
Fix post-check findings: pyright errors in python/tests/test_bdd_pyo3_package.py, vulture unused attr, and bloat (488 > 400 lines).
Plan: shrink the test file and lib.rs, reuse existing helpers, keep gate green.
