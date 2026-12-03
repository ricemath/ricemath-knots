"""Replay the sixteen part 2 functions against bits from one run of the Rust core."""

import ctypes as ct
import os
import struct
from pathlib import Path

import pytest
import ricemath_knots as k
from ricemath_knots import _native as n
from ricemath_knots._functions import FUNCTIONS, _input

FIRST = 15


def _decode(text: str) -> list[int]:
    # The hex words are f64 bit patterns written by the Rust core run (fixture_results).
    return (
        []
        if text == "-"
        else [int(struct.unpack(">d", bytes.fromhex(h))[0]) for h in text.split(",")]
    )


def _cases() -> list[list[str]]:
    seen, rows = {}, []
    for line in Path(os.environ["RICEMATH_KNOTS_RESULTS"]).read_text().splitlines():
        fields = line.split("\t")
        if fields[0] != "R" or int(fields[2]) < FIRST or fields[6] != "0":
            continue
        if seen.get(fields[2], 0) < 2:
            rows.append(fields)
            seen[fields[2]] = seen.get(fields[2], 0) + 1
    assert len(rows) == 2 * len(FUNCTIONS[FIRST:])
    return rows


def _number(value: int) -> str:
    return struct.pack(">d", value).hex()


def _raw(value: int) -> str:
    return f"{value & ((1 << 64) - 1):016x}"


def _bits(value: object) -> list[str]:
    if isinstance(value, k.LaurentPoly):
        return [_number(value.low), _number(len(value.coeffs)), *map(_raw, value.coeffs)]
    if isinstance(value, k.Poly2):
        terms = [
            (v, z, value.coeffs[v + 32][z + 12])
            for v in range(-32, 32)
            for z in range(-12, 20)
            if value.coeffs[v + 32][z + 12]
        ]
        return [
            _number(len(terms)),
            *[w for v, z, c in terms for w in (_number(v), _number(z), _raw(c))],
        ]
    if isinstance(value, k.PdCode):
        return [
            _number(len(value.crossings)),
            *[_number(x) for row in value.crossings for x in row],
            *[_number(x) for x in value.signs],
        ]
    if isinstance(value, tuple):
        return [*_bits(value[0]), _number(value[1])]
    return [_number(value)]


@pytest.mark.parametrize("row", _cases(), ids=lambda row: ":".join(row[1:4]))
def test_native_bits(row: list[str]) -> None:
    """Given valid inputs, each function returns the Rust core result bits."""
    index, args = int(row[2]), _decode(row[4])
    name, _ = FUNCTIONS[index]
    extra = [args.pop(0), args.pop(0)] if name == "linking_number" else []
    pd = [args[i : i + 4] for i in range(0, len(args), 4)]
    assert _bits(getattr(k, name)(pd, *extra)) == row[5].split(",")


@pytest.mark.parametrize(
    ("name", "args"),
    [
        ("component_count", [[[0, 0, 0, 0]]]),
        ("linking_number", [[[4, 2, 5, 1], [2, 6, 3, 5], [6, 4, 1, 3]], 0, 1]),
        ("kauffman_bracket", [[[0, 0, 0, 0]]]),
        ("homfly_polynomial", [[[0, 0, 0, 0]]]),
        ("remove_kinks", [[[0, 0, 0, 0]]]),
    ],
)
def test_errors(name: str, args: list[object]) -> None:
    """Given errors, the Python exception copies this call's C detail."""
    _, inputs, outputs = next(row for row in n.CALLS if row[0] == name)
    converted, result, detail = (
        [_input(t, v) for t, v in zip(inputs, args, strict=True)],
        [t() for t in outputs],
        n.Detail(),
    )
    code = getattr(n.LIB, "rm_knots_" + name)(
        *[ct.byref(v) if isinstance(v, ct.Structure) else v for v in converted],
        *[ct.byref(v) for v in result],
        ct.byref(detail),
    )
    assert code != 0
    with pytest.raises(k.InvalidInputError) as caught:
        getattr(k, name)(*args)
    error = caught.value
    assert (error.status, error.name, error.reason, error.position) == (
        code,
        detail.field.decode(),
        detail.reason.decode(),
        (code >> 8) - 1,
    )
