"""Four threads replay the fixture rows with the same bits as one thread; the GIL state stays."""

import importlib
import sys
from concurrent.futures import ThreadPoolExecutor

import pytest

WORKERS = 4
# Read before the first import of the package (the imports below go through import_module).
GIL_CHECK = getattr(sys, "_is_gil_enabled", None)
GIL_BEFORE = GIL_CHECK() if GIL_CHECK is not None else None
replay = importlib.import_module("test_replay")
threads = importlib.import_module("test_threads")


def replay_all(rows: list[list[str]]) -> list[tuple]:
    """Replay every row once, in the calling thread."""
    return [threads.snapshot(row) for row in rows]


def test_four_threads_equal_one_thread() -> None:
    """Given four threads, each replay row has the same bits as the run in one thread."""
    rows, end = replay.read_results()
    assert len(rows) == end
    serial = replay_all(rows)
    with ThreadPoolExecutor(max_workers=WORKERS) as pool:
        # Each worker takes a full copy of the rows, so the four threads run at the same time.
        runs = [pool.submit(replay_all, rows) for _ in range(WORKERS)]
        for run in runs:
            assert run.result() == serial


def test_import_keeps_the_gil_state() -> None:
    """Given sys._is_gil_enabled is False before the import, it is still False after it."""
    if GIL_BEFORE is not False:
        pytest.skip("this Python has no sys._is_gil_enabled, or the GIL is on before the import")
    importlib.import_module("pyrmathknots")
    assert GIL_CHECK is not None
    assert GIL_CHECK() is False
