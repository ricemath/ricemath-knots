#!/usr/bin/env bash
# Kotlin package gate: builds the Java classes and the Kotlin layer, runs the tests and the example of the page.
set -euo pipefail
cd "$(dirname "$0")/.."

command -v kotlinc >/dev/null 2>&1 || { echo "SKIPPED: Kotlin: kotlinc is not installed, nothing was tested"; exit 0; }
for tool in javac java; do
  command -v "$tool" >/dev/null 2>&1 || { echo "error: Kotlin gate: $tool is not installed" >&2; exit 1; }
done
KOTLINC_HOME="$(dirname "$(readlink -f "$(command -v kotlinc)")")"
STDLIB="$KOTLINC_HOME/../lib/kotlin-stdlib.jar"
[ -f "$STDLIB" ] || { echo "error: Kotlin gate: kotlin-stdlib.jar is not in $KOTLINC_HOME/../lib" >&2; exit 1; }

cargo build --release --offline --locked -p ricemath-knots-capi
LIB="$PWD/target/release/libricemath_knots_capi.so"
test -f "$LIB" || LIB="$PWD/target/release/libricemath_knots_capi.dylib"
test -f "$LIB" || { echo "error: Kotlin gate: the C library was not built" >&2; exit 1; }

# The replay reads tests/fixtures and tests/data, as the Java replay does; the Java step writes no data.
rm -rf target/kotlin
mkdir -p target/kotlin/java target/kotlin/classes target/kotlin/test-classes target/kotlin/example
javac --release 22 -d target/kotlin/java java/src/main/java/com/ricemath/knots/*.java
CP="target/kotlin/java:$STDLIB"
kotlinc -Werror -jvm-target 22 -cp "$CP" -d target/kotlin/classes \
  $(find kotlin/src/main/kotlin -name '*.kt')
kotlinc -Werror -jvm-target 22 -cp "target/kotlin/classes:$CP" -d target/kotlin/test-classes \
  kotlin/src/test/kotlin/TestMain.kt
kotlinc -Werror -jvm-target 22 -cp "target/kotlin/classes:$CP" -d target/kotlin/example \
  kotlin/examples/Example.kt

JAVA_RUN="java --enable-native-access=ALL-UNNAMED -Dricemath.knots.lib=$LIB"
RUN_CP="target/kotlin/test-classes:target/kotlin/classes:$CP"
$JAVA_RUN -cp "target/kotlin/example:target/kotlin/classes:$CP" ExampleKt > target/kotlin/example.out
for t in coverage replay errors; do
  $JAVA_RUN -cp "$RUN_CP" TestMainKt "$t"
done
$JAVA_RUN -cp "$RUN_CP" TestMainKt page target/kotlin/example.out
echo "Kotlin gate ok"
