#!/usr/bin/env bash
# Swift package gate: builds the C library and the package, runs the tests and the example of the page.
set -euo pipefail
HERE="${BASH_SOURCE[0]%/*}"
[ "$HERE" != "${BASH_SOURCE[0]}" ] || HERE=.
cd "$HERE/.."

command -v swift >/dev/null 2>&1 || { echo "SKIPPED: Swift: swift is not installed, nothing was tested"; exit 0; }

cargo build --release --offline --locked -p ricemath-knots-capi
LIBDIR="$PWD/target/release"
test -f "$LIBDIR/libricemath_knots_capi.so" || test -f "$LIBDIR/libricemath_knots_capi.dylib" \
  || { echo "error: Swift gate: the C library was not built" >&2; exit 1; }

# The replay reads tests/fixtures and tests/data, as the Java replay does; the Java step writes no data.
mkdir -p target/swift
SWIFT_ARGS=(--package-path swift --scratch-path "$PWD/target/swift"
  -Xswiftc -warnings-as-errors -Xlinker -L -Xlinker "$LIBDIR" -Xlinker -rpath -Xlinker "$LIBDIR")

swift build "${SWIFT_ARGS[@]}"
swift test "${SWIFT_ARGS[@]}" 2>&1 | tee target/swift/test.out
EXECUTED="$(sed -n 's/.*Executed \([0-9][0-9]*\) tests\{0,1\}, with \([0-9][0-9]*\) failures\{0,1\}.*/\1 \2/p' target/swift/test.out | tail -n 1)"
[ -n "$EXECUTED" ] || { echo "error: Swift gate: no XCTest summary line" >&2; exit 1; }
[ "${EXECUTED% *}" -gt 0 ] || { echo "error: Swift gate: no test was executed" >&2; exit 1; }
[ "${EXECUTED#* }" -eq 0 ] || { echo "error: Swift gate: a test failed" >&2; exit 1; }
if grep -q "skipped" target/swift/test.out; then echo "error: Swift gate: a test was skipped" >&2; exit 1; fi

# The example: run it and compare its output with the output on the page.
swift build "${SWIFT_ARGS[@]}" --show-bin-path > target/swift/bin-path
BIN="$(cat target/swift/bin-path)"
"$BIN/RiceMathKnotsExample" > target/swift/example.out
awk '/^## An example$/ { seen = 1 } seen && /^```text$/ { grab = 1; next } /^```$/ { if (grab) exit } grab' swift/README.md > target/swift/example.expected
[ -s target/swift/example.expected ] || { echo "error: Swift gate: the page has no output block" >&2; exit 1; }
diff -u target/swift/example.expected target/swift/example.out \
  || { echo "error: Swift gate: the example output differs from the page" >&2; exit 1; }
# The example source on the page must be the file.
awk '/^## An example$/ { seen = 1 } seen && /^```swift$/ { grab = 1; next } /^```$/ { if (grab) exit } grab' swift/README.md > target/swift/example.page.swift
diff -u target/swift/example.page.swift swift/Sources/RiceMathKnotsExample/main.swift \
  || { echo "error: Swift gate: the example on the page differs from the file" >&2; exit 1; }
echo "Swift gate ok: $EXECUTED (tests, failures)"
