"""Build the C library of `capi/` with cargo and put it inside a platform wheel of pyrmknots.

The metadata is in pyproject.toml. This file adds two things only: a `build_py` step that runs
`cargo build --release --locked -p ricemath-knots-capi` in the repository root and copies the
shared library into `pyrmknots/_lib/` of the build copy, and a distribution that reports
extension modules, so the wheel tag is `py3-none-<platform>` and never `py3-none-any`.
"""

import os
import shutil
import sys
from pathlib import Path

from setuptools import Distribution, setup
from setuptools.command.bdist_wheel import bdist_wheel
from setuptools.command.build_py import build_py

ROOT = Path(__file__).resolve().parent.parent
PACKAGE = "ricemath-knots-capi"


def library_name() -> str:
    """Return the file name of the shared C library on this platform."""
    if sys.platform == "darwin":
        return "libricemath_knots_capi.dylib"
    if sys.platform == "win32":
        return "ricemath_knots_capi.dll"
    return "libricemath_knots_capi.so"


def release_dir() -> Path:
    """Return the cargo release folder; `CARGO_BUILD_TARGET` adds the target triple."""
    triple = os.environ.get("CARGO_BUILD_TARGET")
    target = Path(os.environ.get("CARGO_TARGET_DIR", ROOT / "target"))
    return target / triple / "release" if triple else target / "release"


class BuildWithLibrary(build_py):
    """Build the C library, then copy it into the build copy of `pyrmknots/_lib/`."""

    def run(self) -> None:
        """Run cargo, run the normal step, then add the library."""
        manifest = str(ROOT / "Cargo.toml")
        command = ["cargo", "build", "--release", "--locked", "-p", PACKAGE]
        self.spawn([*command, "--manifest-path", manifest])
        super().run()
        source = release_dir() / library_name()
        if not source.is_file():
            msg = f"cargo did not write {source}"
            raise FileNotFoundError(msg)
        destination = Path(self.build_lib) / "pyrmknots" / "_lib"
        destination.mkdir(parents=True, exist_ok=True)
        shutil.copy2(source, destination / source.name)


class PlatformDistribution(Distribution):
    """A distribution with native content, so the wheel gets a platform tag."""

    def has_ext_modules(self) -> bool:
        """Return True: the wheel holds a shared library."""
        return True


class PlatformWheel(bdist_wheel):
    """Tag the wheel `py3-none-<platform>`: ctypes needs no CPython ABI, only the platform."""

    def get_tag(self) -> tuple[str, str, str]:
        """Keep the platform tag; any Python 3, no ABI."""
        return ("py3", "none", super().get_tag()[2])


# Build files go under target/, so a build leaves no `build/` or `*.egg-info` in python/.
BUILD_BASE = ROOT / "target" / "python-build"
BUILD_BASE.mkdir(parents=True, exist_ok=True)

setup(
    options={"build": {"build_base": str(BUILD_BASE)}, "egg_info": {"egg_base": str(BUILD_BASE)}},
    cmdclass={"build_py": BuildWithLibrary, "bdist_wheel": PlatformWheel},
    distclass=PlatformDistribution,
)
