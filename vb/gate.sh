#!/usr/bin/env bash
# Visual Basic gate: builds the example and the tests over the C# assembly, runs them, and checks the page.
set -euo pipefail
cd "$(dirname "$0")/.."

command -v dotnet >/dev/null 2>&1 || { echo "SKIPPED: Visual Basic: dotnet is not installed, nothing was tested"; exit 0; }

cargo build --release --offline --locked -p ricemath-knots-capi
LIB="$PWD/target/release/libricemath_knots_capi.so"
test -f "$LIB" || LIB="$PWD/target/release/libricemath_knots_capi.dylib"
test -f "$LIB" || { echo "error: Visual Basic gate: the C library was not built" >&2; exit 1; }

# The replay reads tests/fixtures and tests/data, as the C# replay does; the C# step writes no data.
rm -rf target/vb
mkdir -p target/vb/nosrc target/vb/packages
dotnet restore vb/tests/RiceMath.Knots.Vb.Tests.vbproj -p:RestoreSources="$PWD/target/vb/nosrc" --packages target/vb/packages
dotnet restore vb/example/Example.vbproj -p:RestoreSources="$PWD/target/vb/nosrc" --packages target/vb/packages
dotnet build vb/tests/RiceMath.Knots.Vb.Tests.vbproj -c Release --no-restore -warnaserror -o target/vb/tests
dotnet build vb/example/Example.vbproj -c Release --no-restore -warnaserror -o target/vb/example

RICEMATH_KNOTS_LIB="$LIB" dotnet target/vb/tests/RiceMath.Knots.Vb.Tests.dll "$PWD"
RICEMATH_KNOTS_LIB="$LIB" dotnet target/vb/example/Example.dll > target/vb/example.out

# The page must show the example code and its output.
python3 -I - vb/README.md vb/example/Program.vb target/vb/example.out <<'PAGECHECK'
import re
import sys

page = open(sys.argv[1], encoding="utf-8").read()
code = open(sys.argv[2], encoding="utf-8").read().strip()
out = open(sys.argv[3], encoding="utf-8").read().strip()
blocks = dict()
for lang, body in re.findall(r"```(vb|text)\n(.*?)```", page, re.DOTALL):
    blocks.setdefault(lang, []).append(body.strip())
if code not in blocks.get("vb", []):
    sys.exit("error: vb/README.md does not show vb/example/Program.vb")
if out not in blocks.get("text", []):
    sys.exit("error: vb/README.md does not show the output of the example")
PAGECHECK
echo "Visual Basic gate ok"
