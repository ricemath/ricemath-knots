"""Scenarios of python/tests/features/pyo3_package.feature, one test per scenario.

The gate builds the module with maturin develop and passes its file in RICEMATH_KNOTS_PYO3.
"""

import importlib.machinery
import importlib.util
import json
import os
import shutil
import subprocess
import sys
from pathlib import Path
from types import ModuleType

import pyrmknots
import pytest
from pyrmknots import _errors
from pyrmknots._native import Detail

ROOT = Path(__file__).resolve().parents[2]
PYO3 = ROOT / "python" / "pyo3"
NAMES = (
    "KnotsError",
    "InvalidInputError",
    "NoValueError",
    "NullPointerError",
    "PanicError",
    "UnknownError",
)


CARGO = shutil.which("cargo") or "cargo"


@pytest.fixture(scope="module")
def native() -> ModuleType:
    """Load the module pyrmknots._native_pyo3 that the gate built in develop mode."""
    path = os.environ.get("RICEMATH_KNOTS_PYO3")
    assert path, "RICEMATH_KNOTS_PYO3 must name the module built by maturin develop"
    name = "pyrmknots._native_pyo3"
    if name not in sys.modules:
        loader = importlib.machinery.ExtensionFileLoader(name, path)
        spec = importlib.util.spec_from_file_location(name, path, loader=loader)
        module = importlib.util.module_from_spec(spec)
        sys.modules[name] = module
        loader.exec_module(module)
        pyrmknots._native_pyo3 = module
    return sys.modules[name]


def test_pyo3_package_is_excluded_from_the_root_workspace() -> None:
    """Scenario: pyo3 package is excluded from the root workspace."""
    run = subprocess.run(  # A fixed cargo command on the repository manifest.
        [CARGO, "metadata", "--offline", "--locked", "--no-deps", "--format-version", "1"],
        cwd=ROOT,
        capture_output=True,
        text=True,
        check=False,
        timeout=60,
    )
    assert run.returncode == 0, run.stderr
    metadata = json.loads(run.stdout)
    names = {package["name"] for package in metadata["packages"]}
    assert "pyrmknots-pyo3" not in names
    assert names == {"ricemath-knots", "ricemath-knots-capi", "ricemath-knots-wasm"}
    assert all("python/pyo3" not in member for member in metadata["workspace_members"])


def test_pyo3_package_passes_the_root_lints() -> None:
    """Scenario: pyo3 package passes the root lints."""
    manifest = (PYO3 / "Cargo.toml").read_text(encoding="utf-8")
    root = (ROOT / "Cargo.toml").read_text(encoding="utf-8")
    tables = root[root.index("[workspace.lints.rust]") :]
    assert tables in manifest
    run = subprocess.run(  # A fixed cargo command on the repository manifest.
        [CARGO, "clippy", "--offline", "--locked", "--manifest-path", str(PYO3 / "Cargo.toml"),
         "--all-targets", "--", "-D", "warnings"],
        cwd=ROOT,
        capture_output=True,
        text=True,
        check=False,
        timeout=60,
    )  # fmt: skip
    assert run.returncode == 0, run.stderr


def test_compiled_module_imports(native: ModuleType) -> None:
    """Scenario: compiled module imports."""
    assert native.__name__ == "pyrmknots._native_pyo3"
    assert native.__file__.endswith(".abi3.so")
    assert native.ABI3_MINIMUM >= (3, 11)
    assert sys.version_info >= native.ABI3_MINIMUM


def test_exception_classes_match_the_ctypes_layer(native: ModuleType) -> None:
    """Scenario: exception classes match the ctypes layer."""
    for name in NAMES:
        ours, theirs = getattr(native, name), getattr(_errors, name)
        assert ours.__name__ == theirs.__name__ == name
        assert [base.__name__ for base in ours.__bases__] == [
            base.__name__ for base in theirs.__bases__
        ]
        assert [base.__name__ for base in ours.__mro__] == [
            base.__name__ for base in theirs.__mro__
        ]
        assert vars(ours).get("STATUS") == vars(theirs).get("STATUS")
        assert ours.__doc__ == theirs.__doc__
    for status in range(1, 6):
        with pytest.raises(native.KnotsError) as ours:
            native.raise_status(status)
        theirs = _errors.UnknownError(status, Detail())
        assert set(vars(ours.value)) == set(vars(theirs))
        assert (ours.value.status, ours.value.kind) == (status, status)
        assert ours.value.position is None


def test_rust_errors_map_to_the_ctypes_classes(native: ModuleType) -> None:
    """Scenario: Rust errors map to the ctypes classes."""
    for status in (1, 2, 3, 4, 5, 6, 255):
        with pytest.raises(_errors.KnotsError) as theirs:
            _errors.check(status, Detail())
        with pytest.raises(native.KnotsError) as ours:
            native.raise_status(status)
        assert type(ours.value).__name__ == type(theirs.value).__name__
        assert type(ours.value) is getattr(native, type(theirs.value).__name__)
        if status <= 5:
            assert ours.value.kind_name == theirs.value.kind_name
        assert ours.value.STATUS == theirs.value.STATUS
