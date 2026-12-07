# demand-636d57cd: KNOTS-PYTHON-PYO3-PYRMKNOTS-3 continuation
- Prior run left all code done; only measured ctypes vs pyo3 call-overhead numbers were missing.
- Plan: build the wheel and C library, time one cheap function through both layers, put numbers in docs/python.md and the commit message.
- Then run tools/gate.sh to confirm GATE GREEN.
- wrote python/examples/call_overhead.py; gate running in background to build wheel+venv
