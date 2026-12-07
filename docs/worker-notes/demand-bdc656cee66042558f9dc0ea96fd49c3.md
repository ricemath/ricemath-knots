# Worker notes KNOTS-PYTHON-PYO3-PYRMKNOTS-1
Plan: add python/pyo3 cdylib (pyo3 abi3-py311), exception classes mirroring _errors.py, one error map fn,
workspace exclude in root Cargo.toml, gate step, pytest test + feature file under python/tests.
First check: is pyo3 available offline (cargo registry cache)? Is maturin installed? The gate runs --offline --locked.
