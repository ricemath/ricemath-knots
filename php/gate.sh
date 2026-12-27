#!/usr/bin/env bash
# The PHP steps of the gate: the package php/ over the C library, with FFI.
# A missing php is the only reason to skip; every other fault is an error.
set -euo pipefail

command -v php >/dev/null 2>&1 || { echo "SKIPPED: PHP: php is not installed, nothing was tested"; exit 0; }

HERE="${BASH_SOURCE[0]}"
case "$HERE" in */*) HERE="${HERE%/*}" ;; *) HERE="." ;; esac
cd "$HERE/.."

echo "== PHP: version and FFI"
php -r 'if (PHP_VERSION_ID < 80200) { fwrite(STDERR, "PHP is older than 8.2: " . PHP_VERSION . "\n"); exit(1); }'
php -r 'if (!extension_loaded("ffi")) { fwrite(STDERR, "the PHP extension ffi is not loaded\n"); exit(1); }'

echo "== PHP: declarations.h is made from the C header"
python3 -I tools/gen_php.py --check

echo "== PHP: the C library"
cargo build --release --offline --locked -j 2 -p ricemath-knots-capi
LIB="$PWD/target/release/libricemath_knots_capi.so"
test -f "$LIB" || LIB="$PWD/target/release/libricemath_knots_capi.dylib"
test -f "$LIB" || { echo "the C library was not built under target/release"; exit 1; }

echo "== PHP: php -l on each file"
for f in php/src/*.php php/tests/*.php php/examples/*.php; do
  php -l "$f" >/dev/null
done

echo "== PHP: example and tests (the replay uses tests/fixtures/exact.tsv and tests/data/*.tsv)"
mkdir -p target/php
PHP_RUN=(php -d ffi.enable=1 -d error_reporting=-1 -d display_errors=stderr -d display_startup_errors=1)
export RICEMATH_KNOTS_LIB="$LIB"
"${PHP_RUN[@]}" php/examples/example.php > target/php/example.out
for t in coverage replay errors loader; do
  "${PHP_RUN[@]}" "php/tests/$t.php"
done
"${PHP_RUN[@]}" php/tests/page.php target/php/example.out
echo "PHP: ok"
