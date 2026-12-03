"""Exact knot invariants through the repository C library (Python 3.10+)."""

from . import _errors, _functions
from ._native import LIB, LibraryNotFoundError

__version__ = LIB.rm_knots_version().decode()
__all__ = [
    "BraidWord",
    "InvalidInputError",
    "KnotsError",
    "LaurentPoly",
    "LibraryNotFoundError",
    "NoValueError",
    "NullPointerError",
    "Ordering",
    "PanicError",
    "PdCode",
    "Poly2",
    "UnknownError",
    "alexander_polynomial",
    "arf_invariant",
    "braid_closure",
    "braids_equal",
    "burau_matrix",
    "conway_polynomial",
    "exponent_sum",
    "fox_coloring_count",
    "fox_coloring_count_mod",
    "handle_reduce",
    "is_fox_colorable",
    "is_tricolorable",
    "is_trivial_braid",
    "knot_determinant",
    "sigma_compare",
]
globals().update(
    {
        name: getattr(_functions, name, getattr(_errors, name, LibraryNotFoundError))
        for name in __all__
    }
)
