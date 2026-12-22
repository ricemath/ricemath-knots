"""The maturin wheel of pyrmathknots: contents, the compiled module in use, workflow and docs.

The gate wheel step builds the wheel, installs it in a fresh virtual environment and passes the
wheel file in RICEMATH_KNOTS_WHEEL and the venv interpreter in RICEMATH_KNOTS_WHEEL_PYTHON.
"""

import os
import re
import subprocess
import tempfile
import zipfile
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
WORKFLOW = ROOT / ".github" / "workflows" / "wheels.yml"
DOCS = ROOT / "docs" / "python.md"
CTYPES_LAYER = ("_native.py", "_functions.py", "_errors.py", "_types.py", "__init__.py")
PLATFORMS = (
    "linux-x86_64",
    "linux-aarch64",
    "linux-i686",
    "musllinux-x86_64",
    "musllinux-aarch64",
    "macos-x86_64",
    "macos-arm64",
    "windows-x64",
    "windows-arm64",
)


def setting(name: str) -> str:
    """Return a gate setting from the environment; fail, naming it, when it is unset."""
    value = os.environ.get(name)
    assert value, f"{name} must be set by the gate wheel step"
    return value


def test_wheel_contents() -> None:
    """Given the built wheel, it holds the abi3 pyo3 module and the ctypes layer modules."""
    wheel = Path(setting("RICEMATH_KNOTS_WHEEL"))
    assert re.fullmatch(r"pyrmathknots-0\.1\.2-cp311-abi3-[A-Za-z0-9_.]+\.whl", wheel.name)
    names = set(zipfile.ZipFile(wheel).namelist())
    assert {"pyrmathknots/_native_pyo3.abi3.so", "pyrmathknots/_native_pyo3.pyd"} & names
    assert {f"pyrmathknots/{module}" for module in CTYPES_LAYER} <= names
    assert {"pyrmathknots/__init__.pyi", "pyrmathknots/py.typed"} <= names


def test_installed_wheel_uses_the_compiled_module() -> None:
    """Given the wheel in a fresh venv, `import pyrmathknots` uses pyrmathknots._native_pyo3."""
    python = setting("RICEMATH_KNOTS_WHEEL_PYTHON")
    code = "import pyrmathknots as k; print(k._impl.__name__); print(k._impl.__file__)"
    env = {key: value for key, value in os.environ.items() if not key.startswith("PYTHON")}
    env.pop("RICEMATH_KNOTS_LIB", None)
    with tempfile.TemporaryDirectory() as folder:
        run = subprocess.run  # The venv interpreter of the gate, a fixed -c program.
        done = run([python, "-I", "-c", code], cwd=folder, env=env, capture_output=True, text=True)
    assert done.returncode == 0, done.stderr
    name, origin = done.stdout.split()
    assert name == "pyrmathknots._native_pyo3"
    assert Path(origin).name.startswith("_native_pyo3.")
    assert Path(origin).is_relative_to(Path(python).parent.parent)


def test_call_overhead_runs_through_both_layers() -> None:
    """Given the wheel venv and the C library, the timing example runs through both layers.

    The printed per-call times go to target/python/call_overhead.txt for docs/python.md.
    """
    python = setting("RICEMATH_KNOTS_WHEEL_PYTHON")
    library = setting("RICEMATH_KNOTS_LIB")
    env = {key: value for key, value in os.environ.items() if not key.startswith("PYTHON")}
    env["RICEMATH_KNOTS_LIB"] = str(Path(library).resolve())
    script = ROOT / "python" / "examples" / "call_overhead.py"
    with tempfile.TemporaryDirectory() as folder:
        run = subprocess.run  # The venv interpreter of the gate, a fixed repository script.
        done = run([python, "-I", str(script)], cwd=folder, env=env, capture_output=True, text=True)
    assert done.returncode == 0, done.stderr
    lines = done.stdout.splitlines()
    assert len(lines) == 4
    assert all(" ctypes " in line and " pyo3 " in line for line in lines)
    out = ROOT / "target" / "python" / "call_overhead.txt"
    out.parent.mkdir(parents=True, exist_ok=True)
    out.write_text(done.stdout, encoding="utf-8")


def test_workflow_builds_and_publishes_only_on_py_tags() -> None:
    """Given wheels.yml, it builds nine platforms and publishes only from py-v tags."""
    text = WORKFLOW.read_text(encoding="utf-8")
    assert '"$py/python" -m maturin build --release --locked --out ../wheelhouse' in text
    assert "python -m maturin build --release --locked --out ../wheelhouse" in text
    assert "cibuildwheel" not in text
    for platform in PLATFORMS:
        assert f"name: {platform}," in text
    build_part, publish_part = text.split("\n  publish:\n", 1)
    assert "startsWith(github.ref, 'refs/tags/py-v')" in publish_part
    assert "id-token: write" in publish_part
    assert "id-token" not in build_part
    assert "secrets" not in text
    assert "contents: read" in text
    for line in text.splitlines():
        if "uses:" in line:
            assert re.search(r"@[0-9a-f]{40} # (?:v[0-9.]+|stable)$", line), line


def test_docs_describe_the_compiled_module() -> None:
    """Given docs/python.md, it names the compiled module of the wheel and the call overhead."""
    text = DOCS.read_text(encoding="utf-8")
    assert "## Call overhead: ctypes and pyo3" in text
    assert "The wheel uses the compiled module `pyrmathknots._native_pyo3`" in text
    assert "cp311-abi3" in text
    assert "setuptools" not in text
