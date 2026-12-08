"""Time one call through the ctypes layer and through the pyo3 module.

Run with the installed wheel and RICEMATH_KNOTS_LIB set to the C library:
    RICEMATH_KNOTS_LIB=target/release/libricemath_knots_capi.so \
        target/wheel-venv/bin/python python/examples/call_overhead.py
"""

import timeit

from pyrmathknots import _functions, _native_pyo3
from pyrmathknots._types import BraidWord

SMALL = BraidWord(2, (1, 1, 1))
LARGE = BraidWord(4, (1, -2, 3, 1, -2, 3, 1, -2, 3, 1, -2, 3))


def per_call_us(func: object, *args: object) -> float:
    """Return the best time of one call in microseconds."""
    number = 300
    best = min(timeit.repeat(lambda: func(*args), number=number, repeat=3))  # type: ignore[operator]
    return best / number * 1e6


def main() -> None:
    """Print the per-call time of each layer."""
    for label, braid in (("3-crossing", SMALL), ("12-crossing", LARGE)):
        pd_c = _functions.braid_closure(braid)
        pd_r = _native_pyo3.braid_closure(braid)
        for name in ("writhe", "jones_polynomial"):
            c = per_call_us(getattr(_functions, name), pd_c)
            r = per_call_us(getattr(_native_pyo3, name), pd_r)
            print(f"{name:18} {label:12} ctypes {c:8.2f} us  pyo3 {r:8.2f} us  ratio {c / r:5.2f}")


if __name__ == "__main__":
    main()
