"""Exact knot invariants through the repository C library (Python 3.10+)."""

from . import _errors, _functions
from ._native import LIB, LibraryNotFoundError

__version__ = LIB.rm_knots_version().decode()
__all__ = [
    "BraidWord",
    "PdCode",
    "LaurentPoly",
    "Poly2",
    "Ordering",
    "KnotsError",
    "InvalidInputError",
    "NoValueError",
    "NullPointerError",
    "PanicError",
    "UnknownError",
    "LibraryNotFoundError",
    *[name for name, _ in _functions.FUNCTIONS],
]
globals().update(
    {
        name: getattr(_functions, name, getattr(_errors, name, LibraryNotFoundError))
        for name in __all__
    }
)
