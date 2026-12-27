#!/usr/bin/env bash
# The gate: every check of the repository. Run from anywhere: nice -n 10 tools/gate.sh
# Offline on purpose: nothing here may reach the network. The last line of a green run is
# "GATE GREEN".
set -euo pipefail
JS_TOOLS="${RICEMATH_JS_TOOLS:-$HOME/.local/share/ricemath-js-tools}"
export PATH="$JS_TOOLS/node_modules/.bin:$HOME/.local/bin:$HOME/.cargo/bin:$PATH:$HOME/.local/go/bin:$HOME/go/bin:$HOME/perl5/bin:$HOME/.local/rlang/bin"
export PERL5LIB="$HOME/perl5/lib/perl5${PERL5LIB:+:$PERL5LIB}"
cd "$(dirname "$0")/.."
export CARGO_NET_OFFLINE=true
export RICEMATH_REPO_TESTS=1
J="-j 2"

step() { printf '\n== %s\n' "$*"; }

fail() { printf 'gate: ERROR: %s\n' "$*" >&2; exit 1; }
require_tool() {
  command -v "$1" >/dev/null 2>&1 || fail "required tool $1 is not installed"
}
require_target() {
  local installed
  installed=$(rustup target list --installed) || fail "cannot list installed Rust targets"
  case $'\n'"$installed"$'\n' in
    *$'\n'"$1"$'\n'*) ;;
    *) fail "required Rust target $1 is not installed (rustup target add $1)" ;;
  esac
}

for tool in c++ cargo cc clang-tidy cobc cppcheck fpm g++ gcc gfortran go gofumpt goimports golangci-lint \
  mh_lint mh_metric mh_style mkoctfile node octave perl perlcritic perltidy podchecker \
  prove python3 R Rscript ruff rustup staticcheck tsc wine x86_64-w64-mingw32-gcc eslint prettier; do
  require_tool "$tool"
done
for target in thumbv7em-none-eabihf wasm32-unknown-unknown x86_64-pc-windows-gnu; do
  require_target "$target"
done
perl -MTest2::V0 -e1 >/dev/null 2>&1 || fail "required Perl module Test2::V0 is missing"
cobc_version=$(cobc --version 2>/dev/null) || cobc_version=""
cobc_version=${cobc_version%%$'\n'*}
[[ $cobc_version =~ GnuCOBOL\)\ ([3-9]|[1-9][0-9])\. ]] || fail "required GnuCOBOL 3 or later (cobc) is missing"
python3 -c 'import pytest' >/dev/null 2>&1 || fail "required Python module pytest is missing"
Rscript -e 'library(testthat)' >/dev/null 2>&1 || fail "required R package testthat is missing"
for module in @types/node typescript-eslint; do
  [ -d "$JS_TOOLS/node_modules/$module" ] || fail "required JavaScript module $module is missing"
done
cargo fmt --version >/dev/null 2>&1 || fail "required Rust component rustfmt is missing"
cargo clippy --version >/dev/null 2>&1 || fail "required Rust component clippy is missing"

step "gate prerequisite regression tests"
node --test .github/workflows/gate-prerequisites.mjs

step "workflow actions are pinned by full commit hash"
node --input-type=module <<'JSWORKFLOWS'
import { existsSync, readdirSync, readFileSync } from 'node:fs';
const folder = '.github/workflows';
if (existsSync(folder)) {
  for (const name of readdirSync(folder).filter((name) => /\.ya?ml$/.test(name))) {
    for (const line of readFileSync(`${folder}/${name}`, 'utf8').split('\n')) {
      if (/^\s*(?:-\s*)?uses\s*:/.test(line) &&
          !/^\s*(?:-\s*)?uses: [A-Za-z0-9_.-]+\/[A-Za-z0-9_.-]+(?:\/[A-Za-z0-9_.-]+)*@[0-9a-fA-F]{40} # \S.*$/.test(line)) {
        console.error('gate: ERROR: workflow action must use a full commit hash and tag comment');
        process.exit(1);
      }
    }
  }
}
JSWORKFLOWS

step "workflows name no retired macOS runner (macos-13, macos-14)"
node --input-type=module <<'JSRUNNERS'
import { existsSync, readdirSync, readFileSync } from 'node:fs';
const folder = '.github/workflows';
// Retired GitHub runners: a job on them never starts or is not supported.
const retired = /\bmacos-1[34]\b/;
if (existsSync(folder)) {
  for (const name of readdirSync(folder).filter((name) => /\.ya?ml$/.test(name))) {
    readFileSync(`${folder}/${name}`, 'utf8').split('\n').forEach((line, index) => {
      if (retired.test(line)) {
        console.error(`gate: ERROR: ${folder}/${name}:${index + 1}: retired macOS runner macos-13 or macos-14`);
        process.exit(1);
      }
    });
  }
}
JSRUNNERS

step "action pins: no known-bad publish pin, every uses: line has a full commit hash (standard-library check)"
python3 -I tools/check_action_pins.py --self-test
python3 -I tools/check_action_pins.py .github/workflows

step "workflow lines: no unquoted colon-space in run/name and no uses+run/shell (standard-library check)"
python3 -I tools/check_workflow_lines.py --self-test
python3 -I tools/check_workflow_lines.py .github/workflows

step "npm.yml publishes only from tag npm-v<version> in environment npm; a manual run is a dry run (standard-library check)"
python3 tools/check_npm_workflow.py --self-test
python3 tools/check_npm_workflow.py .github/workflows/npm.yml

step "wheels.yml publishes on py-v tags only, with trusted publishing (plain text check)"
node --input-type=module <<'JSPUBLISH'
import { existsSync, readFileSync } from 'node:fs';
const file = '.github/workflows/wheels.yml';
const fail = (why) => {
  console.error(`gate: ERROR: ${file}: ${why}`);
  process.exit(1);
};
if (existsSync(file)) {
  const lines = readFileSync(file, 'utf8').split('\n');
  const start = lines.findIndex((line) => /^  publish:\s*$/.test(line));
  if (start < 0) fail('no job publish');
  let end = start + 1;
  while (end < lines.length && !/^\S/.test(lines[end]) && !/^  \S/.test(lines[end])) end++;
  const publish = lines.slice(start, end).join('\n');
  const rest = [...lines.slice(0, start), ...lines.slice(end)].join('\n');
  if (!/^  push:\n    tags: \["py-v\*"\]\s*$/m.test(rest)) fail('the push trigger must be tags ["py-v*"]');
  if (/"v\*"/.test(rest) || /"v\*"/.test(publish)) fail('a v* tag trigger must not remain');
  if (!/^  workflow_dispatch:/m.test(rest)) fail('workflow_dispatch must stay');
  if (!/^    needs: wheels\s*$/m.test(publish)) fail('job publish must need the build job wheels');
  if (!/^    if: startsWith\(github\.ref, 'refs\/tags\/py-v'\)\s*$/m.test(publish)) {
    fail('job publish must run only for refs/tags/py-v');
  }
  if (!/^    runs-on: ubuntu-24\.04\s*$/m.test(publish)) fail('job publish must run on ubuntu-24.04');
  if (!/^      name: pypi\s*$/m.test(publish) ||
      !/^      url: https:\/\/pypi\.org\/p\/pyrmathknots\s*$/m.test(publish)) {
    fail('job publish must use environment pypi with url https://pypi.org/p/pyrmathknots');
  }
  if (!/^      id-token: write\s*$/m.test(publish)) fail('job publish needs id-token: write');
  if (/id-token:/.test(rest)) fail('only job publish may use id-token');
  if (!/sed -n 's\/\^version = /.test(publish) || !/python\/pyproject\.toml/.test(publish) ||
      !/GITHUB_REF_NAME#py-v/.test(publish)) {
    fail('job publish must check the version of python/pyproject.toml against the py-v tag');
  }
  if (!/^\s*(?:-\s*)?uses: pypa\/gh-action-pypi-publish@/m.test(publish)) {
    fail('job publish must publish with pypa/gh-action-pypi-publish');
  }
}
JSPUBLISH

step "release files: CITATION.cff and .zenodo.json"
python3 -I - <<'PYRELEASE'
import json
from pathlib import Path
import re


def scalar(text):
    if text.startswith('"'):
        return json.loads(text)
    if text.startswith("'") and text.endswith("'"):
        return text[1:-1].replace("''", "'")
    return text


try:
    citation = Path("CITATION.cff").read_text(encoding="utf-8")
    fields = {}
    for line in citation.splitlines():
        match = re.fullmatch(r"([a-z-]+):\s*(.*?)\s*", line)
        if match:
            key, value = match.groups()
            if key in fields:
                raise ValueError(f"duplicate citation field {key}")
            fields[key] = scalar(value)
        owner = re.fullmatch(r'\s*(?:-\s*)?(orcid|doi|date-released):\s*(.*?)\s*', line)
        if owner and owner.group(2) != '""':
            raise ValueError(f"CITATION.cff {owner.group(1)} must be absent or an empty string")
    if fields.get("cff-version") != "1.2.0":
        raise ValueError("CITATION.cff must declare cff-version 1.2.0")
    if not fields.get("title") or fields.get("license") != "MIT OR Apache-2.0":
        raise ValueError("CITATION.cff must declare a title and MIT OR Apache-2.0 license")
    zenodo = json.loads(Path(".zenodo.json").read_text(encoding="utf-8"))
    if zenodo.get("title") != fields["title"]:
        raise ValueError("release titles must match")
    if zenodo.get("license") != "MIT OR Apache-2.0":
        raise ValueError(".zenodo.json license must be MIT OR Apache-2.0")
    for key in ("doi", "publication_date"):
        if zenodo.get(key) != "":
            raise ValueError(f".zenodo.json {key} must be an empty string")
    creators = zenodo.get("creators")
    if not isinstance(creators, list) or not creators:
        raise ValueError(".zenodo.json must list creators")
    if any(not isinstance(creator, dict) or creator.get("orcid") != "" for creator in creators):
        raise ValueError("each creator orcid must be an empty string")
except (OSError, ValueError, TypeError, AttributeError) as error:
    raise SystemExit(f"gate: ERROR: release files: {error}") from None
PYRELEASE

step "Python package version equals the crate version"
python3 -I - <<'PYVERSION'
from pathlib import Path
import tomllib


def version(path, table):
    try:
        return tomllib.loads(Path(path).read_text(encoding="utf-8"))[table]["version"]
    except (OSError, ValueError, KeyError, TypeError) as error:
        raise SystemExit(f"gate: ERROR: version: cannot read {path}: {error!r}") from None


crate = version("Cargo.toml", "package")
python = version("python/pyproject.toml", "project")
if python != crate:
    raise SystemExit(f"gate: ERROR: version: python/pyproject.toml has {python}, Cargo.toml has {crate}")
PYVERSION

step "crates.io package: file list and size"
python3 -I - <<'PYPACKAGE'
import os
from pathlib import Path
import subprocess
import tarfile
import tempfile

FILES = ("Cargo.toml", "Cargo.toml.orig", "Cargo.lock", ".cargo_vcs_info.json", "README.md",
         "LICENSE-MIT", "LICENSE-APACHE", "NOTICE", "PROVENANCE.md", "CHANGELOG.md",
         "CITATION.cff")
FOLDERS = ("src/", "tests/", "examples/")
# Paths outside src, tests and examples that a packaged test reads (see `include` in Cargo.toml).
EXTRA = ("docs/guide/", "spec/")
REQUIRED = ("Cargo.toml", "README.md", "LICENSE-MIT", "LICENSE-APACHE", "src/lib.rs")
LIMIT = 5_000_000


def fail(message):
    raise SystemExit(f"gate: ERROR: crates.io package: {message}")


def allowed(path):
    if path in FILES or path.startswith(FOLDERS):
        return True
    return any(path == extra or (extra.endswith("/") and path.startswith(extra)) for extra in EXTRA)


try:
    run = subprocess.run(["cargo", "package", "--list", "--allow-dirty", "--offline"],
                         capture_output=True, text=True, check=False)
except OSError as error:
    fail(f"cargo package --list did not run: {error}")
if run.returncode != 0:
    fail(f"cargo package --list failed (exit {run.returncode}): {run.stderr.strip()}")
listed = [line.strip() for line in run.stdout.splitlines() if line.strip()]
for path in listed:
    if not allowed(path):
        fail(f"path not allowed in the package: {path}")
for path in REQUIRED:
    if path not in listed:
        fail(f"required file missing from the package: {path}")
handle, archive = tempfile.mkstemp(suffix=".tar.gz")
os.close(handle)
try:
    with tarfile.open(archive, "w:gz") as tar:
        for path in listed:
            if Path(path).is_file():
                tar.add(path)
    size = os.path.getsize(archive)
finally:
    os.remove(archive)
if size > LIMIT:
    fail(f"archive is {size} bytes, more than {LIMIT}")
print(f"crates.io package: {len(listed)} files, archive {size} bytes")
PYPACKAGE

step "crates.io package: unpack and run its own tests (no python3, node or git)"
python3 -I - <<'PYPKGTEST'
import glob
import os
import re
import shutil
import subprocess
import sys
import tarfile
import tempfile

ROOT = os.getcwd()
TARGET = os.path.join(ROOT, "target", "package-test")


def fail(message):
    raise SystemExit(f"gate: ERROR: package test: {message}")


package = subprocess.run(["cargo", "package", "--no-verify", "--allow-dirty", "--offline"],
                         capture_output=True, text=True, check=False)
if package.returncode != 0:
    fail(f"cargo package failed: {package.stderr.strip()}")
crates = glob.glob(os.path.join(os.environ.get("CARGO_TARGET_DIR", os.path.join(ROOT, "target")),
                                "package", "ricemath-knots-*.crate"))
if len(crates) != 1:
    fail(f"expected one .crate file of ricemath-knots, found {len(crates)}")
work = tempfile.mkdtemp(prefix="knots-package-test-")
try:
    with tarfile.open(crates[0], "r:gz") as tar:
        tar.extractall(work)
    folders = glob.glob(os.path.join(work, "ricemath-knots-*"))
    if len(folders) != 1:
        fail("the .crate file has no single top folder")
    bin_dir = os.path.join(work, "bin")
    os.mkdir(bin_dir)
    for name in ("cargo", "rustc", "cc", "gcc", "ld", "as", "ar"):
        found = shutil.which(name)
        if found:
            os.symlink(found, os.path.join(bin_dir, name))
    for name in ("python3", "node", "git"):
        script = os.path.join(bin_dir, name)
        with open(script, "w") as handle:
            handle.write(f'#!/bin/sh\necho "{name}: not available in the package test" >&2\nexit 127\n')
        os.chmod(script, 0o755)
    # The unpacked files carry the same old time stamps, so a build of an earlier folder in
    # this target folder is reused with the path of the earlier folder in it. Start clean.
    shutil.rmtree(TARGET, ignore_errors=True)
    env = dict(os.environ, PATH=bin_dir, CARGO_TARGET_DIR=TARGET)
    run = subprocess.run(["cargo", "test", "--offline"], cwd=folders[0], env=env,
                         capture_output=True, text=True, check=False)
    if run.returncode != 0:
        sys.stdout.write(run.stdout)
        sys.stderr.write(run.stderr)
        fail(f"cargo test in the unpacked package failed (exit {run.returncode})")
    total = sum(int(n) for n in re.findall(r"test result: ok\. (\d+) passed", run.stdout))
    print(f"package test: {total} tests passed in the unpacked package")
    if total == 0:
        fail("no test ran in the unpacked package")
finally:
    shutil.rmtree(work, ignore_errors=True)
PYPKGTEST

step "fixtures match tests/fixtures/MANIFEST (standard-library check)"
python3 -I tools/check_fixtures.py

step "each public function is in a spec, each spec names a function module (standard-library check)"
python3 -I tools/check_specs.py

step "each public function shows its sources and method, or is in the gap list (standard-library check)"
python3 -I tools/bibliography.py --check

step "NOTICE carries the licence texts of the compiled crates (third-party check)"
python3 -I tools/third_party_notices.py --check

step "each public function has its rustdoc sections (standard-library check)"
python3 -I tools/lint/check_fn_docs.py

step "cargo fmt --check"
cargo fmt --all --check

step "cargo clippy -D warnings"
cargo clippy --offline --locked $J --workspace --all-targets -- -D warnings

step "lint standard v1"
python3 -I tools/lint/check_lints.py
python3 -I tools/lint/check_lints.py --self-test
step "C lint v1"
C_INC="-I capi/include"; C_HEADERS="capi/include/*.h"; C_FILES=$(find capi -name '*.c' 2>/dev/null | sort || true)
if [ -z "$C_FILES" ]; then echo "SKIPPED: no C files"
else
  W="-Wall -Wextra -Wpedantic -Werror"
  cargo build --offline --locked $J --release --manifest-path capi/Cargo.toml
  for f in $C_FILES; do gcc -std=c99 $W -Wconversion -Wsign-conversion -Wshadow -Wstrict-prototypes -Wmissing-prototypes -Wcast-qual -Wcast-align -Wformat=2 -Wundef -Wnull-dereference -Wdouble-promotion -Wvla -fanalyzer $C_INC -c "$f" -o /dev/null; done
  for h in $C_HEADERS; do echo "#include \"$h\"" | gcc -std=c11 $W -fsyntax-only -I . -x c -; echo "#include \"$h\"" | g++ -std=c++11 $W -fsyntax-only -I . -x c++ -; done
  if [ -f capi/tests/smoke.c ]; then gcc -std=c99 -g -fsanitize=address,undefined -fno-sanitize-recover=all $C_INC capi/tests/smoke.c target/release/lib*_capi.a -ldl -lpthread -lm -o target/release/lint-asan; target/release/lint-asan > /dev/null; fi
  clang-tidy --config-file=tools/lint/clang-tidy.yaml --quiet $C_FILES -- -std=c99 $C_INC
  cppcheck --enable=warning,style,performance,portability --error-exitcode=1 --inline-suppr --std=c99 --quiet $C_INC $C_FILES
fi
step "JavaScript lint v1"
JS_FILES=$(find wasm js tools \( -name '*.js' -o -name '*.mjs' \) 2>/dev/null | sort || true)
if [ -z "$JS_FILES" ]; then
  echo "SKIPPED: no JavaScript files"
else
  for f in $JS_FILES; do node --check "$f"; done
fi
if [ -n "$(find wasm/js -name '*.js' 2>/dev/null || true)" ]; then
  tsc -p tools/lint/tsconfig.lint.json
else
  echo "SKIPPED: no wasm/js JavaScript files for TypeScript checking"
fi
step "Python lint v1"
ruff check --config tools/lint/ruff-baseline.toml $(find tools tests -name '*.py' | sort)
step "shell lint v1"
for f in $(find tools -name '*.sh' | sort); do bash -n "$f"; done

step "cargo test"
cargo test --offline --locked $J --workspace

step "validation report is current"
cargo run --offline --locked $J --example validation_report | diff - docs/validation-report.json

step "cargo test --no-default-features (no_std mode on the host)"
cargo test --offline --locked $J --no-default-features

step "cargo doc, warnings are errors"
RUSTDOCFLAGS="-D warnings" cargo doc --offline --locked $J --workspace --no-deps

step "no_std build for a microcontroller target (thumbv7em-none-eabihf)"
cargo build --offline --locked $J --no-default-features --target thumbv7em-none-eabihf

step "C library: header is generated"
python3 -I tools/gen_capi.py --check
step "C library: release build"
cargo build --offline --locked $J --release -p ricemath-knots-capi
mkdir -p target/capi
step "C library: C99 smoke test"
cc -std=c99 -Wall -Wextra -Werror -pedantic -I capi/include capi/tests/smoke.c target/release/libricemath_knots_capi.a -ldl -lpthread -lm -o target/capi/smoke
target/capi/smoke
step "C library: no_std static library for thumbv7em-none-eabihf"
cargo rustc --offline --locked $J --release -p ricemath-knots-capi --lib --crate-type staticlib --no-default-features --target thumbv7em-none-eabihf -- -D warnings
test -s target/thumbv7em-none-eabihf/release/libricemath_knots_capi.a

step "C library: example of docs/c-api.md, static and shared library, output as in the document"
  cc -std=c99 -Wall -Wextra -Werror -pedantic -I capi/include capi/examples/example.c target/release/libricemath_knots_capi.a -ldl -lpthread -lm -o target/capi/example
  cc -std=c99 -Wall -Wextra -Werror -pedantic -I capi/include capi/examples/example.c -L target/release -lricemath_knots_capi -lm -o target/capi/example-shared
  awk '
    $0 == "<!-- expected output of capi/examples/example.c -->" { marked = 1; next }
    marked && $0 == "```text" { block = 1; marked = 0; next }
    block && $0 == "```" { exit }
    block { print }
  ' docs/c-api.md > target/capi/example.expected
  test -s target/capi/example.expected
  target/capi/example > target/capi/example.static.out
  LD_LIBRARY_PATH=target/release target/capi/example-shared > target/capi/example.shared.out
  diff -u target/capi/example.expected target/capi/example.static.out
  diff -u target/capi/example.expected target/capi/example.shared.out

step "C library: per-function examples and error example of docs/c-api.md, output as in the document"
  for prog in functions quick_error; do
    cc -std=c99 -Wall -Wextra -Werror -pedantic -I capi/include capi/examples/$prog.c target/release/libricemath_knots_capi.a -ldl -lpthread -lm -o target/capi/$prog
    cc -std=c99 -Wall -Wextra -Werror -pedantic -I capi/include capi/examples/$prog.c -L target/release -lricemath_knots_capi -lm -o target/capi/$prog-shared
    awk -v m1="<!-- output of capi/examples/$prog.c -->" -v m2="<!-- expected output of capi/examples/$prog.c -->" '
      $0 == m1 || $0 == m2 { marked = 1; next }
      marked && $0 == "```text" { block = 1; marked = 0; next }
      block && $0 == "```" { block = 0; next }
      block { print }
    ' docs/c-api.md > target/capi/$prog.expected
    test -s target/capi/$prog.expected
    target/capi/$prog > target/capi/$prog.static.out || test "$prog" = quick_error
    LD_LIBRARY_PATH=target/release target/capi/$prog-shared > target/capi/$prog.shared.out || test "$prog" = quick_error
    diff -u target/capi/$prog.expected target/capi/$prog.static.out
    diff -u target/capi/$prog.expected target/capi/$prog.shared.out
  done

export GOTOOLCHAIN=local GOPROXY=off GOWORK=off GOFLAGS=-trimpath

step "Go: build, vet, standard library only (go/)"
test ! -e go/go.sum
! grep -q '^require' go/go.mod || exit 1
(cd go && go build ./... && go vet -tags ricemath_capi ./...)
for f in go/testdata/fixtures/*; do
    cmp -s "$f" "tests/fixtures/${f##*/}" || { echo "gate: ERROR: $f differs from tests/fixtures/${f##*/}"; exit 1; }
done

step "Go: gofumpt -l and goimports -l print nothing"
for tool in gofumpt goimports; do
    out=$("$tool" -l go)
    if [ -n "$out" ]; then printf '%s\n' "$out"; exit 1; fi
done

step "Go: staticcheck and golangci-lint"
(cd go && staticcheck -tags ricemath_capi ./...)
# golangci-lint takes one lock per host: wait for another gate run instead of exit 3.
# The default cache dir may be unwritable (read-only HOME): fall back to a temp dir.
if [ -z "${GOLANGCI_LINT_CACHE:-}" ] && ! mkdir -p "${XDG_CACHE_HOME:-$HOME/.cache}/golangci-lint" 2>/dev/null; then
    GOLANGCI_LINT_CACHE="${TMPDIR:-/tmp}/golangci-lint-cache-$(id -u)"
    mkdir -p "$GOLANGCI_LINT_CACHE"
    export GOLANGCI_LINT_CACHE
fi
(cd go && golangci-lint run --allow-serial-runners --build-tags ricemath_capi ./...)

step "Go: tests with the race detector, benchmarks once"
(cd go && CGO_ENABLED=1 go test -tags ricemath_capi -race -count=1 ./... && CGO_ENABLED=1 go test -tags ricemath_capi -run '^$' -bench . -benchtime 1x ./...)

step "Go: cross builds linux/arm64 darwin/arm64 windows/amd64 js/wasm, big-endian linux/s390x"
  for pair in linux/arm64 darwin/arm64 windows/amd64 js/wasm linux/s390x; do
    (cd go && CGO_ENABLED=0 GOOS="${pair%/*}" GOARCH="${pair#*/}" go build ./...)
  done
  (cd go && CGO_ENABLED=0 GOOS=linux GOARCH=s390x go vet ./...)

step "Go: the module alone (a copy of go/ outside the repository)"
tmp=$(mktemp -d)
git archive --format=tar HEAD go | tar -xf - -C "$tmp"
(cd "$tmp/go" && unset RICEMATH_REPO_TESTS && export CGO_ENABLED=0 \
  && test "$(go list -m)" = ricemath.com/knots \
  && go build ./... && go vet ./... && go test -count=1 ./... && go mod tidy -diff)
rm -rf "$tmp"

# CSHARP STEPS BEGIN
step "C#: dotnet build (no package source), format check, tests"
command -v dotnet >/dev/null 2>&1 || fail "required tool dotnet is not installed"
CS_LIB="$PWD/target/release/libricemath_knots_capi.so"
test -f "$CS_LIB" || CS_LIB="$PWD/target/release/libricemath_knots_capi.dylib"
rm -rf target/csharp
mkdir -p target/csharp
printf '<configuration><packageSources><clear /></packageSources></configuration>\n' > target/csharp/nuget.config
dotnet restore csharp/tests/Tests.csproj --configfile target/csharp/nuget.config --packages target/csharp/packages
dotnet build csharp/tests/Tests.csproj -c Release --no-restore -warnaserror -o target/csharp/tests
dotnet format csharp/tests/Tests.csproj --verify-no-changes --no-restore
dotnet format csharp/src/RiceMath.Knots.csproj --verify-no-changes --no-restore
RICEMATH_KNOTS_LIB="$CS_LIB" dotnet target/csharp/tests/RiceMath.Knots.Tests.dll "$PWD"
dotnet restore csharp/examples/Example.csproj --configfile target/csharp/nuget.config --packages target/csharp/packages
dotnet build csharp/examples/Example.csproj -c Release --no-restore -warnaserror -o target/csharp/example
dotnet format csharp/examples/Example.csproj --verify-no-changes --no-restore
RICEMATH_KNOTS_LIB="$CS_LIB" dotnet target/csharp/example/Example.dll > target/csharp/example.out
while IFS= read -r line; do
  grep -qxF -- "$line" csharp/README.md || fail "csharp/README.md does not show the example output line: $line"
done < target/csharp/example.out
step "C#: dotnet pack for this platform, then the replay from the package folder only (no library variable)"
case "$(uname -s)-$(uname -m)" in
  Linux-x86_64) CS_RID=linux-x64 ;;
  Linux-aarch64) CS_RID=linux-arm64 ;;
  Darwin-x86_64) CS_RID=osx-x64 ;;
  Darwin-arm64) CS_RID=osx-arm64 ;;
  *) fail "no NuGet runtime folder for this platform" ;;
esac
CS_VERSION=$(sed -n 's/^version = "\([^"]*\)"/\1/p' Cargo.toml | head -n 1)
rm -rf target/csharp-pack
mkdir -p "target/csharp-pack/stage/runtimes/$CS_RID/native" target/csharp-pack/pkg target/csharp-pack/consumer
cp "$CS_LIB" "target/csharp-pack/stage/runtimes/$CS_RID/native/"
dotnet restore csharp/src/RiceMath.Knots.csproj --configfile target/csharp/nuget.config --packages target/csharp/packages
dotnet pack csharp/src/RiceMath.Knots.csproj -c Release --no-restore -warnaserror -p:NativeStage="$PWD/target/csharp-pack/stage" -o target/csharp-pack/pkg
CS_PKG="target/csharp-pack/pkg/RiceMath.Knots.$CS_VERSION.nupkg"
test -f "$CS_PKG" || fail "dotnet pack did not make $CS_PKG (the package version must be the Cargo.toml version $CS_VERSION)"
python3 -I - "$CS_PKG" "$CS_VERSION" "$CS_RID" <<'NUPKGCHECK'
import re
import sys
import zipfile

package, version, rid = sys.argv[1:4]
archive = zipfile.ZipFile(package)
names = archive.namelist()
nuspec = archive.read("RiceMath.Knots.nuspec").decode()
errors = []
for tag in ("id", "version", "description", "projectUrl", "readme"):
    if not re.search(rf"<{tag}>[^<]+</{tag}>", nuspec):
        errors.append(f"nuspec lacks {tag}")
if "<license type=\"expression\">MIT OR Apache-2.0</license>" not in nuspec:
    errors.append("nuspec lacks the licence expression MIT OR Apache-2.0")
if not re.search(r"<repository [^>]*url=\"[^\"]+\"", nuspec):
    errors.append("nuspec lacks the repository url")
if f"<version>{version}</version>" not in nuspec:
    errors.append(f"nuspec version is not the Cargo.toml version {version}")
if "<dependency " in nuspec:
    errors.append("nuspec names a dependency")
if "README.md" not in names:
    errors.append("package lacks README.md")
if not any(n.startswith(f"runtimes/{rid}/native/") for n in names):
    errors.append(f"package lacks runtimes/{rid}/native/")
if not any(n.endswith("RiceMath.Knots.xml") for n in names):
    errors.append("package lacks the XML documentation")
if errors:
    print("\n".join(errors), file=sys.stderr)
    sys.exit(1)
NUPKGCHECK
mkdir -p target/csharp-pack/consumer
cp csharp/tests/Program.cs target/csharp-pack/consumer/Program.cs
cat > target/csharp-pack/consumer/Consumer.csproj <<CONSUMER
<Project Sdk="Microsoft.NET.Sdk">
  <PropertyGroup>
    <OutputType>Exe</OutputType>
    <TargetFramework>net10.0</TargetFramework>
    <Nullable>enable</Nullable>
    <ImplicitUsings>enable</ImplicitUsings>
    <TreatWarningsAsErrors>true</TreatWarningsAsErrors>
    <AssemblyName>Consumer</AssemblyName>
  </PropertyGroup>
  <ItemGroup>
    <PackageReference Include="RiceMath.Knots" Version="$CS_VERSION" />
  </ItemGroup>
</Project>
CONSUMER
printf '<configuration><packageSources><clear /><add key="local" value="%s" /></packageSources></configuration>\n' "$PWD/target/csharp-pack/pkg" > target/csharp-pack/nuget.config
dotnet restore target/csharp-pack/consumer/Consumer.csproj --configfile target/csharp-pack/nuget.config --packages target/csharp-pack/packages
dotnet build target/csharp-pack/consumer/Consumer.csproj -c Release --no-restore -warnaserror -o target/csharp-pack/consumer-out
(unset RICEMATH_KNOTS_LIB LD_LIBRARY_PATH DYLD_LIBRARY_PATH; dotnet target/csharp-pack/consumer-out/Consumer.dll "$PWD")

step "C#: nuget.yml publishes only on v* tags from the environment nuget, with pinned actions"
python3 -I - <<'NUGETCHECK'
import re
import sys

workflow = open(".github/workflows/nuget.yml").read()
errors = []
if "tags: ['v*']" not in workflow or "environment: nuget" not in workflow:
    errors.append("nuget.yml must publish on v* tags from the environment nuget")
if re.search(r"^\s*(?:-\s+)?uses:\s*ricemath/", workflow, re.M):
    errors.append("nuget.yml must not use a workflow of another repository")
for number, line in enumerate(workflow.splitlines(), 1):
    m = re.match(r"^\s*(?:-\s+)?uses:\s*(\S+)", line)
    if m and not re.search(r"@[0-9a-f]{40}$", m.group(1)):
        errors.append(f"nuget.yml:{number}: action is not pinned to a full commit id")
if errors:
    print("\n".join(errors), file=sys.stderr)
    sys.exit(1)
NUGETCHECK
# CSHARP STEPS END

# JAVA STEPS BEGIN
step "Java: javac -Xlint:all -Werror, tests, javadoc -Xdoclint:all"
for tool in javac java javadoc; do
  command -v "$tool" >/dev/null 2>&1 || fail "required tool $tool is not installed"
done
rm -rf target/java
mkdir -p target/java/classes target/java/test-classes target/java/example target/java/doc
cargo build --offline --locked $J --release -p ricemath-knots-capi
JAVA_LIB="$PWD/target/release/libricemath_knots_capi.so"
test -f "$JAVA_LIB" || JAVA_LIB="$PWD/target/release/libricemath_knots_capi.dylib"
javac -Xlint:all -Werror --release 22 -d target/java/classes java/src/main/java/com/ricemath/knots/*.java
javac -Xlint:all -Werror --release 22 -cp target/java/classes -d target/java/test-classes java/src/test/java/com/ricemath/knots/*.java
javac -Xlint:all -Werror --release 22 -cp target/java/classes -d target/java/example java/examples/Example.java
JAVA_RUN="java --enable-native-access=ALL-UNNAMED -Dricemath.knots.lib=$JAVA_LIB"
$JAVA_RUN -cp target/java/classes:target/java/example Example > target/java/example.out
for t in Coverage Replay Error Threads; do
  $JAVA_RUN -cp target/java/classes:target/java/test-classes "com.ricemath.knots.${t}Test"
done
$JAVA_RUN -cp target/java/classes:target/java/test-classes com.ricemath.knots.DocsTest target/java/example.out
javadoc -Xdoclint:all -Werror -quiet --release 22 -d target/java/doc java/src/main/java/com/ricemath/knots/*.java
$JAVA_RUN -cp target/java/classes:target/java/test-classes com.ricemath.knots.LoaderTest

step "Java: the jar for this platform, the replay from the jar with no library property and no library path"
case "$(uname -s)" in Linux) JAVA_OS=linux ;; Darwin) JAVA_OS=macos ;; *) JAVA_OS=windows ;; esac
case "$(uname -m)" in x86_64|amd64) JAVA_ARCH=x86_64 ;; *) JAVA_ARCH=aarch64 ;; esac
JAVA_PLATFORM="$JAVA_OS-$JAVA_ARCH"
rm -rf target/java/jar-root target/java/jar-test
mkdir -p "target/java/jar-root/native/$JAVA_PLATFORM" target/java/jar-test
cp -R target/java/classes/. target/java/jar-root/
cp "$JAVA_LIB" "target/java/jar-root/native/$JAVA_PLATFORM/$(basename "$JAVA_LIB")"
jar --create --file target/java/ricemath-knots.jar -C target/java/jar-root .
(
  unset RICEMATH_KNOTS_LIB LD_LIBRARY_PATH DYLD_LIBRARY_PATH
  for t in Coverage Replay Error Threads Loader; do
    java --enable-native-access=ALL-UNNAMED -cp "target/java/ricemath-knots.jar:target/java/test-classes" \
      "com.ricemath.knots.${t}Test" > /dev/null
  done
)

step "Java: pom.xml is well formed, has the Maven Central fields and the version of Cargo.toml; maven.yml publishes only on v* tags"
python3 -I - <<'POMCHECK'
import re
import sys
import xml.etree.ElementTree as ET

ns = "{http://maven.apache.org/POM/4.0.0}"
root = ET.parse("java/pom.xml").getroot()
def text(path):
    node = root.find(path)
    return (node.text or "").strip() if node is not None else ""
errors = []
for field in ("groupId", "artifactId", "version", "name", "description", "url",
              "scm/url", "scm/connection", "developers/developer/name"):
    if not text("/".join(ns + part for part in field.split("/"))):
        errors.append("pom.xml lacks " + field)
licenses = [(n.text or "") for n in root.findall(f"{ns}licenses/{ns}license/{ns}name")]
if len(licenses) != 2 or not any("MIT" in x for x in licenses) or not any("Apache" in x for x in licenses):
    errors.append("pom.xml needs the MIT and Apache-2.0 licences")
if text(ns + "groupId") != "com.ricemath" or text(ns + "artifactId") != "ricemath-knots":
    errors.append("pom.xml names the wrong coordinates")
if root.find(ns + "dependencies") is not None:
    errors.append("pom.xml names a dependency, and it must name none")
cargo = re.search(r'^version = "([^"]*)"', open("Cargo.toml").read(), re.M).group(1)
if text(ns + "version") != cargo:
    errors.append(f"pom.xml version {text(ns + 'version')} is not the Cargo.toml version {cargo}")
workflow = open(".github/workflows/maven.yml").read()
if "tags: ['v*']" not in workflow or "environment: maven-central" not in workflow:
    errors.append("maven.yml must publish on v* tags from the environment maven-central")
if re.search(r"^\s*(?:-\s+)?uses:\s*ricemath/", workflow, re.M):
    errors.append("maven.yml must not use a workflow of another repository")
for number, line in enumerate(workflow.splitlines(), 1):
    m = re.match(r"^\s*(?:-\s+)?uses:\s*(\S+)", line)
    if m and not re.search(r"@[0-9a-f]{40}$", m.group(1)):
        errors.append(f"maven.yml:{number}: action is not pinned to a full commit id")
if errors:
    print("\n".join(errors), file=sys.stderr)
    sys.exit(1)
POMCHECK
# JAVA STEPS END

# ADA STEPS BEGIN
export ADA_BUILD_ROOT="$PWD/target/ada"
export GPR_PROJECT_PATH="${GPR_PROJECT_PATH:+$GPR_PROJECT_PATH:}/usr/share/gpr:/usr/local/share/gpr:$HOME/.local/share/gpr"
if [ -d "$HOME/.local/opt/gnatcheck/gate-bin" ]; then
  PATH="$HOME/.local/opt/gnatcheck/gate-bin:$PATH"
fi
step "Ada: build with warnings as errors"
if command -v gprbuild >/dev/null 2>&1; then
  gprbuild -p -j2 -P ada/ricemath_knots.gpr
else
  echo "gate: ERROR: required tool gprbuild is not installed" >&2
  exit 1
fi
step "Ada: gnatformat --check"
if command -v gprbuild >/dev/null 2>&1 && command -v gnatformat >/dev/null 2>&1; then
  gnatformat --check --no-project ada/src/*.ad? ada/tests/*.adb
else
  echo "SKIPPED: gnatformat"
fi
step "Ada: gnatcheck"
if command -v gprbuild >/dev/null 2>&1 && command -v gnatcheck >/dev/null 2>&1; then
  gnatcheck_status=0
  gnatcheck_screen="$ADA_BUILD_ROOT/gnatcheck.screen"
  rm -f "$ADA_BUILD_ROOT/gnatcheck.out"
  gnatcheck -P ada/ricemath_knots.gpr -U -o "$ADA_BUILD_ROOT/gnatcheck.out" -rules -from="$PWD/ada/gnatcheck.rules" > "$gnatcheck_screen" 2>&1 || gnatcheck_status=$?
  if [ "$gnatcheck_status" -ne 0 ]; then
    echo "gate: ERROR: gnatcheck exited with $gnatcheck_status" >&2
    if [ -s "$ADA_BUILD_ROOT/gnatcheck.out" ]; then cat "$ADA_BUILD_ROOT/gnatcheck.out" >&2; else cat "$gnatcheck_screen" >&2; fi
    exit 1
  fi
else
  echo "SKIPPED: gnatcheck"
fi
step "Ada: SPARK silver proof, level 2"
if command -v gprbuild >/dev/null 2>&1 && command -v gnatprove >/dev/null 2>&1; then
  gnatprove -P ada/ricemath_knots.gpr -j2 --level=2 --mode=silver --checks-as-errors=on --no-subprojects -U
else
  echo "SKIPPED: gnatprove"
fi
step "Ada: AUnit tests for Float and Long_Float"
if ! command -v gprbuild >/dev/null 2>&1; then
  echo "gate: ERROR: required tool gprbuild is not installed" >&2
  exit 1
fi
aunit_found=0
IFS=: read -r -a gpr_dirs <<< "${GPR_PROJECT_PATH:-}"
for gpr_dir in "${gpr_dirs[@]}"; do
  if [ -n "$gpr_dir" ] && [ -f "$gpr_dir/${ADA_AUNIT_PROJECT:-aunit.gpr}" ]; then aunit_found=1; break; fi
done
if [ "$aunit_found" -ne 1 ]; then
  echo "gate: ERROR: required tool AUnit is not installed (aunit.gpr not found on GPR_PROJECT_PATH)" >&2
  exit 1
fi
rm -rf "$ADA_BUILD_ROOT/test-obj" "$ADA_BUILD_ROOT/bin"
gprbuild -p -j2 -P ada/ricemath_knots.gpr -XADA_TESTS=true --implicit-with=aunit
ada_log="$ADA_BUILD_ROOT/run_tests.out"
ada_status=0
"$ADA_BUILD_ROOT/bin/run_tests" > "$ada_log" 2>&1 || ada_status=$?
cat "$ada_log"
if [ "$ada_status" -ne 0 ]; then
  echo "gate: ERROR: Ada tests failed (exit $ada_status)" >&2
  exit "$ada_status"
fi
grep -E '^Total Tests Run' "$ada_log"
# ADA STEPS END
step "Ada: gate regression tests"
node --input-type=module <<'JSADA'
import assert from 'node:assert/strict';
import { spawnSync } from 'node:child_process';
import { readFileSync, readdirSync } from 'node:fs';
import test from 'node:test';
const block = readFileSync('tools/gate.sh', 'utf8')
  .split('# ADA STEPS BEGIN\n')[1].split('# ADA STEPS END')[0];
const runAda = (mock, suffix = '') => spawnSync('/bin/bash', ['-c', `
set -euo pipefail
step() { :; }
${mock}
${block}
${suffix}
`], { encoding: 'utf8', timeout: 1000 });
test('Given no gprbuild, when the Ada gate runs, then it fails and names gprbuild', () => {
  assert.ok(block);
  const run = runAda('command() { return 1; }', "printf 'GATE GREEN\\n'");
  assert.equal(run.status, 1, run.stderr);
  assert.match(run.stderr, /required tool gprbuild is not installed/);
  assert.ok(!run.stdout.includes('GATE GREEN'));
});
test('Given gprbuild but no AUnit project, when the Ada AUnit step runs, then it fails and names AUnit', () => {
  const run = runAda('command() { return 0; }; gprbuild() { return 0; }; export ADA_AUNIT_PROJECT=no-such-aunit.gpr; gnatformat() { return 0; }; gnatcheck() { return 0; }; gnatprove() { return 0; }');
  assert.equal(run.status, 1, run.stderr);
  assert.match(run.stderr, /required tool AUnit is not installed/);
  assert.ok(!run.stdout.includes(['SKIP' + 'PED', 'AUnit'].join(': ')));
});
test('Given gnatformat, gnatcheck and gnatprove are missing, when the Ada gate runs, then those steps are skipped', () => {
  assert.ok(block.includes('echo "SKIPPED: gnatformat"'));
  assert.ok(block.includes('echo "SKIPPED: gnatcheck"'));
  assert.ok(block.includes('echo "SKIPPED: gnatprove"'));
  for (const tool of ['AUnit', 'gprbuild']) assert.ok(!block.includes(['SKIP' + 'PED', tool].join(': ')));
});
test('Given a failed Ada build, when the gate runs, then it fails', () => {
  const run = runAda('command() { return 0; }; gprbuild() { return 42; }');
  assert.equal(run.status, 42, run.stderr);
});
test('Given Ada build paths, when configured, then outputs stay under target/ada', () => {
  const project = readFileSync('ada/ricemath_knots.gpr', 'utf8');
  assert.match(project, /external\s*\(\s*"ADA_BUILD_ROOT"/);
  assert.match(project, /target\/ada/);
  for (const line of project.split('\n').filter((text) => /for (Object|Library|Exec)_Dir/.test(text))) {
    assert.match(line, /use Build_Root &/);
  }
});
test('Given Cargo version, when Ada manifests and API are read, then all agree', () => {
  const version = readFileSync('Cargo.toml', 'utf8').match(/^version = "([^"]+)"/m)[1];
  assert.equal(readFileSync('ada/alire.toml', 'utf8').match(/^version = "([^"]+)"/m)[1], version);
  assert.equal(readFileSync('ada/src/ricemath_knots.ads', 'utf8').match(/Version\s*:\s*constant String := "([^"]+)"/)[1], version);
  assert.doesNotMatch(readFileSync('ada/alire.toml', 'utf8'), /depends-on/);
});
test('Given ada/alire.toml, when it is read, then it has the index fields and a short description', () => {
  const alire = readFileSync('ada/alire.toml', 'utf8');
  for (const key of ['description', 'long-description', 'website', 'authors', 'maintainers', 'maintainers-logins', 'licenses', 'tags']) {
    assert.match(alire, new RegExp(`^${key} = `, 'm'), key);
  }
  assert.ok(alire.match(/^description = "([^"]*)"/m)[1].length <= 72);
  assert.match(alire, /^authors = \["Kevin J. Rice"\]$/m);
  assert.match(alire, /^maintainers = \["Kevin J. Rice <info@ricemath.com>"\]$/m);
  assert.match(alire, /^maintainers-logins = \["justanyone"\]$/m);
  assert.match(alire, /https:\/\/ricemath.com\/knots/);
});
test('Given Rust constants, when Ada declarations are read, then every value agrees', () => {
  const ada = readFileSync('ada/src/ricemath_knots.ads', 'utf8');
  const values = new Map([...ada.matchAll(/(\w+)\s*:\s*constant := (-?\d+);/g)]
    .map((match) => [match[1].toUpperCase(), Number(match[2])]));
  for (const module of ['pd', 'braid', 'poly', 'alexander', 'bracket', 'homfly', 'dehornoy']) {
    const rust = readFileSync(`src/${module}.rs`, 'utf8');
    for (const match of rust.matchAll(/^pub const (\w+): \w+ = (-?\d+);/gm)) {
      assert.equal(values.get(match[1]), Number(match[2]), match[1]);
      values.delete(match[1]);
    }
  }
  assert.equal(values.size, 0, 'Ada has no unmatched numeric constants');
});
test('Given a completed Ada build, when ada/ is read, then it has no build products', () => {
  for (const p of readdirSync('ada', { recursive: true })) assert.doesNotMatch(p, /\.(?:o|ali|a|lexch|bexch|cgpr|out|spark|xml)$/);
});
JSADA

PERL_FILES="$(find perl -type f \( -name '*.pm' -o -name '*.t' -o -name '*.pl' -o -name 'Makefile.PL' \) | sort)"
PERL_PMS="$(find perl -type f -name '*.pm' | sort)"

step "Perl: perl -c and podchecker (perl/)"
for f in $PERL_FILES; do
  perl -Iperl/lib -c "$f"
done
  for f in $PERL_PMS; do
    if pod_output=$(podchecker -warnings -warnings "$f" 2>&1); then
      printf '%s\n' "$pod_output"
    else
      printf '%s\n' "$pod_output"
      exit 1
    fi
    if printf '%s\n' "$pod_output" | grep -q '\*\*\* WARNING:'; then
      exit 1
    fi
  done

step "Perl: perlcritic severity 3 with perl/.perlcriticrc"
  for f in $PERL_FILES; do
    perlcritic --profile perl/.perlcriticrc --severity 3 "$f"
  done
if grep -nE '##[[:space:]]*no[[:space:]]+critic' $PERL_FILES | grep -vE '##[[:space:]]*no[[:space:]]+critic[[:space:]]*\([A-Za-z]+(::[A-Za-z]+)+\)[[:space:]]+--[[:space:]]+[^[:space:]]'; then
  echo "FAIL: a '## no critic' line needs a named policy and ' -- reason'"
  exit 1
fi

step "Perl: perltidy -st shows no change"
for f in $PERL_FILES; do
  perltidy --profile=perl/.perltidyrc -st "$f" | diff -u "$f" -
done

step "Perl: tests under prove"
prove -I perl/lib -r perl/t

step "Perl: standalone CPAN tarball builds and passes outside the repository"
cpan_src="$(mktemp -d)"
cpan_out="$(mktemp -d)"
cp -R perl/. "$cpan_src/"
(cd "$cpan_src" && perl Makefile.PL && make distcheck && make dist \
  && test -f Math-RiceMath-Knots-v0.1.2.tar.gz \
  && tar -xzf Math-RiceMath-Knots-v0.1.2.tar.gz -C "$cpan_out" \
  && cd "$cpan_out/Math-RiceMath-Knots-v0.1.2" && perl Makefile.PL && make test)
rm -rf "$cpan_src" "$cpan_out"

step "WebAssembly: module builds; types check and fixture replay under Node, same bits as the native build"
cargo build --offline --locked $J --release --target wasm32-unknown-unknown -p ricemath-knots-wasm
mkdir -p target/wasm
cp target/wasm32-unknown-unknown/release/ricemath_knots_wasm.wasm target/wasm/ricemath_knots_wasm.wasm
node wasm/tests/check-types.mjs target/wasm/ricemath_knots_wasm.wasm
cargo run --offline --locked $J --quiet -p ricemath-knots-wasm --example fixture_results > target/wasm/fixture_results.tsv
node wasm/tests/replay.mjs target/wasm/ricemath_knots_wasm.wasm target/wasm/fixture_results.tsv

step "WebAssembly: example of docs/wasm.md, output as in the document"
mkdir -p target/wasm
node wasm/js/example.mjs target/wasm/ricemath_knots_wasm.wasm > target/wasm/example.out
awk '
  $0 == "<!-- expected output of wasm/js/example.mjs -->" { marked = 1; next }
  marked && $0 == "```text" { block = 1; marked = 0; next }
  block && $0 == "```" { exit }
  block { print }
' docs/wasm.md > target/wasm/example.expected
test -s target/wasm/example.expected
diff -u target/wasm/example.expected target/wasm/example.out

step "WebAssembly: npm page example and checks of wasm/js/README.md"
bash wasm/build-npm.sh --offline --locked $J
node --test wasm/tests/readme.mjs

step "Python: package name prefix is pyrmath"
a='py''rm'
b='PY''RM'
if hits=$(git grep -n -I -P "${a}(?!ath)|${b}(?!ATH)" -- . ':!.git-msg' ':!docs/planning/'); then
  printf '%s\n' "$hits" >&2
  fail "old Python name prefix: rename to pyrmath"
fi

step "Python: ruff check and ruff format --check (python/)"
ruff check --config tools/lint/ruff.toml python
ruff format --config tools/lint/ruff.toml --check python
step "Python: pyo3 module (python/pyo3): fmt, clippy, cargo test, maturin develop build"
require_tool maturin
cargo metadata --offline --locked --no-deps --format-version 1 | python3 -I -c 'import json, sys
m = json.load(sys.stdin)
names = sorted(p["name"] for p in m["packages"])
if names != ["ricemath-knots", "ricemath-knots-capi", "ricemath-knots-wasm"]:
    sys.exit(f"gate: ERROR: root workspace packages changed: {names}")'
cargo fmt --manifest-path python/pyo3/Cargo.toml --check
cargo clippy --offline --locked $J --manifest-path python/pyo3/Cargo.toml --all-targets -- -D warnings
cargo test --offline --locked $J --manifest-path python/pyo3/Cargo.toml
rm -rf target/pyo3-venv
python3 -m venv --system-site-packages target/pyo3-venv
VIRTUAL_ENV="$PWD/target/pyo3-venv" PATH="$PWD/target/pyo3-venv/bin:$PATH" \
  maturin develop --manifest-path python/pyo3/Cargo.toml --offline --locked $J
PYO3_ORIGIN=$(cd target && pyo3-venv/bin/python -I -c 'import pyrmathknots._native_pyo3 as m; print(m.__file__)')
case "$PYO3_ORIGIN" in *.abi3.so) ;; *) fail "pyrmathknots._native_pyo3 is not an abi3 module: $PYO3_ORIGIN" ;; esac
export RICEMATH_KNOTS_PYO3="$PYO3_ORIGIN"
step "Python: wheel build (maturin, pyo3 abi3), install and replay through pyo3"
mkdir -p target/python
cargo run --offline --locked $J --quiet -p ricemath-knots-wasm --example fixture_results > target/python/fixture_results.tsv
rm -rf target/wheels target/wheel-venv target/wheel-run
cp -f LICENSE-MIT LICENSE-APACHE NOTICE python/
(cd python && maturin build --release --offline --locked $J --out ../target/wheels)
shopt -s nullglob
WHEELS=(target/wheels/pyrmathknots-0.1.2-cp311-abi3-*.whl)
shopt -u nullglob
[ "${#WHEELS[@]}" -eq 1 ] || fail "expected one pyrmathknots-0.1.2-cp311-abi3-*.whl, found ${#WHEELS[@]}"
PYRMATHKNOTS_WHEEL="$PWD/${WHEELS[0]}"
python3 -I - "$PYRMATHKNOTS_WHEEL" <<'PYWHEELNOTICE'
import sys
import zipfile
from pathlib import Path

root = Path('.')
with zipfile.ZipFile(sys.argv[1]) as wheel:
    names = wheel.namelist()
    for name in ('LICENSE-MIT', 'LICENSE-APACHE', 'NOTICE'):
        found = [n for n in names if '.dist-info/' in n and n.endswith('/' + name)]
        if len(found) != 1:
            raise SystemExit(f'gate: ERROR: wheel lacks {name} (found {found})')
        if wheel.read(found[0]) != (root / name).read_bytes():
            raise SystemExit(f'gate: ERROR: wheel {name} differs from the root {name}')
print('wheel: LICENSE-MIT, LICENSE-APACHE and NOTICE equal the root files')
PYWHEELNOTICE
# System site packages give pytest to the venv; the installed wheel comes first on sys.path.
python3 -m venv --system-site-packages target/wheel-venv
target/wheel-venv/bin/python -m pip install --quiet --no-deps --no-index "$PYRMATHKNOTS_WHEEL"
mkdir -p target/wheel-run
WHEEL_IMPL=$(cd target/wheel-run && env -u RICEMATH_KNOTS_LIB -u PYTHONPATH \
  ../wheel-venv/bin/python -I -c 'import pyrmathknots; print(pyrmathknots._impl.__name__)')
[ "$WHEEL_IMPL" = "pyrmathknots._native_pyo3" ] ||
  fail "the installed wheel uses $WHEEL_IMPL, not pyrmathknots._native_pyo3"
(cd target/wheel-run && env -u RICEMATH_KNOTS_LIB -u PYTHONPATH PYTHONDONTWRITEBYTECODE=1 \
  RICEMATH_KNOTS_RESULTS="$PWD/../python/fixture_results.tsv" \
  RICEMATH_KNOTS_REPLAY_LAYER=pyrmathknots._native_pyo3 \
  ../wheel-venv/bin/python -m pytest -q -p no:cacheprovider "$PWD/../../python/tests/test_replay.py")

step "Python: source package (no C library), keep.rs list, free-threaded feature check"
python3 -I tools/gen_keep.py --check
(cd python/pyo3 && cargo check --offline --locked $J --no-default-features --features free-threaded)
rm -rf target/sdist-out
(cd python && maturin sdist --out ../target/sdist-out)
python3 -I - target/sdist-out <<'PYSDIST'
import sys
import tarfile
from pathlib import Path

archives = sorted(Path(sys.argv[1]).glob("pyrmathknots-*.tar.gz"))
if len(archives) != 1:
    raise SystemExit(f"gate: ERROR: source package: expected one archive, found {len(archives)}")
with tarfile.open(archives[0]) as tar:
    names = [name.split("/", 1)[1] for name in tar.getnames() if "/" in name]
banned = (".so", ".dylib", ".dll", ".a", ".lib", ".pyd")
for name in names:
    if name.endswith(banned):
        raise SystemExit(f"gate: ERROR: source package holds a built file: {name}")
need = ["Cargo.toml", "Cargo.lock", "LICENSE-MIT", "LICENSE-APACHE", "src/lib.rs", "capi/Cargo.toml",
        "capi/src/lib.rs", "python/pyo3/Cargo.toml", "python/pyo3/Cargo.lock", "python/pyo3/src/lib.rs",
        "python/pyo3/src/keep.rs"]
for name in need:
    if name not in names:
        raise SystemExit(f"gate: ERROR: source package lacks {name}")
print(f"source package: {len(names)} files, no built library")
PYSDIST
SDIST_START=$(date +%s)
bash tools/python/sdist_install_check.sh target/sdist-out target/python/fixture_results.tsv
SDIST_SECONDS=$(( $(date +%s) - SDIST_START ))
echo "source package install check: $SDIST_SECONDS s"
[ "$SDIST_SECONDS" -lt 120 ] || fail "the source package install check took $SDIST_SECONDS s, the limit is 120 s"

step "Python: package tests under pytest (ctypes over the C library)"
PYTHONPATH=python PYTHONDONTWRITEBYTECODE=1 RICEMATH_KNOTS_LIB="$PWD/target/release/libricemath_knots_capi.so" RICEMATH_KNOTS_RESULTS="$PWD/target/python/fixture_results.tsv" RICEMATH_KNOTS_WHEEL="$PYRMATHKNOTS_WHEEL" RICEMATH_KNOTS_WHEEL_PYTHON="$PWD/target/wheel-venv/bin/python" python3 -m pytest -q -p no:cacheprovider python/tests
step "MATLAB: generated files match the C header"
python3 -I tools/matlab/gen_mex.py --check

step "MATLAB: miss_hit mh_style, mh_lint, mh_metric --ci (matlab/)"
BAD=$( { grep -rnE 'mh:ignore_style' matlab --include='*.m' | grep -vE 'mh:ignore_style -- [^ ]'; grep -rnE 'pragma Justify' matlab --include='*.m' | grep -vE 'pragma Justify\([^,]+, *"[^"]+", *"[^"]+"\)'; } || true)
if [ -n "$BAD" ]; then echo "lint exception without a reason:"; echo "$BAD"; exit 1; fi
for T in mh_style mh_lint "mh_metric --ci"; do $T matlab; done

step "MATLAB: MEX gateway C lint"
M_INC="-Icapi/include -Imatlab/src -Imatlab/generated -isystem $(mkoctfile -p OCTINCLUDEDIR)"
# shellcheck disable=SC2086
gcc -std=c99 -Wall -Wextra -Wpedantic -Werror -Wconversion -Wsign-conversion -Wshadow -Wstrict-prototypes -Wmissing-prototypes -Wcast-qual -Wcast-align -Wformat=2 -Wundef -Wnull-dereference -Wdouble-promotion -Wvla -fanalyzer $M_INC -c matlab/src/mex_core.c -o /dev/null
clang-tidy --config-file=tools/lint/clang-tidy.yaml --quiet matlab/src/mex_core.c -- -std=c99 $M_INC
cppcheck --enable=warning,style,performance,portability --error-exitcode=1 --inline-suppr --std=c99 --quiet -Icapi/include -Imatlab/src -Imatlab/generated -I "$(mkoctfile -p OCTINCLUDEDIR)" matlab/src/mex_core.c

step "MATLAB: mkoctfile --mex build and Octave tests"
  M_START=$(date +%s)
  cargo build --offline --locked $J --release -p ricemath-knots-capi
  mkdir -p target/matlab
  CFLAGS="-std=c99 -Wall -Wextra -Werror" mkoctfile --mex -Icapi/include -Imatlab/src -Imatlab/generated matlab/src/mex_core.c target/release/libricemath_knots_capi.a -ldl -lpthread -lm -o target/matlab/ricemath_knots_mex.mex
  cargo run --offline --locked $J --quiet -p ricemath-knots-wasm --example fixture_results > target/matlab/fixture_results.tsv
  RICEMATH_KNOTS_RESULTS="$PWD/target/matlab/fixture_results.tsv" octave --no-gui --no-window-system --norc --quiet --eval "addpath('matlab/src', 'matlab/generated', 'target/matlab', 'matlab/tests'); exit(run_tests())"
  echo "MATLAB steps: $(( $(date +%s) - M_START )) s"

step "R: package builds against the C library and passes the testthat tests (r/)"
bash r/tools/check.sh

step "Fortran: fpm builds the package over the C library; tests replay tests/fixtures; example output as in fortran/README.md"
cargo build --offline --locked $J --release -p ricemath-knots-capi
rm -rf target/fortran-lib
mkdir -p target/fortran-lib
cp target/release/libricemath_knots_capi.a target/fortran-lib/
FORTRAN_LINK="-L$PWD/target/fortran-lib"
(cd fortran && nice fpm test --link-flag "$FORTRAN_LINK")
# The first run may print build messages; the second prints only the output of the example.
(cd fortran && nice fpm run --example example --link-flag "$FORTRAN_LINK") > /dev/null
(cd fortran && nice fpm run --example example --link-flag "$FORTRAN_LINK") > target/fortran-lib/example.out
awk '
  $0 == "<!-- expected output of fortran/example/example.f90 -->" { marked = 1; next }
  marked && $0 == "```text" { block = 1; marked = 0; next }
  block && $0 == "```" { exit }
  block { print }
' fortran/README.md > target/fortran-lib/example.expected
test -s target/fortran-lib/example.expected
diff -u target/fortran-lib/example.expected target/fortran-lib/example.out

step "COBOL: cobc builds the tests over the C library; tests replay tests/fixtures; example output as in cobol/README.md"
cargo build --offline --locked $J --release -p ricemath-knots-capi
rm -rf target/cobol
mkdir -p target/cobol
COBOL_LIB="$PWD/target/release/libricemath_knots_capi.a"
for unit in tests/api tests/replay example/example; do
  (cd cobol && cobc -x -Wall -Werror -fstatic-call -I copy -o "../target/cobol/$(basename "$unit")" "$unit.cob" "$COBOL_LIB" -ldl -lpthread -lm)
done
python3 -I cobol/tests/tsv2rec.py tests/fixtures/exact.tsv target/cobol/records.txt
target/cobol/api
RICEMATH_KNOTS_RECORDS="$PWD/target/cobol/records.txt" target/cobol/replay
target/cobol/example | sed 's/[[:space:]]*$//' > target/cobol/example.out
awk '
  $0 == "<!-- expected output of cobol/example/example.cob -->" { marked = 1; next }
  marked && $0 == "```text" { block = 1; marked = 0; next }
  block && $0 == "```" { exit }
  block { print }
' cobol/README.md > target/cobol/example.expected
test -s target/cobol/example.expected
diff -u target/cobol/example.expected target/cobol/example.out

EXCEL_START=$(date +%s)
step "Excel: functions.json matches the JSDoc"
if [ -f excel/tools/addin.mjs ]; then
  node excel/tools/addin.mjs functions-json --check
else echo "SKIPPED: excel/tools/addin.mjs is not present"; fi

step "Excel: tsc --strict --noEmit"
tsc -p excel/tsconfig.json --noEmit
  tsc --strict --noEmit --target ES2022 --module NodeNext --erasableSyntaxOnly --rewriteRelativeImportExtensions --verbatimModuleSyntax --noUncheckedIndexedAccess --types node --typeRoots "$JS_TOOLS/node_modules/@types" excel/tests/*.test.ts

step "Excel: eslint (typescript-eslint strict) and prettier --check"
python3 -I - <<'PYEXCEL'
from pathlib import Path
import re
for path in sorted(Path('excel').rglob('*')):
    if path.suffix not in {'.ts', '.js', '.mjs'}:
        continue
    for number, line in enumerate(path.read_text().splitlines(), 1):
        if re.search(r'\beslint-disable', line) and not re.search(
            r'// eslint-disable-next-line [@\w/-]+(?:,\s*[@\w/-]+)* -- \S.*$', line
        ):
            raise SystemExit(f'{path}:{number}: eslint-disable needs a rule and -- reason')
PYEXCEL
eslint --config excel/eslint.config.mjs --max-warnings 0 excel/src excel/tests
prettier --config excel/package.json --check excel

step "Excel: manifest check"
if [ -f excel/manifest.xml ]; then
  node excel/tools/addin.mjs check-manifest
else echo "SKIPPED: excel/manifest.xml is not present"; fi

step "Excel: custom functions under Node over the wasm module"
RICEMATH_KNOTS_WASM="$PWD/target/wasm/ricemath_knots_wasm.wasm" RICEMATH_KNOTS_RESULTS="$PWD/target/wasm/fixture_results.tsv" node --experimental-strip-types --test excel/tests/*.test.ts

step "Excel: add-in build"
if [ -f excel/tools/addin.mjs ]; then
  node excel/tools/addin.mjs build target/excel/dist
else echo "SKIPPED: excel/tools/addin.mjs is not present"; fi
echo "Excel steps: $(( $(date +%s) - EXCEL_START )) s"


XLL_CC=x86_64-w64-mingw32-gcc
XLL_TARGET=x86_64-pc-windows-gnu
XLL_FLAGS="-std=c11 -O2 -Wall -Wextra -Wpedantic -Werror -Wconversion -Wsign-conversion -Wshadow -Wstrict-prototypes -Wmissing-prototypes -Wcast-qual -Wcast-align -Wformat=2 -Wundef -Wnull-dereference -Wdouble-promotion -Wvla -fanalyzer -Icapi/include -Iexcel-xll/src"
XLL_START=$(date +%s)
step "XLL: capi static library (windows-gnu)"
cargo build --offline --locked $J --release --target "$XLL_TARGET" -p ricemath-knots-capi
step "XLL: cross build with -Werror"
mkdir -p target/xll
XLL_LIB="target/$XLL_TARGET/release/libricemath_knots_capi.a"
NATIVE=$(cargo rustc --offline --locked $J --release --target "$XLL_TARGET" -p ricemath-knots-capi --lib --crate-type staticlib -- --print native-static-libs 2>&1 | sed -n 's/.*native-static-libs: //p')
NATIVE=${NATIVE:--lkernel32 -ladvapi32 -lntdll -luserenv -lws2_32 -lbcrypt}
# Thread-local results need GCC runtime support; embed it so Excel needs no GCC DLL.
$XLL_CC $XLL_FLAGS -static-libgcc -shared excel-xll/src/xll.c "$XLL_LIB" $NATIVE -o target/xll/ricemath_knots.xll
$XLL_CC $XLL_FLAGS excel-xll/tests/harness.c excel-xll/tests/docs.c "$XLL_LIB" $NATIVE -o target/xll/harness.exe
step "XLL: clang-tidy and cppcheck"
XLL_INCLUDE="$(dirname "$("$XLL_CC" -print-file-name=libkernel32.a)")/../include"
  clang-tidy --config-file=excel-xll/.clang-tidy --quiet excel-xll/src/xll.c excel-xll/tests/harness.c excel-xll/tests/docs.c -- --target=x86_64-w64-mingw32 -std=c11 -isystem "$XLL_INCLUDE" -Icapi/include -Iexcel-xll/src
  cppcheck --platform=win64 --enable=warning,style,performance,portability --error-exitcode=1 --inline-suppr --std=c11 --quiet -Icapi/include -Iexcel-xll/src excel-xll/src/xll.c excel-xll/tests/harness.c excel-xll/tests/docs.c
step "XLL: UDF harness under wine"
  cargo run --offline --locked $J --quiet -p ricemath-knots-wasm --example fixture_results > target/xll/fixture_results.tsv
  XLL_WINE_START=$(date +%s)
  WINEPREFIX="$PWD/target/xll/wine" WINEDEBUG=-all WINEDLLOVERRIDES="mscoree,mshtml=" wine target/xll/harness.exe target/xll/ricemath_knots.xll target/xll/fixture_results.tsv tests/fixtures
  echo "XLL wine harness: $(( $(date +%s) - XLL_WINE_START )) s"
echo "XLL steps: $(( $(date +%s) - XLL_START )) s"

printf '\nGATE GREEN\n'
