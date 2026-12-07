"""Exact knot invariants through the repository C library (Python 3.10+)."""

from importlib import import_module
from types import ModuleType

from . import _types
from ._types import LibraryNotFoundError

_impl: ModuleType | None
try:
    _impl = import_module(__name__ + "._native_pyo3")
except ImportError:
    _impl = None
if _impl is None:
    from . import _errors, _functions
    from ._native import LIB

    __version__ = LIB.rm_knots_version().decode()
    _sources = (_functions, _errors, _types)
else:
    __version__ = _impl.__version__
    _sources = (_impl, _types)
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
        name: next(getattr(m, name) for m in _sources if hasattr(m, name))
        for name in __all__
        if name != "LibraryNotFoundError"
    }
)
