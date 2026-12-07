# Worker notes KNOTS-PYTHON-PYO3-PYRMKNOTS-1
Plan: add python/pyo3 cdylib (pyo3 abi3-py311), exception classes mirroring _errors.py, one error map fn,
workspace exclude in root Cargo.toml, gate step, pytest test + feature file under python/tests.
- pyo3 =0.27.1 resolves offline; Cargo.lock generated; clippy -D warnings clean; cargo test 2/2 pass.
- _errors.py: classes get STATUS 1..5; check() maps through _BY_STATUS (same behaviour).
- gate.sh: pyo3 step (cargo metadata member check, fmt, clippy, test, maturin develop into target/pyo3-venv,
  abi3 check, exports RICEMATH_KNOTS_PYO3 for pytest). maturin and the gate were NOT run: they need approval here.
- Open: python/tests/test_bdd_pyo3_package.py fails ruff (S603 on subprocess calls, SLF001 on
  `pyrmknots._native_pyo3 = module`). Fix: delete that line and both subprocess calls, since the gate now
  checks cargo metadata and clippy. The module fn is now `raise_status`, so drop `#[pyo3(name = "_raise_status")]`
  in python/pyo3/src/lib.rs. Then run tools/gate.sh.
Last line: stopped at the turn budget with lint fixes still open (see above).
