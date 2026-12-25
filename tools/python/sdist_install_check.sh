#!/usr/bin/env bash
# Install the pyrmathknots source package with NO built C library, and replay the fixtures on it.
# Usage: tools/python/sdist_install_check.sh <folder with the .tar.gz> <fixture results file>
set -euo pipefail

fail() { echo "sdist_install_check: $*" >&2; exit 1; }

[ "$#" -eq 2 ] || fail "usage: $0 <folder with the .tar.gz> <results file>"
root=$(cd "$(dirname "$0")/../.." && pwd)
sdist_dir=$(cd "$1" && pwd)
results=$(cd "$(dirname "$2")" && pwd)/$(basename "$2")
[ -f "$results" ] || fail "no results file: $results"
shopt -s nullglob
archives=("$sdist_dir"/pyrmathknots-*.tar.gz)
shopt -u nullglob
[ "${#archives[@]}" -eq 1 ] || fail "expected one pyrmathknots-*.tar.gz in $sdist_dir, found ${#archives[@]}"

unset RICEMATH_KNOTS_LIB PYTHONPATH
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT
python3 -m venv --system-site-packages "$work/venv"
py="$work/venv/bin/python"
[ -x "$py" ] || py="$work/venv/Scripts/python.exe"

if "$py" -c 'import maturin' >/dev/null 2>&1; then
  "$py" -m pip install --quiet --no-deps --no-build-isolation "${archives[0]}"
else
  # maturin is a program only: unpack, build the wheel offline, install it.
  mkdir "$work/src"
  tar -xzf "${archives[0]}" -C "$work/src"
  (cd "$work/src"/pyrmathknots-* && maturin build --release --offline --out "$work/wheels")
  "$py" -m pip install --quiet --no-deps --no-index "$work"/wheels/pyrmathknots-*.whl
fi

# Run from an empty folder, isolated: nothing of the repository is on the path.
mkdir "$work/run"
cd "$work/run"
site=$("$py" -I -c 'import pyrmathknots, os; print(os.path.dirname(pyrmathknots.__file__))')
[ ! -e "$site/_lib" ] || fail "_lib/ exists in the install: $site/_lib"

"$py" -I - <<'PY'
import pyrmathknots
from pyrmathknots import _native

name = _native.LIB._name
assert "_native_pyo3" in name, f"the ctypes layer loaded {name}, not the module file"
assert _native.LIB.rm_knots_version().decode() == pyrmathknots.__version__
print("ctypes layer loaded", name)
PY

RICEMATH_KNOTS_RESULTS="$results" RICEMATH_KNOTS_REPLAY_LAYER=pyrmathknots._native_pyo3 \
  PYTHONDONTWRITEBYTECODE=1 "$py" -m pytest -q -p no:cacheprovider "$root/python/tests/test_replay.py"
echo "sdist_install_check: ok"
