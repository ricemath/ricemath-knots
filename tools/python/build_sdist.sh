#!/usr/bin/env bash
# Build the pyrmathknots source package into OUT_FOLDER.
# maturin takes LICENSE-MIT, LICENSE-APACHE and NOTICE from the root crate and stops when python/
# holds copies of them ("was already added"). So the copies are moved out of python/ for the build
# and put back by a trap at EXIT, also after a failure.
# Usage: tools/python/build_sdist.sh OUT_FOLDER     (MATURIN overrides the maturin command)
set -euo pipefail

fail() { echo "build_sdist: $*" >&2; exit 1; }

[ "$#" -eq 1 ] || fail "usage: $0 <out folder>"
root=$(cd "$(dirname "$0")/../.." && pwd)
out=$1
mkdir -p "$out"
out=$(cd "$out" && pwd)

licences=(LICENSE-MIT LICENSE-APACHE NOTICE)
parked=$(mktemp -d)
restore() {
  for name in "${licences[@]}"; do
    if [ -e "$parked/$name" ]; then
      mv -f "$parked/$name" "$root/python/$name"
    fi
  done
  rm -rf "$parked"
}
trap restore EXIT

for name in "${licences[@]}"; do
  if [ -e "$root/python/$name" ]; then
    mv -f "$root/python/$name" "$parked/$name"
  fi
done

cd "$root/python"
${MATURIN:-maturin} sdist --out "$out"
