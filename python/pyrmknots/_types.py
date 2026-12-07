"""Result types and input rules shared by the ctypes layer and the pyo3 module (no C library)."""

from dataclasses import make_dataclass
from enum import IntEnum

PdCode = make_dataclass("PdCode", [("crossings", tuple), ("signs", tuple, ())], frozen=True)
BraidWord = make_dataclass("BraidWord", [("strands", int), ("letters", tuple)], frozen=True)
LaurentPoly = make_dataclass("LaurentPoly", [("low", int), ("coeffs", tuple)], frozen=True)
Poly2 = make_dataclass("Poly2", [("coeffs", tuple)], frozen=True)
Ordering = IntEnum("Ordering", {"LESS": -1, "EQUAL": 0, "GREATER": 1})
CROSSINGS_MESSAGE = "crossings require four uint8 labels each"


class LibraryNotFoundError(OSError):
    """The configured or repository library could not be loaded."""


def pd_rows(value: object) -> tuple[tuple[int, ...], ...]:
    """Return the crossing rows of a PD code, a row sequence or a flat uint8 buffer.

    A buffer (bytes, bytearray, array.array("B"), memoryview) must be one-dimensional,
    C-contiguous, of format "B" and of a length that is a multiple of 4.
    """
    source = getattr(value, "crossings", value)
    try:
        view = memoryview(source)  # type: ignore[arg-type]
    except TypeError:
        return tuple(source)  # type: ignore[call-overload]
    if view.format != "B" or view.ndim != 1 or not view.c_contiguous or len(view) % 4:
        raise ValueError(CROSSINGS_MESSAGE)
    data = view.tobytes()
    return tuple(tuple(data[k : k + 4]) for k in range(0, len(data), 4))
