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
    "alexander_polynomial",
    "conway_polynomial",
    "knot_determinant",
    "arf_invariant",
    "braid_closure",
    "exponent_sum",
    "fox_coloring_count",
    "is_tricolorable",
    "fox_coloring_count_mod",
    "is_fox_colorable",
    "handle_reduce",
    "is_trivial_braid",
    "braids_equal",
    "sigma_compare",
    "burau_matrix",
]
globals().update(
    {
        name: getattr(_functions, name, getattr(_errors, name, LibraryNotFoundError))
        for name in __all__
    }
)
