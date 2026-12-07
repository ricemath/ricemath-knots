# demand-636d57cd: KNOTS-PYTHON-PYO3-PYRMKNOTS-3 continuation
- Prior run left all code done; only measured ctypes vs pyo3 call-overhead numbers were missing.
- Plan: build the wheel and C library, time one cheap function through both layers, put numbers in docs/python.md and the commit message.
- Then run tools/gate.sh to confirm GATE GREEN.
- wrote python/examples/call_overhead.py; gate running in background to build wheel+venv
- 2026-12-07T22:56:21Z launcher: no commit for 60 s; 120 s elapsed. Files changed so far: docs/worker-notes/demand-636d57cd258d4dc1af1d1b6d7797cdce.md, python/examples/call_overhead.py.
- 2026-12-07T22:57:22Z launcher: no commit for 60 s; 180 s elapsed. Files changed so far: docs/worker-notes/demand-636d57cd258d4dc1af1d1b6d7797cdce.md, python/examples/call_overhead.py.
- 2026-12-07T22:58:22Z launcher: no commit for 60 s; 241 s elapsed. Files changed so far: docs/worker-notes/demand-636d57cd258d4dc1af1d1b6d7797cdce.md, python/examples/call_overhead.py.
- 2026-12-07T22:59:24Z launcher: no commit for 60 s; 302 s elapsed. Files changed so far: docs/worker-notes/demand-636d57cd258d4dc1af1d1b6d7797cdce.md, python/examples/call_overhead.py.
- 2026-12-07T23:00:24Z launcher: no commit for 60 s; 363 s elapsed. Files changed so far: docs/worker-notes/demand-636d57cd258d4dc1af1d1b6d7797cdce.md, python/examples/call_overhead.py.
