#!/usr/bin/env bash
set -euo pipefail

bin="$PWD/target/language-gate-tools/bin"
mkdir -p "$bin"
for name in bash dirname readlink; do
  ln -sf "$(command -v "$name")" "$bin/$name"
done

failed=0
for pair in 'kotlin kotlinc' 'php php' 'swift swift' 'vb dotnet'; do
  read -r folder tool <<< "$pair"
  output="$PWD/target/language-gate-tools/$folder.out"
  status=0
  PATH="$bin" "$bin/bash" "$folder/gate.sh" >"$output" 2>&1 || status=$?
  if [ "$status" -ne 1 ] || ! grep -Fxq "MISSING TOOL: $tool" "$output"; then
    printf 'language gate tool check failed: %s (status %s)\n' "$folder" "$status" >&2
    cat "$output" >&2
    failed=1
  fi
done

if grep -En 'S[K]IPPED' kotlin/gate.sh php/gate.sh swift/gate.sh vb/gate.sh; then
  echo 'language gate tool check failed: skipped-tool message remains' >&2
  failed=1
fi

if [ "$failed" -ne 0 ]; then
  exit 1
fi
echo 'language gate missing-tool checks ok'
