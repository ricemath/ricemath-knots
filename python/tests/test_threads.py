"""Compare independent concurrent calls with the serial fixture replay."""

from concurrent.futures import ThreadPoolExecutor
from time import monotonic

import ricemath_knots as k
from test_replay import build_call, decode_args, read_results, result_bits

from ricemath_knots._functions import FUNCTIONS


def snapshot(fields: list[str]) -> tuple:
    """Capture exact result words or the exception class, status and field name."""
    name = FUNCTIONS[int(fields[2])][0]
    call = build_call(name, decode_args(fields[4]))
    try:
        value = getattr(k, name)(*call)
    except k.KnotsError as error:
        return type(error), error.status, error.name
    return tuple(result_bits(name, call, value))


def test_threads_equal_serial() -> None:
    """Given eight workers, four replays equal serial bits and errors within 20 seconds."""
    start = monotonic()
    rows, end = read_results()
    assert len(rows) == end
    assert {int(row[2]) for row in rows} == set(range(len(FUNCTIONS)))
    serial = [snapshot(row) for row in rows]
    # The C library has no state. Each call makes its own detail struct;
    # ctypes releases the Python lock during the C call. No output buffer is shared.
    with ThreadPoolExecutor(max_workers=8) as pool:
        for repeat in range(4):
            for row, expected, actual in zip(rows, serial, pool.map(snapshot, rows), strict=True):
                assert actual == expected, (repeat, row[:4], expected, actual)
    assert monotonic() - start < 20
