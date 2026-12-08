"""Result types and input rules shared by the ctypes layer and the pyo3 module (no C library)."""

from dataclasses import make_dataclass
from enum import IntEnum
from typing import Any, cast

PdCode = make_dataclass("PdCode", [("crossings", tuple), ("signs", tuple, ())], frozen=True)
BraidWord = make_dataclass("BraidWord", [("strands", int), ("letters", tuple)], frozen=True)
LaurentPoly = make_dataclass("LaurentPoly", [("low", int), ("coeffs", tuple)], frozen=True)
Poly2 = make_dataclass("Poly2", [("coeffs", tuple)], frozen=True)
Ordering = IntEnum("Ordering", {"LESS": -1, "EQUAL": 0, "GREATER": 1})
CROSSINGS_MESSAGE = "crossings require four uint8 labels each"
# Public functions in C export order, with their parameter names. Kept here (no C library
# load), so a replay of the fixture results can run through the pyo3 module alone.
FUNCTIONS = [
    (name, params.split())
    for name, params in (
        ("alexander_polynomial", "pd"),
        ("conway_polynomial", "pd"),
        ("knot_determinant", "pd"),
        ("arf_invariant", "pd"),
        ("braid_closure", "b"),
        ("exponent_sum", "b"),
        ("fox_coloring_count", "pd p"),
        ("is_tricolorable", "pd"),
        ("fox_coloring_count_mod", "pd n"),
        ("is_fox_colorable", "pd n"),
        ("handle_reduce", "b"),
        ("is_trivial_braid", "b"),
        ("braids_equal", "a b"),
        ("sigma_compare", "a b"),
        ("burau_matrix", "b out"),
        ("component_count", "pd"),
        ("writhe", "pd"),
        ("linking_number", "pd i j"),
        ("kauffman_bracket", "pd"),
        ("jones_polynomial", "pd"),
        ("all_a_state_circles", "pd"),
        ("all_b_state_circles", "pd"),
        ("is_plus_adequate", "pd"),
        ("is_minus_adequate", "pd"),
        ("homfly_polynomial", "pd"),
        ("braid_index_lower_bound", "pd"),
        ("mirror", "pd"),
        ("seifert_circle_count", "pd"),
        ("is_alternating", "pd"),
        ("kink_count", "pd"),
        ("remove_kinks", "pd"),
    )
]


class LibraryNotFoundError(OSError):
    """The configured or repository library could not be loaded."""


def pd_rows(value: object) -> tuple[tuple[int, ...], ...]:
    """Return the crossing rows of a PD code, a row sequence or a flat uint8 buffer.

    A buffer (bytes, bytearray, array.array("B"), memoryview) must be one-dimensional,
    C-contiguous, of format "B" and of a length that is a multiple of 4.
    """
    source = cast("Any", getattr(value, "crossings", value))
    try:
        view = memoryview(source)
    except TypeError:
        return tuple(source)
    if view.format != "B" or view.ndim != 1 or not view.c_contiguous or len(view) % 4:
        raise ValueError(CROSSINGS_MESSAGE)
    data = view.tobytes()
    return tuple(tuple(data[k : k + 4]) for k in range(0, len(data), 4))
