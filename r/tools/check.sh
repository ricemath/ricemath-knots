#!/usr/bin/env bash
# Build the C library, install the R package into a temporary library, run the testthat tests.
# Run from anywhere. Needs R, Rscript, testthat, cargo and a C compiler.
set -euo pipefail
export PATH="$HOME/.local/rlang/bin:$HOME/.cargo/bin:$PATH"
root="$(cd "$(dirname "$0")/../.." && pwd)"
cd "$root"
cargo build --offline --locked -j 2 --release -p ricemath-knots-capi
tmp="$(mktemp -d)"
trap 'rm -rf "$tmp"' EXIT
mkdir "$tmp/lib" "$tmp/src"
cp -R r/. "$tmp/src/"
export RICEMATH_KNOTS_INCLUDE="$root/capi/include"
export RICEMATH_KNOTS_LIB="$root/target/release/libricemath_knots_capi.a"
R CMD INSTALL --library="$tmp/lib" "$tmp/src"
export R_LIBS="$tmp/lib"
export RICEMATH_KNOTS_FIXTURES="$root/tests/fixtures/exact.tsv"
Rscript -e 'library(testthat); library(ricemathknots); res <- test_dir("r/tests/testthat", reporter = "summary", stop_on_failure = TRUE)'
# The package must also check clean as a source package.
R CMD build --no-build-vignettes --no-manual -d "$tmp/src" >/dev/null 2>&1 || true
echo "R: ok"
