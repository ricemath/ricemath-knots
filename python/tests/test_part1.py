"""Replay first fifteen functions against hex bits from one Rust core run."""

import ast
import ctypes as ct
import inspect
import os
import struct
import subprocess
import sys
from concurrent.futures import ThreadPoolExecutor
from pathlib import Path

import pyrmathknots as k
import pytest
from pyrmathknots import _errors
from pyrmathknots import _native as n
from pyrmathknots._errors import check
from pyrmathknots._functions import FUNCTIONS, _input

ROOT = Path(__file__).resolve().parents[2]


def _decode(text: str) -> list[int]:
    return (
        []
        if text == "-"
        else [int(struct.unpack(">d", bytes.fromhex(h))[0]) for h in text.split(",")]
    )


def _cases() -> list[list[str]]:
    seen, rows = {}, []
    for line in Path(os.environ["RICEMATH_KNOTS_RESULTS"]).read_text().splitlines():
        fields = line.split("\t")
        if fields[0] != "R" or int(fields[2]) >= 15 or fields[6] != "0":
            continue
        key = fields[2]
        if seen.get(key, 0) < 2:
            rows.append(fields)
            seen[key] = seen.get(key, 0) + 1
    assert len(rows) == 30
    return rows


def _number(value: int) -> str:
    return struct.pack(">d", value).hex()


def _bits(value: object) -> list[str]:
    # Coefficients and wide integers travel as raw bits, not numeric f64 values.
    if isinstance(value, k.LaurentPoly):
        return [
            _number(value.low),
            _number(len(value.coeffs)),
            *[f"{c & ((1 << 64) - 1):016x}" for c in value.coeffs],
        ]
    if isinstance(value, k.PdCode):
        return [
            _number(len(value.crossings)),
            *[_number(x) for row in value.crossings for x in row],
            *[_number(x) for x in value.signs],
        ]
    if isinstance(value, k.BraidWord):
        return [
            _number(value.strands),
            _number(len(value.letters)),
            *[_number(x) for x in value.letters],
        ]
    if isinstance(value, list):
        return [word for entry in value for word in _bits(entry)]
    return [_number(value)]


@pytest.mark.parametrize("row", _cases(), ids=lambda row: ":".join(row[1:4]))
def test_native_bits(row: list[str]) -> None:
    """Given valid inputs, each function preserves the Rust core result bits."""
    index, args = int(row[2]), _decode(row[4])
    name, _ = FUNCTIONS[index]
    if index in (12, 13):
        length = args.pop(0)
        values = [
            k.BraidWord(args[0], tuple(args[1 : 1 + length])),
            k.BraidWord(args[1 + length], tuple(args[2 + length :])),
        ]
    elif index in (4, 5, 10, 11, 14):
        values = [k.BraidWord(args[0], tuple(args[1:]))]
    else:
        extra = args.pop(0) if index in (6, 8, 9) else None
        values = [[args[i : i + 4] for i in range(0, len(args), 4)]]
        if extra is not None:
            values.append(extra)
    if index == 14:
        output = [k.LaurentPoly(0, ())] * values[0].strands ** 2
        assert k.burau_matrix(values[0], output) == len(output)
        result = output
    else:
        result = getattr(k, name)(*values)
    bits = (
        [f"{result & ((1 << 64) - 1):016x}", f"{result >> 64:016x}"]
        if index in (6, 8)
        else [f"{result:016x}"]
        if index == 2
        else _bits(result)
    )
    assert bits == row[5].split(",")


@pytest.mark.parametrize(
    ("name", "args"),
    [
        ("alexander_polynomial", [[[0, 0, 0, 0]]]),
        ("exponent_sum", [k.BraidWord(1, ())]),
        ("fox_coloring_count", [[], 0]),
        ("braids_equal", [k.BraidWord(2, ()), k.BraidWord(1, ())]),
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
    with pytest.raises(k.InvalidInputError) as caught:
        getattr(k, name)(*args)
    error = caught.value
    assert isinstance(error, ValueError)
    assert (error.status, error.name, error.reason, error.position) == (
        code,
        detail.field.decode(),
        detail.reason.decode(),
        (code >> 8) - 1,
    )


def test_metadata_and_missing_library() -> None:
    """Given the package, stubs agree and a missing override fails explicitly."""
    assert [ct.sizeof(t) for t in (n.Pd, n.Braid, n.Laurent, n.Poly2, n.Detail)] == [
        324,
        72,
        1032,
        16384,
        208,
    ]
    tree = ast.parse((ROOT / "python/pyrmathknots/__init__.pyi").read_text())
    nodes = {
        node.name: node for node in tree.body if isinstance(node, (ast.FunctionDef, ast.ClassDef))
    }
    assert set(k.__all__) == set(nodes)
    for name, _ in FUNCTIONS:
        assert list(inspect.signature(getattr(k, name)).parameters) == [
            a.arg for a in nodes[name].args.args
        ]
    assert f'version = "{k.__version__}"' in (ROOT / "Cargo.toml").read_text()
    env = dict(os.environ, RICEMATH_KNOTS_LIB=str(ROOT / "target/missing-library"))
    run = subprocess.run(
        # The ctypes layer needs the library: hide the pyo3 module from the import switch.
        [
            sys.executable,
            "-c",
            "import sys; sys.modules['pyrmathknots._native_pyo3'] = None; import pyrmathknots",
        ],
        env=env,
        capture_output=True,
        text=True,
        check=False,
    )
    assert run.returncode != 0
    assert "LibraryNotFoundError" in run.stderr
    assert "RICEMATH_KNOTS_LIB" in run.stderr
    assert "target/release" in run.stderr


def test_detail_numbers_and_threads() -> None:
    """Given numeric flags and concurrent calls, details remain independent."""
    detail = n.Detail(set=31, expected=1, found=2, index=3, expected_value=4, found_value=5)
    with pytest.raises(_errors.NoValueError) as caught:
        check(2, detail)
    assert isinstance(caught.value, ArithmeticError)
    assert [
        getattr(caught.value, field)
        for field in ("expected", "found", "index", "expected_value", "found_value")
    ] == [1, 2, 3, 4, 5]
    with ThreadPoolExecutor(4) as pool:
        assert list(pool.map(k.exponent_sum, [k.BraidWord(2, (1, -1))] * 20)) == [0] * 20


def test_boundaries() -> None:
    """Given capacity and representation boundaries, reject input without losing detail."""
    out = [k.LaurentPoly(17, (19,))]
    with pytest.raises(k.InvalidInputError) as caught:
        k.burau_matrix(k.BraidWord(2, (1,)), out)
    assert (caught.value.status, caught.value.name, caught.value.position) == (1025, "out", 3)
    assert out == [k.LaurentPoly(17, (19,))]
    with pytest.raises(k.InvalidInputError):
        k.alexander_polynomial([[0, 0, 0, 0]] * 65)
    with pytest.raises(ValueError, match="uint32"):
        k.fox_coloring_count([], 1 << 32)
    with pytest.raises(TypeError):
        k.exponent_sum()
    assert k.exponent_sum(b=k.BraidWord(2, (1,))) == 1
    with pytest.raises(k.InvalidInputError) as caught:
        k.exponent_sum(k.BraidWord(2, (0,)))
    assert not hasattr(caught.value, "expected")
