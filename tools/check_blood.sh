#!/usr/bin/env bash
# The rules of the Blood port, checked on the sources: check_blood.sh [BLOOD_DIR] [CARGO_TOML]
# Each broken rule prints a line with the file; the exit code is 1 when a rule is broken.
set -euo pipefail

root="${1:-blood}"
cargo="${2:-Cargo.toml}"
failed=0
bad() { printf 'blood check: %s: %s\n' "$1" "$2" >&2; failed=1; }
# The lines of a file without the text of the comments, each with its number.
code() { sed -e 's://.*$::' "$1" | grep -n . || true; }

version=$(sed -n 's/^version = "\(.*\)"$/\1/p' "$cargo" | head -n 1)
pkg="$root/knots/package.blood"
if [ ! -f "$pkg" ]; then bad "$pkg" "missing"; fi
if [ -f "$pkg" ]; then
  code "$pkg" | grep -Fq "version: \"$version\"" || bad "$pkg" "version differs from $cargo ($version)"
  code "$pkg" | grep -Eq 'caps: \[\]' || bad "$pkg" "lacks caps: []"
  if code "$pkg" | grep -Eq '\b(deps|test_deps)\b'; then bad "$pkg" "has deps or test_deps"; fi
fi

bpkg="$root/bench/package.blood"
if [ ! -f "$bpkg" ]; then bad "$bpkg" "missing"; fi
if [ -f "$bpkg" ]; then
  code "$bpkg" | grep -Eq 'caps: \[\]' || bad "$bpkg" "lacks caps: []"
  code "$bpkg" | grep -Fq 'Dep { name: "ricemath_knots" }' || bad "$bpkg" "lacks the ricemath_knots dependency"
  if code "$bpkg" | grep -Eq '\b(version|test_deps)\b'; then bad "$bpkg" "has a version or test_deps"; fi
fi

ws="$root/workspace.blood"
if [ ! -f "$ws" ] || ! code "$ws" | grep -Fq 'toolchain: "0.0.25"'; then
  bad "$ws" "lacks toolchain: \"0.0.25\""
fi

while IFS= read -r file; do
  if code "$file" | grep -Eq '\bffi\b'; then bad "$file" "has an ffi entry"; fi
done < <(find "$root" -name package.blood -not -path '*/.blood/*' | sort)

forbidden='exp|exp2|expm1|ln|log1p|log2|log10|pow|sin|cos|sin_cos|tan|asin|acos|atan|atan2|sinh|cosh|tanh|cbrt|hypot|erf|erfc'
while IFS= read -r file; do
  if code "$file" | grep -Eq '(^|[^A-Za-z0-9_])extern([^A-Za-z0-9_]|$)'; then bad "$file" "has extern"; fi
  case "$file" in
    "$root"/knots/*)
      if code "$file" | grep -Eq "(^|[^A-Za-z0-9_])(${forbidden})[[:space:]]*\\("; then
        bad "$file" "calls a standard library function of the forbidden list"
      fi
      case "$file" in
        *_tests.blood) ;;
        *) if code "$file" | grep -Fq 'std.sys.'; then bad "$file" "uses std.sys. outside a test"; fi ;;
      esac ;;
  esac
done < <(find "$root" -name '*.blood' -type f -not -path '*/.blood/*' | sort)

exit "$failed"
