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
    "all_a_state_circles",
    "all_b_state_circles",
    "arf_invariant",
    "braid_closure",
    "braid_index_lower_bound",
    "braids_equal",
    "burau_matrix",
    "component_count",
    "conway_polynomial",
    "exponent_sum",
    "fox_coloring_count",
    "fox_coloring_count_mod",
    "handle_reduce",
    "homfly_polynomial",
    "is_alternating",
    "is_fox_colorable",
    "is_minus_adequate",
    "is_plus_adequate",
    "is_tricolorable",
    "is_trivial_braid",
    "jones_polynomial",
    "kauffman_bracket",
    "kink_count",
    "knot_determinant",
    "linking_number",
    "mirror",
    "remove_kinks",
    "seifert_circle_count",
    "sigma_compare",
    "writhe",
]
globals().update(
    {
        name: getattr(_functions, name, getattr(_errors, name, LibraryNotFoundError))
        for name in __all__
    }
)
