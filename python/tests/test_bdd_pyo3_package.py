"""Scenarios of python/tests/features/pyo3_package.feature, one test per scenario.

The gate builds the module with maturin develop and passes its file in RICEMATH_KNOTS_PYO3.
"""

import importlib.machinery
import importlib.util
import json
import os
import subprocess
import sys
from pathlib import Path
from types import ModuleType

import pytest
from pyrmknots import _errors
from pyrmknots._native import Detail

ROOT = Path(__file__).resolve().parents[2]
MANIFEST = str(ROOT / "python" / "pyo3" / "Cargo.toml")
NAMES = ("KnotsError", "InvalidInputError", "NoValueError", "NullPointerError", "PanicError",
         "UnknownError")  # fmt: skip


def cargo(*args: str) -> subprocess.CompletedProcess[str]:
    """Run a fixed cargo command at the repository root."""
    run = subprocess.run  # A fixed cargo command on the repository manifest.
    return run(["cargo", *args], cwd=ROOT, capture_output=True, text=True, check=False)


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


def test_pyo3_package_is_excluded_from_the_root_workspace() -> None:
    """Scenario: pyo3 package is excluded from the root workspace."""
    run = cargo("metadata", "--offline", "--locked", "--no-deps", "--format-version=1")
    assert run.returncode == 0, run.stderr
    metadata = json.loads(run.stdout)
    names = {package["name"] for package in metadata["packages"]}
    assert names == {"ricemath-knots", "ricemath-knots-capi", "ricemath-knots-wasm"}
    assert all("python/pyo3" not in member for member in metadata["workspace_members"])


def test_pyo3_package_passes_the_root_lints() -> None:
    """Scenario: pyo3 package passes the root lints."""
    root = (ROOT / "Cargo.toml").read_text(encoding="utf-8")
    tables = root[root.index("[workspace.lints.rust]") :]
    assert tables in Path(MANIFEST).read_text(encoding="utf-8")
    run = cargo("clippy", "--offline", "--locked", "--manifest-path", MANIFEST, "--all-targets",
                "--", "-D", "warnings")  # fmt: skip
    assert run.returncode == 0, run.stderr


def test_compiled_module_imports(native: ModuleType) -> None:
    """Scenario: compiled module imports."""
    assert native.__name__ == "pyrmknots._native_pyo3"
    assert str(native.__file__).endswith(".abi3.so")
    assert sys.version_info >= native.ABI3_MINIMUM >= (3, 11)


def test_exception_classes_match_the_ctypes_layer(native: ModuleType) -> None:
    """Scenario: exception classes match the ctypes layer."""
    for name in NAMES:
        ours, theirs = getattr(native, name), getattr(_errors, name)
        assert ours.__name__ == theirs.__name__ == name
        assert [c.__name__ for c in ours.__mro__] == [
            t.__name__ for t in theirs.__mro__
        ]
        assert len(ours.__bases__) == len(theirs.__bases__)
        assert vars(ours).get("STATUS") == vars(theirs).get("STATUS")
        assert ours.__doc__ == theirs.__doc__
    for status in range(1, 6):
        with pytest.raises(native.KnotsError) as ours:
            native.raise_status(status)
        error = ours.value
        assert set(vars(error)) == set(vars(_errors.UnknownError(status, Detail())))
        assert (error.status, error.kind, error.position) == (status, status, None)


def test_rust_errors_map_to_the_ctypes_classes(native: ModuleType) -> None:
    """Scenario: Rust errors map to the ctypes classes."""
    for status in (1, 2, 3, 4, 5, 6, 255):
        with pytest.raises(_errors.KnotsError) as theirs:
            _errors.check(status, Detail())
        with pytest.raises(native.KnotsError) as ours:
            native.raise_status(status)
        assert type(ours.value) is getattr(native, type(theirs.value).__name__)
        assert vars(type(ours.value))["STATUS"] == vars(type(theirs.value))["STATUS"]
        if status <= 5:
            assert ours.value.kind_name == theirs.value.kind_name
