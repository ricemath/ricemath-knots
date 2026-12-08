#!/usr/bin/env bash
# Builds the WebAssembly module and copies it and the licence files into wasm/js/ for `npm pack`.
# The copied files are git-ignored. Usage: wasm/build-npm.sh [extra cargo build arguments, e.g. --offline]
set -euo pipefail
here="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
root="$(dirname "$here")"
cargo build --release --target wasm32-unknown-unknown --manifest-path "$here/Cargo.toml" "$@"
target_dir="${CARGO_TARGET_DIR:-$root/target}"
cp "$target_dir/wasm32-unknown-unknown/release/ricemath_knots_wasm.wasm" "$here/js/knots.wasm"
for f in LICENSE-MIT LICENSE-APACHE NOTICE; do
  cp "$root/$f" "$here/js/$f"
done
echo "wasm/js: knots.wasm, LICENSE-MIT, LICENSE-APACHE, NOTICE ready"
