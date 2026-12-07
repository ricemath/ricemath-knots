"""API parity of the pyo3 module pyrmknots._native_pyo3 and the ctypes layer, one test per scenario.

The gate builds the module with maturin develop and passes its file in RICEMATH_KNOTS_PYO3.
The knots crate has exact integer results only: no function has f64 or f32 forms.
"""

import array
import ast
import importlib.machinery
import importlib.util
import inspect
import os
import subprocess
import sys
from collections.abc import Callable
from pathlib import Path
from types import ModuleType

import pytest
from pyrmknots import _errors, _functions

ROOT = Path(__file__).resolve().parents[2]
NAMES = [name for name, _ in _functions.FUNCTIONS]
ERRORS = ("KnotsError", "InvalidInputError", "NoValueError", "NullPointerError", "PanicError",
          "UnknownError")  # fmt: skip


@pytest.fixture(scope="module")
def native() -> ModuleType:
    """Load the module pyrmknots._native_pyo3 that the gate built in develop mode."""
    path = os.environ.get("RICEMATH_KNOTS_PYO3")
    assert path, "RICEMATH_KNOTS_PYO3 must name the module built by maturin develop"
    name = "pyrmknots._native_pyo3"
    if name not in sys.modules:
        loader = importlib.machinery.ExtensionFileLoader(name, path)
        spec = importlib.util.spec_from_file_location(name, path, loader=loader)
        assert spec is not None
        sys.modules[name] = importlib.util.module_from_spec(spec)
        loader.exec_module(sys.modules[name])
    return sys.modules[name]


def outcome(function: Callable[..., object], *args: object) -> tuple[str, object]:
    """Return ("ok", value) or (class name, message and C fields) of one call."""
    try:
        return "ok", function(*args)
    except _errors.KnotsError as error:
        return type(error).__name__, (str(error), error.status, error.name, error.position)
    except Exception as error:  # noqa: BLE001  # Any other class is compared by name and text.
        if type(error).__module__ == "pyrmknots._native_pyo3":
            return type(error).__name__, (str(error), error.status, error.name, error.position)  # type: ignore[attr-defined]
        return type(error).__name__, str(error)


def both(native: ModuleType, name: str, *args: object) -> tuple[object, object]:
    """Call `name` through the ctypes layer and the pyo3 module."""
    return outcome(getattr(_functions, name), *args), outcome(getattr(native, name), *args)


def trefoil() -> object:
    """Return a trefoil diagram, made by the library from the braid sigma_1^3."""
    return _functions.braid_closure(_functions.BraidWord(2, (1, 1, 1)))


def test_public_names_match(native: ModuleType) -> None:
    """Scenario: public names match (names, parameter names, defaults, error classes)."""
    for name in NAMES:
        ours, theirs = (
            inspect.signature(getattr(native, name)),
            inspect.signature(getattr(_functions, name)),
        )
        assert [(p.name, p.default, p.kind) for p in ours.parameters.values()] == [
            (p.name, p.default, p.kind) for p in theirs.parameters.values()
        ], name
    for name in ERRORS:
        ours, theirs = getattr(native, name), getattr(_errors, name)
        assert [c.__name__ for c in ours.__mro__] == [c.__name__ for c in theirs.__mro__]
    assert native.__version__ == _functions.n.LIB.rm_knots_version().decode()


def test_f64_and_f32_forms_match(native: ModuleType) -> None:
    """Scenario: f64 and f32 forms match: neither layer has a float form, so the sets agree."""
    floats = [n for n in dir(_functions) if n.endswith(("_f32", "_f64"))]
    assert floats == [n for n in dir(native) if n.endswith(("_f32", "_f64"))] == []
    pd = trefoil()
    for name in NAMES:
        if [*inspect.signature(getattr(_functions, name)).parameters] == ["pd"]:
            ours, theirs = both(native, name, pd)
            assert ours == theirs, name
            assert type(ours[1]) is type(theirs[1]), name


def test_buffer_protocol_inputs_and_edge_cases(native: ModuleType) -> None:
    """Scenario: buffer protocol inputs and edge cases."""
    pd = trefoil()
    flat = bytes(label for row in pd.crossings for label in row)
    expected = _functions.jones_polynomial(pd)
    for source in (flat, bytearray(flat), array.array("B", flat), memoryview(flat)):
        assert native.jones_polynomial(source) == expected
        assert _functions.jones_polynomial(source) == expected
    bad = (
        memoryview(flat + flat)[::2],
        array.array("d", [1.0] * 12),
        array.array("b", flat),
        flat[:-1],
    )
    for source in bad:
        ours, theirs = both(native, "writhe", source)
        assert ours == theirs == ("ValueError", "crossings require four uint8 labels each")


def test_edge_case_errors_match(native: ModuleType) -> None:
    """Scenario: edge-case errors match (empty input, out-of-range parameters)."""
    pd = trefoil()
    braid = _functions.BraidWord
    cases = [
        ("writhe", b""),
        ("alexander_polynomial", []),
        ("jones_polynomial", [[0, 0, 0, 0]] * 65),
        ("writhe", [[0, 1, 2]]),
        ("writhe", [[0, 1, 2, 256]]),
        ("linking_number", pd, 0, 99),
        ("linking_number", pd, -1, 0),
        ("fox_coloring_count", pd, 1 << 32),
        ("fox_coloring_count", pd, 4),
        ("fox_coloring_count_mod", pd, 0),
        ("is_fox_colorable", pd, "3"),
        ("exponent_sum", braid(2, (0,))),
        ("exponent_sum", braid(2, (128,))),
        ("handle_reduce", braid(2, (1,) * 65)),
        ("braids_equal", braid(2, ()), braid(1, (5,))),
        ("sigma_compare", braid(3, (1, -2)), braid(3, (2, -1))),
        ("burau_matrix", braid(2, (1,)), []),
        ("remove_kinks", pd),
        ("mirror", pd),
        ("homfly_polynomial", pd),
    ]
    for name, *args in cases:
        ours, theirs = both(native, name, *args)
        assert ours == theirs, (name, args)
    for length in (4, 9):
        out_c, out_p = [None] * length, [None] * length
        theirs = outcome(_functions.burau_matrix, braid(3, (1, -2)), out_c)
        ours = outcome(native.burau_matrix, braid(3, (1, -2)), out_p)
        assert ours == theirs
        assert theirs[0] == ("ok" if length == 9 else "InvalidInputError")
        assert out_c == out_p


def switch_origin(*, hide: bool) -> str:
    """Import pyrmknots in a child process; print the module of `writhe` and the error class."""
    path = os.environ.get("RICEMATH_KNOTS_PYO3", "")
    code = (
        "import importlib.machinery as m, importlib.util as u, sys\n"
        "name = 'pyrmknots._native_pyo3'\n"
        f"if {hide}:\n    sys.modules[name] = None\n"
        "else:\n"
        f"    loader = m.ExtensionFileLoader(name, {path!r})\n"
        f"    spec = u.spec_from_file_location(name, {path!r}, loader=loader)\n"
        "    sys.modules[name] = u.module_from_spec(spec)\n"
        "    loader.exec_module(sys.modules[name])\n"
        "import pyrmknots\n"
        "print(pyrmknots.writhe.__module__, pyrmknots.KnotsError.__module__)\n"
    )
    env = dict(os.environ, PYTHONPATH=str(ROOT / "python"))
    run = subprocess.run  # A fixed interpreter on a fixed script.
    done = run([sys.executable, "-c", code], env=env, capture_output=True, text=True, check=True)
    return done.stdout.strip()


def test_import_switch(native: ModuleType) -> None:
    """Scenario: import switch."""
    assert native.__name__ == "pyrmknots._native_pyo3"
    assert switch_origin(hide=False) == "pyrmknots._native_pyo3 pyrmknots._native_pyo3"
    assert switch_origin(hide=True) == "pyrmknots._functions pyrmknots._errors"


def test_stubs_match_the_module(native: ModuleType) -> None:
    """Scenario: stubs match the module (each stub signature is the pyo3 signature)."""
    tree = ast.parse((ROOT / "python/pyrmknots/__init__.pyi").read_text(encoding="utf-8"))
    stubs = {node.name: node for node in tree.body if isinstance(node, ast.FunctionDef)}
    assert sorted(stubs) == sorted(NAMES)
    for name in NAMES:
        parameters = inspect.signature(getattr(native, name)).parameters
        assert [a.arg for a in stubs[name].args.args] == list(parameters), name
        assert not stubs[name].args.defaults
