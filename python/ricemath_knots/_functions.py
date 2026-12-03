"""Table-driven functions and immutable exact results."""

import ctypes as ct
from collections.abc import Callable, Sequence
from dataclasses import make_dataclass
from enum import IntEnum
from inspect import Parameter, Signature

from . import _native as n
from ._errors import check

PdCode = make_dataclass("PdCode", [("crossings", tuple), ("signs", tuple, ())], frozen=True)
BraidWord = make_dataclass("BraidWord", [("strands", int), ("letters", tuple)], frozen=True)
LaurentPoly = make_dataclass("LaurentPoly", [("low", int), ("coeffs", tuple)], frozen=True)
Poly2 = make_dataclass("Poly2", [("coeffs", tuple)], frozen=True)
Ordering = IntEnum("Ordering", {"LESS": -1, "EQUAL": 0, "GREATER": 1})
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
# Exports added after the part 1 table: same shape as n.CALLS, registered once here.
EXTRA_CALLS = [
    ("all_a_state_circles", [n.Pd], [ct.c_size_t]),
    ("all_b_state_circles", [n.Pd], [ct.c_size_t]),
    ("is_plus_adequate", [n.Pd], [ct.c_int32]),
    ("is_minus_adequate", [n.Pd], [ct.c_int32]),
    ("braid_index_lower_bound", [n.Pd], [ct.c_size_t]),
    ("kink_count", [n.Pd], [ct.c_size_t]),
    ("remove_kinks", [n.Pd], [n.Pd, ct.c_size_t]),
]
for _name, _ins, _outs in EXTRA_CALLS:
    _function = getattr(n.LIB, "rm_knots_" + _name)
    _function.argtypes, _function.restype = (
        [
            *[ct.POINTER(t) if issubclass(t, ct.Structure) else t for t in _ins],
            *[ct.POINTER(t) for t in _outs],
            ct.POINTER(n.Detail),
        ],
        ct.c_int32,
    )
    n.CALLS.append((_name, _ins, _outs))


def _input(kind: type, value: object) -> object:
    if kind is n.Pd:
        rows = tuple(getattr(value, "crossings", value))
        if any(len(row) != 4 or any(not 0 <= x <= 255 for x in row) for row in rows):
            msg = "crossings require four uint8 labels each"
            raise ValueError(msg)
        return n.Pd(len(rows), ((ct.c_uint8 * 4) * 64)(*(tuple(row) for row in rows[:64])))
    if kind is n.Braid:
        if not 0 <= value.strands <= 0xFFFFFFFF or any(not -128 <= x <= 127 for x in value.letters):
            msg = "braid fields exceed their C integer range"
            raise ValueError(msg)
        return n.Braid(value.strands, len(value.letters), (ct.c_int8 * 64)(*value.letters[:64]))
    if not isinstance(value, int) or not 0 <= value <= 0xFFFFFFFF:
        msg = "modulus requires a uint32 integer"
        raise ValueError(msg)
    return value


def _result(value: object) -> object:
    if isinstance(value, n.Laurent):
        return LaurentPoly(value.low, tuple(value.coeffs[: value.len]))
    if isinstance(value, n.Poly2):
        return Poly2(tuple(tuple(row) for row in value.coeffs))
    if isinstance(value, n.Pd):
        return PdCode(
            tuple(tuple(row) for row in value.crossings[: value.count]),
            tuple(value.signs[: value.count]),
        )
    if isinstance(value, n.Braid):
        return BraidWord(value.strands, tuple(value.letters[: value.len]))
    return value.value


def _factory(name: str, params: list[str]) -> Callable[..., object]:
    kinds = {
        "pd": PdCode | Sequence[Sequence[int]],
        "a": BraidWord,
        "b": BraidWord,
        "out": list[LaurentPoly],
    }
    returns = {
        "alexander_polynomial": LaurentPoly,
        "conway_polynomial": LaurentPoly,
        "braid_closure": PdCode,
        "handle_reduce": BraidWord,
        "sigma_compare": Ordering,
        "kauffman_bracket": LaurentPoly,
        "jones_polynomial": LaurentPoly,
        "homfly_polynomial": Poly2,
        "mirror": PdCode,
        "remove_kinks": tuple[PdCode, int],
    }
    answer = returns.get(name, bool if name.startswith("is_") or name == "braids_equal" else int)
    annotations = {p: kinds.get(p, int) for p in params}
    signature = Signature(
        [Parameter(p, Parameter.POSITIONAL_OR_KEYWORD, annotation=annotations[p]) for p in params],
        return_annotation=answer,
    )

    def call(*args: object, **kwargs: object) -> object:
        bound = signature.bind(*args, **kwargs)
        values = list(bound.arguments.values())
        detail = n.Detail()
        if name == "burau_matrix":
            braid, target = _input(n.Braid, values[0]), values[1]
            output, written = (n.Laurent * len(target))(), ct.c_size_t()
            check(
                n.LIB.rm_knots_burau_matrix(
                    ct.byref(braid),
                    (ct.c_uint64 * 33280)(),
                    len(target),
                    output,
                    ct.byref(written),
                    ct.byref(detail),
                ),
                detail,
            )
            target[: written.value] = [_result(p) for p in output[: written.value]]
            return written.value
        _, inputs, outputs = next(row for row in n.CALLS if row[0] == name)
        converted = [_input(t, v) for t, v in zip(inputs, values, strict=True)]
        result = [t() for t in outputs]
        check(
            getattr(n.LIB, "rm_knots_" + name)(
                *[ct.byref(v) if isinstance(v, ct.Structure) else v for v in converted],
                *[ct.byref(v) for v in result],
                ct.byref(detail),
            ),
            detail,
        )
        if name == "remove_kinks":
            return _result(result[0]), result[1].value
        if len(result) == 2:
            return result[0].value + (result[1].value << 64)
        value = _result(result[0])
        return (
            Ordering(value)
            if name == "sigma_compare"
            else bool(value)
            if name.startswith("is_") or name == "braids_equal"
            else value
        )

    call.__name__, call.__doc__, call.__signature__ = (
        name,
        f"Call {name}; raise KnotsError on C failure.",
        signature,
    )
    call.__annotations__ = dict(annotations, return_annotation=answer)
    call.__annotations__["return"] = call.__annotations__.pop("return_annotation")
    return call


globals().update({name: _factory(name, params) for name, params in FUNCTIONS})
