"""C layouts and prototypes, in C export order; no shared call buffers."""

import ctypes as ct
import importlib.util
import os
import sys
from pathlib import Path

from ._types import LibraryNotFoundError

Pd = type(
    "Pd",
    (ct.Structure,),
    {
        "_fields_": [
            ("count", ct.c_uint32),
            ("crossings", (ct.c_uint8 * 4) * 64),
            ("signs", ct.c_int8 * 64),
        ]
    },
)
Braid = type(
    "Braid",
    (ct.Structure,),
    {"_fields_": [("strands", ct.c_uint32), ("len", ct.c_uint32), ("letters", ct.c_int8 * 64)]},
)
Laurent = type(
    "Laurent",
    (ct.Structure,),
    {"_fields_": [("low", ct.c_int32), ("len", ct.c_uint32), ("coeffs", ct.c_int64 * 128)]},
)
Poly2 = type("Poly2", (ct.Structure,), {"_fields_": [("coeffs", (ct.c_int64 * 32) * 64)]})
Detail = type(
    "Detail",
    (ct.Structure,),
    {
        "_fields_": [
            ("code", ct.c_int32),
            ("set", ct.c_uint32),
            *[(n, ct.c_uint64) for n in ("expected", "found", "index")],
            *[(n, ct.c_double) for n in ("expected_value", "found_value")],
            ("field", ct.c_char * 32),
            ("reason", ct.c_char * 128),
        ]
    },
)
PROTOTYPES = [
    ("error_kind", [ct.c_int32], ct.c_int32),
    ("error_kind_name", [ct.c_int32], ct.c_char_p),
    ("version", [], ct.c_char_p),
]
# Input kinds followed by output kinds; detail is always last for fallible calls.
CALLS = [
    ("alexander_polynomial", [Pd], [Laurent]),
    ("conway_polynomial", [Pd], [Laurent]),
    ("knot_determinant", [Pd], [ct.c_uint64]),
    ("kauffman_bracket", [Pd], [Laurent]),
    ("jones_polynomial", [Pd], [Laurent]),
    ("is_tricolorable", [Pd], [ct.c_int32]),
    ("handle_reduce", [Braid], [Braid]),
    ("is_trivial_braid", [Braid], [ct.c_int32]),
    ("braids_equal", [Braid, Braid], [ct.c_int32]),
    ("sigma_compare", [Braid, Braid], [ct.c_int32]),
    ("fox_coloring_count", [Pd, ct.c_uint32], [ct.c_uint64, ct.c_uint64]),
    ("homfly_polynomial", [Pd], [Poly2]),
    ("component_count", [Pd], [ct.c_size_t]),
    ("writhe", [Pd], [ct.c_int32]),
    ("linking_number", [Pd, ct.c_size_t, ct.c_size_t], [ct.c_int32]),
    ("mirror", [Pd], [Pd]),
    ("seifert_circle_count", [Pd], [ct.c_size_t]),
    ("is_alternating", [Pd], [ct.c_int32]),
    ("braid_closure", [Braid], [Pd]),
    ("exponent_sum", [Braid], [ct.c_int32]),
    ("arf_invariant", [Pd], [ct.c_int32]),
    ("fox_coloring_count_mod", [Pd, ct.c_uint32], [ct.c_uint64, ct.c_uint64]),
    ("is_fox_colorable", [Pd, ct.c_uint32], [ct.c_int32]),
]
PROTOTYPES += [
    (
        name,
        [ct.POINTER(t) if issubclass(t, ct.Structure) else t for t in ins]
        + [ct.POINTER(t) for t in outs]
        + [ct.POINTER(Detail)],
        ct.c_int32,
    )
    for name, ins, outs in CALLS
]
PROTOTYPES += [
    (
        "burau_matrix",
        [
            ct.POINTER(Braid),
            ct.POINTER(ct.c_uint64),
            ct.c_size_t,
            ct.POINTER(Laurent),
            ct.POINTER(ct.c_size_t),
            ct.POINTER(Detail),
        ],
        ct.c_int32,
    )
]


def load() -> ct.CDLL:
    """Load the explicit override, else `_lib/`, else the repository one, else the module file.

    The module file is the pyo3 extension of this package; it holds the C exports (found
    without an import), so a source package needs no separate C library.

    A set `RICEMATH_KNOTS_LIB` is the only path tried, so a wrong override never falls back.
    """
    filename = {"darwin": "libricemath_knots_capi.dylib", "win32": "ricemath_knots_capi.dll"}.get(
        sys.platform, "libricemath_knots_capi.so"
    )
    here = Path(__file__).resolve()
    bundled = here.parent / "_lib" / filename
    fallback = here.parents[2] / "target/release" / filename
    configured = os.environ.get("RICEMATH_KNOTS_LIB")
    if configured is not None:
        candidates = [configured]
    else:
        candidates = [str(bundled)] if bundled.is_file() else []
        candidates.append(str(fallback))
        spec = importlib.util.find_spec(f"{__package__}._native_pyo3")
        module_file = spec.origin if spec is not None else None
        if module_file:
            candidates.append(module_file)
    module_file = None
    lib, failure = None, None
    for candidate in candidates:
        try:
            lib = ct.CDLL(candidate)
            break
        except OSError as error:
            failure = error
    if lib is None:
        msg = (
            f"RICEMATH_KNOTS_LIB={configured!r}; wheel library={bundled}; "
            f"repository library={fallback}; module file={module_file}: {failure}"
        )
        raise LibraryNotFoundError(msg) from failure
    for name, args, result in PROTOTYPES:
        function = getattr(lib, "rm_knots_" + name)
        function.argtypes, function.restype = args, result
    return lib


LIB = load()
