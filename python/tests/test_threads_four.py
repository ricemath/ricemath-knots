"""Four threads replay the fixture rows with the same bits as one thread; the GIL state stays."""

import subprocess
import sys
from concurrent.futures import ThreadPoolExecutor

from test_threads import snapshot

from test_replay import read_results

WORKERS = 4


def test_four_threads_equal_one_thread() -> None:
    """Given four threads, each replay row has the same bits as the run in one thread."""
    rows, end = read_results()
    assert len(rows) == end
    serial = [snapshot(row) for row in rows]
    with ThreadPoolExecutor(max_workers=WORKERS) as pool:
        # Each worker takes a full copy of the rows, so the four threads run at the same time.
        runs = [pool.submit(lambda: [snapshot(row) for row in rows]) for _ in range(WORKERS)]
        for run in runs:
            assert run.result() == serial


def test_import_keeps_the_gil_state() -> None:
    """Given a Python with sys._is_gil_enabled that says False, the import leaves it False."""
    code = (
        "import sys\n"
        "check = getattr(sys, '_is_gil_enabled', None)\n"
        "before = check() if check is not None else None\n"
        "import pyrmathknots\n"
        "after = check() if check is not None else None\n"
        "assert before is not False or after is False, (before, after)\n"
    )
    done = subprocess.run([sys.executable, "-c", code], capture_output=True, text=True, check=False)
    assert done.returncode == 0, done.stderr
