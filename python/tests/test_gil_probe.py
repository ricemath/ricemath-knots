"""The import of the package does not turn the GIL on again."""

import subprocess
import sys
import sysconfig
from pathlib import Path

PROBE = Path(__file__).with_name("gil_probe.py")


def judge(pair: tuple[bool, bool], *, free_threaded: bool) -> bool:
    """Return True when the pair is right for this kind of Python."""
    before, after = pair
    return (not before and not after) if free_threaded else before == after


def run_probe() -> tuple[bool, bool]:
    """Run the probe in a fresh process and return its two values."""
    done = subprocess.run(
        ["/usr/bin/env", sys.executable, str(PROBE)], capture_output=True, text=True, check=True, timeout=60
    )
    before, after = (word == "True" for word in done.stdout.split())
    return before, after


def test_gil_state_is_kept_by_the_import() -> None:
    """Given a fresh process, the GIL state is the same before and after the import."""
    free_threaded = bool(sysconfig.get_config_var("Py_GIL_DISABLED"))
    assert judge(run_probe(), free_threaded=free_threaded)


def test_judge_finds_a_wrong_pair() -> None:
    """Given a wrong pair, the compare function says no."""
    assert not judge((False, True), free_threaded=False)
    assert not judge((True, True), free_threaded=True)
    assert not judge((False, True), free_threaded=True)
    assert judge((True, True), free_threaded=False)
    assert judge((False, False), free_threaded=True)
