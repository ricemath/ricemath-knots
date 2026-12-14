#!/usr/bin/env bash
# Run from the repository root. Keep every Ada build product in target/ada.
set -euo pipefail
step() { printf '\n== %s\n' "$*"; }

export ADA_BUILD_ROOT="$PWD/target/ada"
step "Ada: build with warnings as errors"
if command -v gprbuild >/dev/null 2>&1; then
  gprbuild -p -j2 -P ada/ricemath_knots.gpr
else
  echo "SKIPPED: gprbuild"
fi

step "Ada: gnatformat --check"
if command -v gprbuild >/dev/null 2>&1 && command -v gnatformat >/dev/null 2>&1; then
  gnatformat --check --no-project ada/src/*.ads ada/src/*.adb ada/tests/*.ads ada/tests/*.adb
else
  echo "SKIPPED: gnatformat"
fi

step "Ada: gnatcheck"
if command -v gprbuild >/dev/null 2>&1 && command -v gnatcheck >/dev/null 2>&1; then
  gnatcheck -P ada/ricemath_knots.gpr -U -o "$ADA_BUILD_ROOT/gnatcheck.out" -rules -from=ada/gnatcheck.rules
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
if command -v gprbuild >/dev/null 2>&1; then
  if gprls -P ada/tests/knots_tests.gpr -s >/dev/null 2>&1; then
    gprbuild -p -j2 -P ada/tests/knots_tests.gpr
    "$ADA_BUILD_ROOT/bin/run_tests"
  else
    echo "SKIPPED: AUnit"
  fi
else
  echo "SKIPPED: AUnit"
fi
