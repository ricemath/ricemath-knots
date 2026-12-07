# Worker notes: demand-3250d7a66ab84e33a92db6ecedba32dc

Task KNOTS-PYTHON-WHEEL-PYRMKNOTS, revision 3. Review finding: gate fails because
check_lints rejects a noqa comment in python/setup.py. Plan: remove the noqa comment
by restructuring the code so ruff does not need it, then run tools/gate.sh until GATE GREEN.

- start: found the finding; searching for noqa in python/.
- 2026-12-07T19:25:36Z launcher: no commit for 60 s; 90 s elapsed. Files changed so far: docs/worker-notes/demand-3250d7a66ab84e33a92db6ecedba32dc.md, python/setup.py.
- 2026-12-07T19:26:36Z launcher: no commit for 60 s; 150 s elapsed. Files changed so far: docs/worker-notes/demand-3250d7a66ab84e33a92db6ecedba32dc.md, python/setup.py.
- 2026-12-07T19:27:37Z launcher: no commit for 60 s; 210 s elapsed. Files changed so far: docs/worker-notes/demand-3250d7a66ab84e33a92db6ecedba32dc.md, python/setup.py.
- setup.py: cargo now runs through build_py.spawn with --manifest-path; noqa removed; ruff clean.
- gate then failed test_project_documentation: README Python section lacked "unpublished"; added one sentence.
- last: tools/gate.sh exit 0, last line GATE GREEN, wheel step built pyrmknots-0.1.0-py3-none-linux_x86_64.whl and replay passed (3 passed).
- 2026-12-07T19:29:37Z launcher: no commit for 60 s; 331 s elapsed. Files changed so far: README.md, docs/worker-notes/demand-3250d7a66ab84e33a92db6ecedba32dc.md, python/setup.py.
- 2026-12-07T19:30:37Z launcher: no commit for 60 s; 391 s elapsed. Files changed so far: README.md, docs/worker-notes/demand-3250d7a66ab84e33a92db6ecedba32dc.md, python/setup.py.
