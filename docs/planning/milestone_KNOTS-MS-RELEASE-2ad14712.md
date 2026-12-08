# Milestone KNOTS-MS-RELEASE-2ad14712: Release: the next version

- KNOTS-NPM-PACKAGE-AND-TRUSTED-PUBLISH-JOB | npm package @ricemath/knots: ship the .wasm, load() with no argument, npm publish job (trusted publishing) | 07b9d04f3edabe48b4a5a968ce5d1c7c0d5558ca
- KNOTS-PYTHON-PYO3-PYRMATHKNOTS | Python pyrmathknots by pyo3: a compiled module with the same names as the ctypes package, inside the same wheel | none (closed without a recorded merge)
  - KNOTS-PYTHON-PYO3-PYRMATHKNOTS-1 | pyo3 package python/pyo3 with module pyrmathknots._native_pyo3 and the exception classes of _errors.py | 6a60a387ffeccf431a37d90f901ed28176eaa4ae
    - KNOTS-PYTHON-WHEEL-PYRMATHKNOTS | Python wheel pyrmathknots: the Rust C library inside a platform wheel, import package pyrmathknots, gate step, wheel workflow | e887a7eb16f17bd84339c563d1dfd6d69c67e038
  - KNOTS-PYTHON-PYO3-PYRMATHKNOTS-2 | pyo3 module: every public ctypes function with the same names, parameters, defaults and f64/f32 forms; pyrmathknots import switch and .pyi stubs | 827660d17ade04135ee02cb42218b1bc876168b9
  - KNOTS-PYTHON-PYO3-PYRMATHKNOTS-3 | pyo3 replay with equal bits, maturin abi3 wheel holding the pyo3 module and the ctypes layer, wheels workflow, gate wheel step and docs | e00ecc4bd97ec6290779f9faa2c2d9c12487d79e
