# Worker notes: demand-3250d7a66ab84e33a92db6ecedba32dc

Task KNOTS-PYTHON-WHEEL-PYRMKNOTS, revision 3. Review finding: gate fails because
check_lints rejects a noqa comment in python/setup.py. Plan: remove the noqa comment
by restructuring the code so ruff does not need it, then run tools/gate.sh until GATE GREEN.

- start: found the finding; searching for noqa in python/.
